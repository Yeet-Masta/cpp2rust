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
    let mut p: UniquePtr<i32> = UniquePtr::<i32>::make(10);
    let _dtor_p = DestroyGuard::new(&raw mut p);
    (*(p).get()) += 5;
    (*(p).get()) -= 3;
    (*(p).get()) *= 2;
    let mut q: UniquePtr<i32> = UniquePtr::<i32>::make(1);
    let _dtor_q = DestroyGuard::new(&raw mut q);
    let mut sum: i32 = ((*(p).get()) + (*(q).get()));
    assert!(((sum) == (25)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
