// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Atomic operations on objects of any type. The unsafe model has threads, and
// all operations are sequentially consistent there.

use std::mem::{MaybeUninit, size_of, transmute_copy};
use std::sync::atomic::{
    AtomicBool, AtomicU8, AtomicU16, AtomicU32, AtomicU64, Ordering::SeqCst, fence,
};

use crate::{ByteRepr, Ptr, TriviallyCopyable, VolatileAccess, yield_turn};

// Runs f on the atomic of the size and alignment of the object, or, if there is
// none, the last expression, while no other such operation runs.
macro_rules! with_atomic {
    ($ptr:expr, $t:ty, |$atomic:ident, $int:ident| $f:expr, $locked:expr) => {
        match size_of::<$t>() {
            1 => with_atomic!(@ $ptr, AtomicU8, u8, $atomic, $int, $f),
            2 if $ptr.cast::<u16>().is_aligned() => {
                with_atomic!(@ $ptr, AtomicU16, u16, $atomic, $int, $f)
            }
            4 if $ptr.cast::<u32>().is_aligned() => {
                with_atomic!(@ $ptr, AtomicU32, u32, $atomic, $int, $f)
            }
            8 if $ptr.cast::<u64>().is_aligned() => {
                with_atomic!(@ $ptr, AtomicU64, u64, $atomic, $int, $f)
            }
            _ => {
                let _lock = Lock::new();
                $locked
            }
        }
    };
    (@ $ptr:expr, $type:ident, $int_type:ident, $atomic:ident, $int:ident, $f:expr) => {{
        type $int = $int_type;
        let $atomic =
            $type::from_ptr($ptr.cast::<$int_type>() as *const $int_type as *mut $int_type);
        $f
    }};
}

// Guards the objects that are too large for an atomic type.
struct Lock;

static LOCKED: AtomicBool = AtomicBool::new(false);

impl Lock {
    fn new() -> Self {
        while LOCKED.swap(true, SeqCst) {
            std::thread::yield_now();
        }
        Lock
    }
}

impl Drop for Lock {
    fn drop(&mut self) {
        LOCKED.store(false, SeqCst);
    }
}

unsafe fn same_bytes<T>(a: *const T, b: *const T) -> bool {
    unsafe {
        std::slice::from_raw_parts(a.cast::<MaybeUninit<u8>>(), size_of::<T>())
            .iter()
            .zip(std::slice::from_raw_parts(
                b.cast::<MaybeUninit<u8>>(),
                size_of::<T>(),
            ))
            .all(|(a, b)| a.assume_init() == b.assume_init())
    }
}

/// # Safety
/// The pointer is to an object that is only accessed atomically.
pub unsafe fn atomic_load_unsafe<T>(ptr: *const T) -> T {
    unsafe {
        with_atomic!(
            ptr,
            T,
            |atomic, Int| transmute_copy::<Int, T>(&atomic.load(SeqCst)),
            ptr.read_unaligned()
        )
    }
}

/// # Safety
/// The pointer is to an object that is only accessed atomically.
pub unsafe fn atomic_store_unsafe<T>(ptr: *mut T, value: T) {
    unsafe {
        with_atomic!(
            ptr,
            T,
            |atomic, Int| atomic.store(transmute_copy::<T, Int>(&value), SeqCst),
            ptr.write_unaligned(value)
        )
    }
}

/// # Safety
/// The pointer is to an object that is only accessed atomically.
pub unsafe fn atomic_exchange_unsafe<T>(ptr: *mut T, value: T) -> T {
    unsafe {
        with_atomic!(
            ptr,
            T,
            |atomic, Int| transmute_copy::<Int, T>(
                &atomic.swap(transmute_copy::<T, Int>(&value), SeqCst)
            ),
            {
                let old = ptr.read_unaligned();
                ptr.write_unaligned(value);
                old
            }
        )
    }
}

/// Stores desired if the object has the bytes of expected, which is set to its
/// value otherwise.
///
/// # Safety
/// The pointer is to an object that is only accessed atomically.
pub unsafe fn atomic_compare_exchange_unsafe<T>(ptr: *mut T, expected: *mut T, desired: T) -> bool {
    unsafe {
        with_atomic!(
            ptr,
            T,
            |atomic, Int| match atomic.compare_exchange(
                expected.cast::<Int>().read_unaligned(),
                transmute_copy::<T, Int>(&desired),
                SeqCst,
                SeqCst
            ) {
                Ok(_) => true,
                Err(value) => {
                    expected.cast::<Int>().write_unaligned(value);
                    false
                }
            },
            {
                let same = same_bytes(ptr, expected);
                if same {
                    ptr.write_unaligned(desired);
                } else {
                    expected.write_unaligned(ptr.read_unaligned());
                }
                same
            }
        )
    }
}

