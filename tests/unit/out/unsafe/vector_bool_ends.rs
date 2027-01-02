#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(x, CxxVector<bool>, |x| Constructor::construct(
        x,
        (3_usize,)
    ));
    {
        temporary!(__tmp_1: *mut bool = ZeroInitialization::zero_init());
        match (temporary!(__tmp_1 = (x).front()) as *mut *mut bool,) {
            (__tmp_0,) => {
                *(*__tmp_0) = true;
                *__tmp_0
            }
        }
    };
    {
        temporary!(__tmp_3: *mut bool = ZeroInitialization::zero_init());
        match (temporary!(__tmp_3 = (x).back()) as *mut *mut bool,) {
            (__tmp_2,) => {
                *(*__tmp_2) = true;
                *__tmp_2
            }
        }
    };
    let mut r: *mut bool = (x).back();
    let mut q: *mut bool = (x).front();
    {
        *(q) = false;
        q
    };
    let c: *const CxxVector<bool> = &x;
    libc::printf(
        c"%d%d%d %d %d %d\n".as_ptr() as *const libc::c_char,
        (*((x).element(0_usize))) as i32,
        (*((x).element(1_usize))) as i32,
        (*((x).element(2_usize))) as i32,
        if *(*c).front() { 1 } else { 0 },
        if *(*c).back() { 1 } else { 0 },
        if *(r) { 1 } else { 0 },
    );
    if *((x).back()) {
        libc::puts(c"yes".as_ptr());
    }
    let mut b: bool = *((x).front());
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        ((b) || (!(*((x).back())))) as i32,
    );
    0
}
pub unsafe fn allocator_allocate_0(
    self_: LvalueRef<CxxAllocator<bool>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut bool {
    let self_ = self_.as_ptr() as *mut CxxAllocator<bool>;
    return <CxxAllocator<bool> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_1(_a0: LvalueRef<Const<CxxAllocator<bool>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<bool>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<bool>() as u64) as usize;
}
pub unsafe fn allocator_construct_2(_a0: LvalueRef<CxxAllocator<bool>>, mut object: *mut bool) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<bool>;
    {
        let __p: *mut bool = (object as *mut ::libc::c_void).cast();
        (__p).write(false);
        __p
    };
}
pub unsafe fn allocator_destroy_3(_a0: LvalueRef<CxxAllocator<bool>>, mut object: *mut bool) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<bool>;
}
pub unsafe fn __cpp2rust_init_globals() {}
