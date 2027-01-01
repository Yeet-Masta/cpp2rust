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
        libcc2rs::cpp2rust_exit(main_0((argv.len() - 1) as i32, argv.as_mut_ptr().cast()) as i32)
    }
}
unsafe fn main_0(mut argc: i32, mut argv: *mut *const libc::c_char) -> i32 {
    let mut b: [libc::c_char; 4] = [0 as libc::c_char; 4];
    {
        let mut __tmp_0 = { b.as_mut_ptr() as *mut ::libc::c_void };
        if (4_u64 as usize) != 0 {
            ::std::ptr::copy_nonoverlapping(
                c"abc".as_ptr() as *const ::libc::c_void,
                __tmp_0,
                4_u64 as usize,
            )
        }
        (__tmp_0)
    };
    libc::printf(
        c"%d %s\n".as_ptr() as *const libc::c_char,
        (libc::strlen((b.as_mut_ptr()).cast_const())) as i32,
        b.as_mut_ptr(),
    );
    if (argc) > (5) {
        std::process::abort();
    }
    if !(!(*argv.offset((0) as isize)).is_null()) {
        std::process::abort();
    }
    libcc2rs::cpp2rust_exit(0);
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
