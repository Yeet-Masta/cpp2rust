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
    object!(v, CxxVector<bool>, |v| Constructor::construct(
        v,
        (
            (&mut (CxxInitializerList::new(&mut ([true,]) as *const bool, 1)))
                .bind_parameter_object(),
        )
    ));
    assert!(*((v).element(0_usize)));
    let mut r: *mut bool = (v).element(0_usize);
    let mut copy: *mut bool = r;
    assert!(*(copy));
    return 0;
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
pub unsafe fn allocator_construct_2(
    _a0: LvalueRef<CxxAllocator<bool>>,
    mut object: *mut bool,
    args: LvalueRef<Const<bool>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<bool>;
    let args = args.as_ptr() as *const bool;
    {
        let __p: *mut bool = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_3(
    _a0: LvalueRef<CxxAllocator<bool>>,
    mut object: *mut bool,
    args: RvalueRef<bool>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<bool>;
    let args = args.as_ptr() as *mut bool;
    {
        let __p: *mut bool = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_destroy_4(_a0: LvalueRef<CxxAllocator<bool>>, mut object: *mut bool) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<bool>;
}
pub unsafe fn __cpp2rust_init_globals() {}
