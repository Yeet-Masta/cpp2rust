#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn show_0(mut dirname: *const libc::c_char, mut __xpg_basename: *const libc::c_char) {
    libc::printf(
        (c"%s %s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (dirname),
        (__xpg_basename),
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: [libc::c_char; 11] = std::mem::transmute(*b"/usr/lib/x\0");
    let mut b: [libc::c_char; 11] = std::mem::transmute(*b"/usr/lib/x\0");
    show_0(
        (libc::dirname((a.as_mut_ptr()))).cast_const(),
        (libcc2rs::basename((b.as_mut_ptr()))).cast_const(),
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
