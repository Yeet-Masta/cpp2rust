// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::ffi::c_void;
use std::rc::Rc;
use std::sync::{Mutex, MutexGuard, PoisonError};

use crate::rc::Ptr;
use crate::{AsPointer, Value};

unsafe extern "C" {
    #[cfg(target_os = "linux")]
    #[link_name = "malloc_usable_size"]
    fn platform_malloc_size(ptr: *mut c_void) -> usize;

    #[cfg(target_os = "macos")]
    #[link_name = "malloc_size"]
    fn platform_malloc_size(ptr: *const c_void) -> usize;

    #[cfg(target_os = "linux")]
    #[link_name = "__errno_location"]
    fn platform_errno_location() -> *mut i32;

    #[cfg(target_os = "macos")]
    #[link_name = "__error"]
    fn platform_errno_location() -> *mut i32;
}

/// # Safety
///
/// The pointer `ptr` must be a pointer to a block of memory allocated by
/// the appropriate allocator (e.g., `malloc`).
// The memory must not have been deallocated.
pub unsafe fn malloc_usable_size(ptr: *mut c_void) -> usize {
    // An empty array isn't allocated.
    if (ptr as usize) < 4096 {
        return 0;
    }
    #[cfg(target_os = "linux")]
    {
        unsafe { platform_malloc_size(ptr) }
    }
    #[cfg(target_os = "macos")]
    {
        unsafe { platform_malloc_size(ptr as *const c_void) }
    }
}

// The lengths of the arrays made with new[] whose elements delete[] destroys, by
// address.
static ARRAY_LENGTHS: Mutex<BTreeMap<usize, usize>> = Mutex::new(BTreeMap::new());

fn array_lengths() -> MutexGuard<'static, BTreeMap<usize, usize>> {
    ARRAY_LENGTHS.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The pointer that new[] returns for an array whose elements have a destructor.
pub fn leak_array<T>(array: &'static mut [T]) -> *mut T {
    if !array.is_empty() {
        array_lengths().insert(array.as_ptr() as usize, array.len());
    }
    array.as_mut_ptr()
}

/// The length of the array that `ptr`, which is about to be deleted, points to.
/// # Safety
/// `ptr` points to the first element of an array made with new[].
pub unsafe fn take_array_length<T>(ptr: *const T) -> usize {
    let length = array_lengths().remove(&(ptr as usize));
    length.unwrap_or_else(|| {
        let size = unsafe { malloc_usable_size(ptr as *mut c_void) };
        size / size_of::<T>().max(1)
    })
}

/// # Safety
///
/// Invokes the platform specific errno.
pub unsafe fn cpp2rust_errno_unsafe() -> *mut i32 {
    unsafe { platform_errno_location() }
}

crate::thread_static! {
    static ERRNO: Value<i32> = Rc::new(RefCell::new(0));
}

pub fn cpp2rust_errno() -> Ptr<i32> {
    ERRNO.with(AsPointer::as_pointer)
}
