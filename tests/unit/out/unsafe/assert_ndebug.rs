#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut calls_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub unsafe fn count_1() -> i32 {
    return (*(*std::cell::LazyCell::force_mut(&mut *&raw mut calls_0)).prefix_inc());
}
pub unsafe fn without_2() -> i32 {
    {};
    {};
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut calls_0));
}
pub unsafe fn with_3() -> i32 {
    assert!(((count_1()) == (1)));
    let mut p: *const libc::c_char = (c"x".as_ptr().cast_mut()).cast_const();
    assert!((!(p).is_null()));
    assert!(((!(p).is_null()) && (!(c"message".as_ptr().cast_mut()).is_null())));
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut calls_0));
}
pub unsafe fn again_4(mut x: i32) -> i32 {
    if (x != 0) {
        {};
    } else {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut calls_0)) = 10;
    }
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut calls_0));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    libc::printf(
        (c"%d %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (without_2()),
        (with_3()),
        (again_4(1)),
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const calls_0);
}
