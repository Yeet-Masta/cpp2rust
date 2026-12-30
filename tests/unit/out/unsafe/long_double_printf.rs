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
    let mut x: f64 = 1.5_f64;
    let mut b: [libc::c_char; 64] = [(0 as libc::c_char); 64];
    libcc2rs::unsafe_va::vprintf(
        (c"%Lf %.3Le %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        [(x).into(), ((x) * (2_f64)).into(), (7).into()].as_ptr(),
    );
    libcc2rs::unsafe_va::vsnprintf(
        b.as_mut_ptr() as *mut libc::c_char,
        64_usize as usize,
        (c"%.*Lg|%s".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        [(5).into(), (x).into(), (c"s".as_ptr().cast_mut()).into()].as_ptr(),
    );
    libc::puts(((b.as_mut_ptr()).cast_const()));
    let mut y: f64 = 0_f64;
    libcc2rs::unsafe_va::vsscanf(
        (c"2.25".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (c"%Lf".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        [(&mut y as *mut f64).into()].as_ptr(),
    );
    libcc2rs::unsafe_va::vprintf(
        (c"%Lg\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        [(y).into()].as_ptr(),
    );
    libcc2rs::unsafe_va::vfprintf(
        c_stdout() as *mut ::libc::FILE,
        (c"%Lf\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        [(y).into()].as_ptr(),
    );
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
