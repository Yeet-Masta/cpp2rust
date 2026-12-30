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
    let mut args: Vec<Vec<u8>> = std::env::args()
        .map(|arg| arg.as_bytes().to_vec())
        .collect();
    args.iter_mut().for_each(|v| v.push(0));
    let mut argv: Vec<*mut libc::c_char> = args
        .iter()
        .map(|arg| arg.as_ptr() as *mut libc::c_char)
        .collect();
    argv.push(::std::ptr::null_mut());
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0((argv.len() - 1) as i32, argv.as_mut_ptr()) as i32)
    }
}
unsafe fn main_0(mut c: i32, mut v: *mut *mut libc::c_char) -> i32 {
    let mut a: i32 = c;
    if ((((a) == (1)) && (a != 0) && (!(a != 0)))
        || ((a) > (0))
        || ((a) == (7))
        || (((a) == (9)) || ((a) == (10))))
    {
        libc::puts(((c"x".as_ptr().cast_mut()).cast_const()));
    }
    let mut r: i32 = (((a != 0) || ((c) > (3)) || ((a) < (0))) as i32);
    'loop_: while ((a != 0) && (c != 0) && (r != 0)) {
        a = 0;
    }
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (r),
        (((a != 0) || (r != 0) || (c != 0)) as i32),
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
