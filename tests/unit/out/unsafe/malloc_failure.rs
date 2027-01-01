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
unsafe fn main_0(mut argc: i32, mut argv: *mut *mut libc::c_char) -> i32 {
    let mut big: usize = (1 as usize) << ((60) + (argc));
    let mut p: *mut libc::c_char = c_malloc(3_usize) as *mut libc::c_char;
    (*p.offset((1) as isize)) = 7 as libc::c_char;
    (*libcc2rs::cpp2rust_errno_unsafe()) = 0;
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((c_malloc(big)).is_null()) as i32,
        ((*libcc2rs::cpp2rust_errno_unsafe()) == (libc::ENOMEM)) as i32,
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((c_realloc(p as *mut ::libc::c_void, big)).is_null()) as i32,
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((c_calloc(big, 32_usize)).is_null()) as i32,
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((libc::aligned_alloc(64_usize, big)).is_null()) as i32,
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (*p.offset((1) as isize)) as i32,
    );
    c_free(p as *mut ::libc::c_void);
    p = c_malloc(0_usize) as *mut libc::c_char;
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (!((p).is_null())) as i32,
    );
    c_free(p as *mut ::libc::c_void);
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
