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
    let mut i: i32 = 3;
    let mut d: f64 = 4_f64;
    libc::printf(
        (c"%s %s %s %s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (c"int".as_ptr().cast_mut()),
        (c"double".as_ptr().cast_mut()),
        (c"str".as_ptr().cast_mut()),
        (c"other".as_ptr().cast_mut()),
    );
    libc::printf(
        (c"%g %g\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((d).sqrt()),
        (((9_f32).sqrt()) as f64),
    );
    let mut a: i32 = 1;
    let mut b: i32 = 2;
    a = 7;
    b = 9;
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (a),
        (b),
    );
    libc::printf(
        (c"%d %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((f64::NAN).is_nan() as i32),
        ((f32::NAN).is_nan() as i32),
        ((f64::NAN).is_nan() as i32),
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
