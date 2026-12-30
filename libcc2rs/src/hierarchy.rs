// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Conversions between pointers to classes and pointers to their bases, which
// are fields of the structs of the classes.

use std::any::Any;
use std::cell::RefCell;
use std::rc::Rc;

use crate::field::Root;
use crate::rc::{FieldShape, Ptr, PtrKind, upgrade};
use crate::{ByteRepr, Record};

// The pointer to the base at field `field`, or fields of fields, of the struct
// that `ptr` points to. The base of null is null.
#[macro_export]
macro_rules! base_ptr {
    ($ptr:expr, $($field:ident).+) => {{
        let __p = $ptr;
        if __p.is_null() {
            ::core::ptr::null_mut()
        } else {
            (&raw const (*__p).$($field).+).cast_mut()
        }
    }};
}

// The pointer to the $record whose base at field `field` is the struct that
// `ptr` points to.
#[macro_export]
macro_rules! derived_ptr {
    ($ptr:expr, $record:ty, $($field:ident).+) => {{
        let __p = $ptr;
        if __p.is_null() {
            ::core::ptr::null_mut()
        } else {
            (__p as *mut u8)
                .sub(::core::mem::offset_of!($record, $($field).+))
                .cast::<$record>()
        }
    }};
}

impl<T> Ptr<T> {
    // Conversions between pointers to classes of a hierarchy keep null.
    #[inline]
    pub fn map_non_null<U>(&self, f: impl FnOnce(&Self) -> Ptr<U>) -> Ptr<U> {
        if self.is_null() { Ptr::null() } else { f(self) }
    }
}

impl<T: ByteRepr> Ptr<T> {
    // The pointer to the struct D whose base at byte `offset` is the struct
    // that self points to.
    pub fn derived_ptr<D: Record>(&self, offset: usize) -> Ptr<D> {
        match &self.kind {
            PtrKind::Null => Ptr::null(),
            PtrKind::Field(root, _, FieldShape::Single) => {
                let start = self
                    .offset
                    .checked_sub(offset)
                    .unwrap_or_else(|| not_a_base::<D>());
                whole_value(root.clone(), start).unwrap_or_else(|| Ptr {
                    offset: start,
                    kind: PtrKind::Field(root.clone(), 0, FieldShape::Single),
                })
            }
            PtrKind::Nested(parent) => parent
                .container()
                .and_then(|container| container.downcast_ref::<Ptr<D>>())
                .unwrap_or_else(|| not_a_base::<D>())
                .clone(),
            PtrKind::Address(_) => Ptr::from_int(self.offset.wrapping_sub(offset)),
            _ => {
                let (alloc, byte_offset) = self.original_alloc().unwrap();
                Ptr::from_original_alloc(alloc, byte_offset.wrapping_sub(offset))
            }
        }
    }
}

#[cold]
fn not_a_base<D>() -> ! {
    panic!(
        "ub: the object is not a base of a {}",
        std::any::type_name::<D>()
    )
}

// The pointer to the D at byte `offset` of `root`, if the Value is a D, or an
// array or vector of them. Unlike a pointer to a field, it can be deleted and
// moved to other elements.
fn whole_value<D: Record>(root: std::rc::Weak<dyn Root>, offset: usize) -> Option<Ptr<D>> {
    let root = upgrade(&root) as Rc<dyn Any>;
    if offset == 0
        && let Ok(value) = root.clone().downcast::<RefCell<D>>()
    {
        return Some(Ptr {
            offset: 0,
            kind: PtrKind::HeapSingle(Rc::downgrade(&value)),
        });
    }
    let size = D::byte_size();
    if size == 0 || !offset.is_multiple_of(size) {
        return None;
    }
    let kind = match root.downcast::<RefCell<Box<[D]>>>() {
        Ok(array) => PtrKind::HeapArray(Rc::downgrade(&array)),
        Err(root) => PtrKind::HeapVec(Rc::downgrade(&root.downcast::<RefCell<Vec<D>>>().ok()?)),
    };
    Some(Ptr {
        offset: offset / size,
        kind,
    })
}

// The conversion of a pointer to an object into one to its base B.
pub trait Upcast<B>: Sized {
    fn upcast(ptr: Ptr<Self>) -> Ptr<B>;
}

impl<T> Upcast<T> for T {
    #[inline]
    fn upcast(ptr: Ptr<T>) -> Ptr<T> {
        ptr
    }
}

// As Upcast, in the unsafe model.
pub trait UpcastUnsafe<B>: Sized {
    /// # Safety
    /// `ptr` is null or points to a live object.
    unsafe fn upcast(ptr: *mut Self) -> *mut B;
}

impl<T> UpcastUnsafe<T> for T {
    #[inline]
    unsafe fn upcast(ptr: *mut T) -> *mut T {
        ptr
    }
}

// The static_cast of a pointer to an object into one to the object of the
// derived class D that it is a base of.
pub trait Downcast<D>: Sized {
    fn downcast(ptr: Ptr<Self>) -> Ptr<D>;
}

// As Downcast, in the unsafe model.
pub trait DowncastUnsafe<D>: Sized {
    /// # Safety
    /// `ptr` is null or points to the base of a live object of type D.
    unsafe fn downcast(ptr: *mut Self) -> *mut D;
}

// A class with virtual methods, whose objects dynamic_cast can convert.
pub trait Polymorphic: Sized {
    fn dynamic_cast<D: 'static>(ptr: Ptr<Self>) -> Ptr<D>;
}

// As Polymorphic, in the unsafe model.
pub trait PolymorphicUnsafe: Sized {
    /// # Safety
    /// `ptr` is null or points to a live object.
    unsafe fn dynamic_cast<D: 'static>(ptr: *mut Self) -> *mut D;
}
