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
    object!(vec_, CxxVector<u32>, |vec_| Constructor::construct(
        vec_,
        ()
    ));
    CxxVector::push_back((&mut vec_).bind_lvalue(), 67305985_u32);
    CxxVector::push_back((&mut vec_).bind_lvalue(), 134678021_u32);
    let mut bytes: *mut u8 = ((vec_).data()) as *mut u8;
    assert!(((*bytes.offset((0) as isize)) as i32) == (1));
    assert!(((*bytes.offset((1) as isize)) as i32) == (2));
    assert!(((*bytes.offset((2) as isize)) as i32) == (3));
    assert!(((*bytes.offset((3) as isize)) as i32) == (4));
    assert!(((*bytes.offset((4) as isize)) as i32) == (5));
    assert!(((*bytes.offset((7) as isize)) as i32) == (8));
    (*bytes.offset((4) as isize)) = 255_u8;
    assert!((*(vec_).element(1_usize)) == (134678271_u32));
    return 0;
}
pub unsafe fn allocator_allocate_0(
    self_: LvalueRef<CxxAllocator<u32>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut u32 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<u32>;
    return <CxxAllocator<u32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_1(_a0: LvalueRef<Const<CxxAllocator<u32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<u32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<u32>() as u64) as usize;
}
pub unsafe fn allocator_construct_2(
    _a0: LvalueRef<CxxAllocator<u32>>,
    mut object: *mut u32,
    args: RvalueRef<u32>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<u32>;
    let args = args.as_ptr() as *mut u32;
    {
        let __p: *mut u32 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_destroy_3(_a0: LvalueRef<CxxAllocator<u32>>, mut object: *mut u32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<u32>;
}
pub unsafe fn __cpp2rust_init_globals() {}
