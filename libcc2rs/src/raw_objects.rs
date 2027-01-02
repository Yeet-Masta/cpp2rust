// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The objects constructed in raw memory, e.g., in that of malloc or in an array
// of bytes, whose types have no representation in bytes, e.g., a struct with a
// string.
//
// A pointer to such an object is a view of the memory, as that to any other
// type, and so it can be compared, offset and cast as in C++. Its accesses are
// those of a Value that is associated with the type and the address of the
// object, which is created when it is first written. It lives as long as the
// memory does, even if the object is destroyed, and is reused by the next object
// of its type at the same address. Once bytes are written over the object, e.g.,
// the link of a list of free blocks, they are those of the memory until then.

use std::any::{Any, TypeId, type_name};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::{Rc, Weak};
use std::sync::atomic::{AtomicBool, Ordering};

use crate::escape;
use crate::field::Root;
use crate::rc::{Ptr, dangling};
use crate::reinterpret::{ByteRepr, OriginalAlloc};

// The number of objects that are kept before those in freed memory are removed
// for the first time.
const MIN_OBJECTS: usize = 64;

struct Object {
    memory: OriginalAlloc,
    // The Value that holds memory that is not one, e.g., a vector field.
    root: Option<Weak<dyn Any>>,
    value: Rc<dyn Any>,
    // The value, if it is a struct.
    record: Option<Weak<dyn Root>>,
    // Whether its memory is reused for bytes.
    ended: Cell<bool>,
}

impl Object {
    fn is_live(&self) -> bool {
        match &self.root {
            Some(root) => root.strong_count() > 0,
            None => !self.memory.is_freed(),
        }
    }
}

// The allocation that an object is in, its offset in it, and its type.
type Location = (usize, usize, TypeId);

struct Objects {
    by_location: HashMap<Location, Object>,
    // The type of the last object that was created at an address.
    last: HashMap<(usize, usize), TypeId>,
    // The locations of the Values.
    by_value: HashMap<usize, Location>,
    compact_at: usize,
}

crate::thread::runtime_static! {
    static OBJECTS: RefCell<Objects> = RefCell::new(Objects {
        by_location: HashMap::new(),
        last: HashMap::new(),
        by_value: HashMap::new(),
        compact_at: MIN_OBJECTS,
    });
}

// Whether there are any objects, which most programs don't have.
static USED: AtomicBool = AtomicBool::new(false);

// The Value of the object of type T and `size` bytes at byte `offset` of `memory`. It is created
// if there is none and the access is one that may construct it.
pub(crate) fn get<T: ByteRepr>(
    memory: &OriginalAlloc,
    offset: usize,
    size: usize,
    constructs: bool,
) -> Weak<RefCell<T>> {
    if memory.holds_objects() {
        panic!(
            "ub: access to a {} in the memory of another object",
            type_name::<T>()
        );
    }
    let (memory, offset) = memory.clone().in_value(offset);
    let root = memory.root();
    if root.is_none() && memory.is_freed() {
        dangling();
    }
    let location = (memory.key(), offset, TypeId::of::<T>());
    let found = OBJECTS.with_borrow(|objects| {
        let object = objects.by_location.get(&location)?;
        // The address of a buffer is reused once it is freed.
        if constructs {
            object.ended.set(false);
        }
        (object.is_live() && !object.ended.get()).then(|| object.value.clone())
    });
    if let Some(value) = found {
        return Rc::downgrade(&value.downcast::<RefCell<T>>().unwrap());
    }
    if !constructs {
        panic!("ub: no {} at the address", type_name::<T>());
    }
    let end = offset.checked_add(size);
    if end.is_none_or(|end| end > memory.total_byte_len()) {
        panic!("ub: out of bounds");
    }
    let value = Rc::new(RefCell::new(T::zero_object(size)));
    let weak = Rc::downgrade(&value);
    USED.store(true, Ordering::Relaxed);
    // The values are dropped once the table isn't borrowed.
    let _removed = OBJECTS.with_borrow_mut(|objects| {
        let removed = objects.compact();
        objects
            .by_value
            .insert(Rc::as_ptr(&value) as *const () as usize, location);
        let object = Object {
            memory,
            root,
            record: T::as_root(weak.clone()),
            value,
            ended: Cell::new(false),
        };
        objects.last.insert((location.0, location.1), location.2);
        let replaced = objects.by_location.insert(location, object);
        (removed, replaced)
    });
    weak
}

// The object of type T that is the base or the first field of the struct that
// was constructed at byte `offset` of `memory`.
pub(crate) fn first_part<T: ByteRepr>(memory: &OriginalAlloc, offset: usize) -> Option<Ptr<T>> {
    if !USED.load(Ordering::Relaxed) {
        return None;
    }
    let (memory, offset) = memory.clone().in_value(offset);
    let address = (memory.key(), offset);
    let ty = TypeId::of::<T>();
    OBJECTS.with_borrow(|objects| {
        let &last = objects.last.get(&address)?;
        if last == ty {
            return None;
        }
        let object = objects.by_location.get(&(address.0, address.1, last))?;
        let record = object.record.as_ref()?;
        (object.is_live() && !object.ended.get() && record.upgrade()?.holds(0, ty))
            .then(|| Ptr::from_root(record.clone(), 0))
    })
}