/// Replaces the value of the object with f of it, and returns both.
///
/// # Safety
/// The pointer is to an object that is only accessed atomically.
pub unsafe fn atomic_update_unsafe<T: Copy>(ptr: *mut T, f: impl Fn(T) -> T) -> (T, T) {
    unsafe {
        let mut old = atomic_load_unsafe(ptr);
        loop {
            let new = f(old);
            if atomic_compare_exchange_unsafe(ptr, &mut old, new) {
                return (old, new);
            }
        }
    }
}

// The accesses of a volatile object, which the compiler can't remove, repeat or
// reorder among themselves, e.g. as a signal handler or a device sees them.
/// # Safety
/// The pointer is to an object.
pub unsafe fn volatile_load_unsafe<T>(ptr: *mut T) -> T {
    unsafe { ptr.read_volatile() }
}

/// # Safety
/// The pointer is to an object.
pub unsafe fn volatile_store_unsafe<T>(ptr: *mut T, value: T) {
    unsafe { ptr.write_volatile(value) }
}

/// Returns the values before and after.
///
/// # Safety
/// The pointer is to an object.
pub unsafe fn volatile_update_unsafe<T: Clone>(ptr: *mut T, f: impl Fn(T) -> T) -> (T, T) {
    unsafe {
        let old = ptr.read_volatile();
        let new = f(old.clone());
        ptr.write_volatile(new.clone());
        (old, new)
    }
}

pub fn atomic_fence() {
    fence(SeqCst);
}

pub fn atomic_load<T: TriviallyCopyable + ByteRepr>(ptr: Ptr<T>) -> T {
    // Another thread may have to store the value that a loop waits for.
    yield_turn();
    let _access = VolatileAccess::new();
    ptr.read()
}

pub fn atomic_store<T: TriviallyCopyable + ByteRepr>(ptr: Ptr<T>, value: T) {
    let _access = VolatileAccess::new();
    ptr.write(value);
}

pub fn atomic_exchange<T: TriviallyCopyable + ByteRepr>(ptr: Ptr<T>, value: T) -> T {
    let _access = VolatileAccess::new();
    let old = ptr.read();
    ptr.write(value);
    old
}

/// Like atomic_compare_exchange_unsafe, but same compares the values.
pub fn atomic_compare_exchange<T: TriviallyCopyable + ByteRepr>(
    ptr: Ptr<T>,
    expected: Ptr<T>,
    desired: T,
    same: impl Fn(&T, &T) -> bool,
) -> bool {
    let _access = VolatileAccess::new();
    let value = ptr.read();
    let equal = same(&value, &expected.read());
    if equal {
        ptr.write(desired);
    } else {
        expected.write(value);
    }
    equal
}

/// Whether the values have the same bytes.
pub fn atomic_same_bytes<T: ByteRepr>(a: &T, b: &T) -> bool {
    let bytes = |value: &T| {
        let mut bytes = vec![0; value.value_byte_size()];
        value.to_bytes(&mut bytes);
        bytes
    };
    bytes(a) == bytes(b)
}

pub fn atomic_update<T: TriviallyCopyable + ByteRepr + Clone>(
    ptr: Ptr<T>,
    f: impl Fn(T) -> T,
) -> (T, T) {
    let _access = VolatileAccess::new();
    let old = ptr.read();
    let new = f(old.clone());
    ptr.write(new.clone());
    (old, new)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn large_objects() {
        let mut object = [1u64, 2, 3];
        let mut expected = [1u64, 2, 4];
        unsafe {
            assert!(!atomic_compare_exchange_unsafe(
                &mut object,
                &mut expected,
                [0; 3]
            ));
            assert_eq!(expected, [1, 2, 3]);
            assert!(atomic_compare_exchange_unsafe(
                &mut object,
                &mut expected,
                [7; 3]
            ));
            assert_eq!(atomic_exchange_unsafe(&mut object, [8; 3]), [7; 3]);
            assert_eq!(atomic_load_unsafe(&object), [8; 3]);
        }
    }

    #[test]
    fn updates_of_threads() {
        static mut COUNT: f32 = 0.0;
        let threads: Vec<_> = (0..4)
            .map(|_| {
                std::thread::spawn(|| {
                    for _ in 0..100 {
                        unsafe { atomic_update_unsafe(&raw mut COUNT, |v| v + 1.0) };
                    }
                })
            })
            .collect();
        for thread in threads {
            thread.join().unwrap();
        }
        assert_eq!(unsafe { atomic_load_unsafe(&raw const COUNT) }, 400.0);
    }
}
