#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn change_0(p: LvalueRef<UniquePtr<i32>>) {
    let p = (p.as_ptr() as *mut UniquePtr<i32>);
    let mut q: UniquePtr<i32> = UniquePtr::<i32>::make(7);
    let _dtor_q = DestroyGuard::new(&raw mut q);
    {
        let __p = (q).release();
        UniquePtr::reset((p).bind_lvalue(), __p);
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: UniquePtr<i32> = UniquePtr::<i32>::make(5);
    let _dtor_a = DestroyGuard::new(&raw mut a);
    change_0(LvalueRef::bind(&mut a));
    assert!(((*(a).get()) == (7)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
