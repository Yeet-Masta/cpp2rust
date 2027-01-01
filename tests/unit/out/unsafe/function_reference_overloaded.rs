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
    let mut f: Option<unsafe fn(i32) -> i32> = Some(abs_pointer_0 as unsafe fn(i32) -> i32);
    let mut g: Option<unsafe fn(i32) -> i32> = Some(abs_pointer_0 as unsafe fn(i32) -> i32);
    let mut h: Option<unsafe fn(f64) -> f64> = Some(abs_pointer_1 as unsafe fn(f64) -> f64);
    libc::printf(
        c"%d %d %g\n".as_ptr() as *const libc::c_char,
        (f).unwrap()(-3_i32),
        (g).unwrap()(-4_i32),
        (h).unwrap()(-1.5_f64),
    );
    0
}
pub unsafe fn abs_pointer_0(mut arg0: i32) -> i32 {
    return (arg0).abs();
}
pub unsafe fn abs_pointer_1(mut arg0: f64) -> f64 {
    return (arg0).abs();
}
pub unsafe fn __cpp2rust_init_globals() {}
