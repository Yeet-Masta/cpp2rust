#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn change_0(n: LvalueRef<UniquePtr<i32>>) {
    let n = (n.as_ptr() as *mut UniquePtr<i32>);
    let mut m: UniquePtr<i32> = UniquePtr::<i32>::make(20);
    let _dtor_m = DestroyGuard::new(&raw mut m);
    {
        let __p = (m).release();
        UniquePtr::reset((n).bind_lvalue(), __p);
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut n: UniquePtr<i32> = UniquePtr::<i32>::make(10);
    let _dtor_n = DestroyGuard::new(&raw mut n);
    change_0(LvalueRef::bind(&mut n));
    assert!(((*(n).get()) == (20)));
    let mut empty: UniquePtr<i32> = UniquePtr::default();
    let _dtor_empty = DestroyGuard::new(&raw mut empty);
    assert!(((empty).is_null()));
    assert!((!(n).is_null()));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