// The key of the memory that holds the object whose Value has key `value`, and
// the offset of the object in it.
#[inline]
pub(crate) fn location_of(value: usize) -> Option<(usize, usize)> {
    if !USED.load(Ordering::Relaxed) {
        return None;
    }
    OBJECTS.with_borrow(|objects| {
        let &(memory, offset, _) = objects.by_value.get(&value)?;
        Some((memory, offset))
    })
}

// Likewise, but the memory itself.
#[inline]
pub(crate) fn memory_of(value: &Weak<dyn Any>) -> Option<(OriginalAlloc, usize)> {
    if !USED.load(Ordering::Relaxed) {
        return None;
    }
    OBJECTS.with_borrow(|objects| {
        let location = objects.by_value.get(&escape::key(value))?;
        let object = objects.by_location.get(location)?;
        Some((object.memory.clone(), location.1))
    })
}

// Likewise, if the memory is reused for bytes, which starts if they are written.
pub(crate) fn reused_memory(value: &Weak<dyn Any>, writes: bool) -> Option<(OriginalAlloc, usize)> {
    if !USED.load(Ordering::Relaxed) {
        return None;
    }
    OBJECTS.with_borrow(|objects| {
        let location = objects.by_value.get(&escape::key(value))?;
        let object = objects.by_location.get(location)?;
        if writes {
            object.ended.set(true);
        }
        object
            .ended
            .get()
            .then(|| (object.memory.clone(), location.1))
    })
}

impl Objects {
    // Removes the objects whose memory has been freed, which takes constant time
    // per object, on average.
    fn compact(&mut self) -> Vec<Object> {
        if self.by_location.len() < self.compact_at {
            return Vec::new();
        }
        let removed: Vec<Object> = self
            .by_location
            .extract_if(|_, object| !object.is_live())
            .map(|(_, object)| object)
            .collect();
        let by_location = &self.by_location;
        self.last
            .retain(|&(memory, offset), &mut ty| by_location.contains_key(&(memory, offset, ty)));
        self.by_value.retain(|&value, location| {
            by_location
                .get(location)
                .is_some_and(|object| Rc::as_ptr(&object.value) as *const () as usize == value)
        });
        self.compact_at = (2 * self.by_location.len()).max(MIN_OBJECTS);
        removed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn raw(len: usize) -> Ptr<u8> {
        Ptr::alloc_array(vec![0u8; len].into_boxed_slice())
    }

    #[test]
    fn strings_in_bytes() {
        let bytes = raw(96);
        let strings = bytes.reinterpret_cast::<Vec<i8>>();
        for i in 0..3 {
            strings.offset(i).write(vec![i as i8; 2]);
        }
        strings.offset(1).with_mut(|s| s.push(7));
        assert_eq!(strings.offset(1).with(|s| s.clone()), vec![1, 1, 7]);
        assert_eq!(strings.offset(2).upgrade().deref().len(), 2);
        let again = bytes.offset(32).reinterpret_cast::<Vec<i8>>();
        assert!(again == strings.offset(1));
        assert_eq!(again.with(|s| s.len()), 3);
        assert_eq!(again.decay().offset(2).read(), 7);
        bytes.delete();
    }

    #[test]
    fn objects_in_freed_memory_are_removed() {
        for i in 0..10 * MIN_OBJECTS {
            let bytes = raw(32);
            bytes.reinterpret_cast::<Vec<i8>>().write(vec![i as i8]);
            bytes.delete();
        }
        OBJECTS.with_borrow(|objects| {
            assert!(objects.by_location.len() <= MIN_OBJECTS);
            assert_eq!(objects.by_location.len(), objects.by_value.len());
        });
    }

    #[test]
    fn memory_of_an_object_is_reused() {
        let bytes = raw(32);
        let string = bytes.reinterpret_cast::<Vec<i8>>();
        string.write(vec![1]);
        // As the `this` of its members.
        let link = string.raw_object().unwrap().reinterpret_cast::<u64>();
        link.write(7);
        assert_eq!(link.read(), 7);
        assert_eq!(bytes.read(), 7);
        string.write(vec![2]);
        assert_eq!(string.with(|s| s.clone()), vec![2]);
        bytes.delete();
    }

    #[test]
    #[should_panic(expected = "no alloc::vec::Vec<i8> at the address")]
    fn read_before_construction() {
        raw(32).reinterpret_cast::<Vec<i8>>().with(|s| s.len());
    }

    #[test]
    #[should_panic(expected = "out of bounds")]
    fn construction_out_of_bounds() {
        raw(40)
            .reinterpret_cast::<Vec<i8>>()
            .offset(1)
            .write(Vec::new());
    }

    #[test]
    #[should_panic(expected = "dangling")]
    fn access_in_freed_memory() {
        let bytes = raw(32);
        let string = bytes.reinterpret_cast::<Vec<i8>>();
        string.write(vec![1]);
        bytes.delete();
        string.with(|s| s.len());
    }
}
