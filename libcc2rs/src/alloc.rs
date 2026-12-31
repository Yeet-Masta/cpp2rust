// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::rc::Ptr;
use crate::void::AnyPtr;

pub fn c_malloc(a0: usize) -> AnyPtr {
    Ptr::alloc_array(vec![0u8; a0].into_boxed_slice()).to_any()
}

pub fn c_aligned_alloc(align: usize, size: usize) -> AnyPtr {
    if !align.is_power_of_two() {
        crate::cpp2rust_errno().write(libc::EINVAL);
        return AnyPtr::default();
    }
    let memory = c_malloc(size);
    crate::escape::align_address(&memory, align);
    memory
}

pub fn c_free(a0: AnyPtr) {
    if !a0.is_null() {
        a0.reinterpret_cast::<u8>().delete();
    }
}

/// The memory that a function allocates with `alloca`, which is freed when it
/// returns.
#[derive(Default)]
pub struct Frame {
    memory: std::cell::RefCell<Vec<AnyPtr>>,
    memory_unsafe: std::cell::RefCell<Vec<Box<[u128]>>>,
}

impl Frame {
    pub fn alloca(&self, size: usize) -> AnyPtr {
        let ptr = c_malloc(size);
        self.memory.borrow_mut().push(ptr.clone());
        ptr
    }

    pub fn alloca_unsafe(&self, size: usize) -> *mut libc::c_void {
        let mut block = vec![0u128; size.div_ceil(16)].into_boxed_slice();
        let ptr = block.as_mut_ptr().cast();
        self.memory_unsafe.borrow_mut().push(block);
        ptr
    }
}

impl Drop for Frame {
    fn drop(&mut self) {
        for ptr in self.memory.take() {
            c_free(ptr);
        }
    }
}

pub fn c_realloc(a0: AnyPtr, a1: usize) -> AnyPtr {
    if a0.is_null() {
        return c_malloc(a1);
    }
    let __new = Ptr::alloc_array(vec![0u8; a1].into_boxed_slice()).to_any();
    let __src = a0.reinterpret_cast::<u8>();
    let __n = a1.min(__src.len());
    __new.memcpy(&a0, __n);
    __src.delete();
    __new
}

pub fn c_calloc(a0: usize, a1: usize) -> AnyPtr {
    Ptr::alloc_array(vec![0u8; a0 * a1].into_boxed_slice()).to_any()
}

pub fn c_strdup(a0: Ptr<i8>) -> Ptr<i8> {
    let mut bytes = a0.to_c_bytes();
    bytes.push(0);
    Ptr::alloc_array(bytes.into_boxed_slice())
}

/// Allocates a C string.
pub fn c_string(bytes: &[u8]) -> Ptr<i8> {
    let chars = bytes.iter().chain([&0]).map(|&byte| byte as i8);
    Ptr::alloc_array(chars.collect())
}

/// # Safety
///
/// Same contract as C's `malloc`.
pub unsafe fn c_malloc_unsafe(a0: usize) -> *mut libc::c_void {
    unsafe { libc::malloc(a0) }
}

/// The memory of `operator new` with an alignment.
///
/// # Safety
///
/// Same contract as C's `aligned_alloc`, for any size.
pub unsafe fn c_aligned_malloc_unsafe(size: usize, alignment: usize) -> *mut libc::c_void {
    unsafe { libc::aligned_alloc(alignment, size.max(1).next_multiple_of(alignment)) }
}

/// # Safety
///
/// Same contract as C's `free`.
pub unsafe fn c_free_unsafe(a0: *mut libc::c_void) {
    unsafe { libc::free(a0) }
}

/// # Safety
///
/// Same contract as C's `realloc`.
pub unsafe fn c_realloc_unsafe(a0: *mut libc::c_void, a1: usize) -> *mut libc::c_void {
    unsafe { libc::realloc(a0, a1) }
}

/// # Safety
///
/// Same contract as C's `calloc`.
pub unsafe fn c_calloc_unsafe(a0: usize, a1: usize) -> *mut libc::c_void {
    unsafe { libc::calloc(a0, a1) }
}

/// # Safety
///
/// Same contract as C's `strdup`.
pub unsafe fn c_strdup_unsafe(a0: *const libc::c_char) -> *mut libc::c_char {
    unsafe { libc::strdup(a0) }
}
