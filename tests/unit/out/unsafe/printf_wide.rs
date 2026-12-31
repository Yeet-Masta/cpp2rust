#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct itimerspec {
    pub it_interval: ::libc::timespec,
    pub it_value: ::libc::timespec,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union sigval {
    pub sival_int: i32,
    pub sival_ptr: *mut ::libc::c_void,
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    libc::printf(
        (c"[%ls] [%8ls] [%-8ls] [%.3ls] [%lc] [%5lc]\n"
            .as_ptr()
            .cast_mut())
        .cast_const() as *const libc::c_char,
        ([
            104 as i32, 101 as i32, 108 as i32, 108 as i32, 111 as i32, 0 as i32,
        ]
        .as_ptr()
        .cast_mut()),
        ([104 as i32, 105 as i32, 0 as i32].as_ptr().cast_mut()),
        ([104 as i32, 105 as i32, 0 as i32].as_ptr().cast_mut()),
        ([
            104 as i32, 101 as i32, 108 as i32, 108 as i32, 111 as i32, 0 as i32,
        ]
        .as_ptr()
        .cast_mut()),
        (120 as i32),
        (121 as i32),
    );
    let mut b: [libc::c_char; 20] = [(0 as libc::c_char); 20];
    libc::snprintf(
        b.as_mut_ptr() as *mut libc::c_char,
        ::std::mem::size_of::<[libc::c_char; 20]>() as usize,
        (c"%ls".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ([119 as i32, 105 as i32, 100 as i32, 101 as i32, 0 as i32]
            .as_ptr()
            .cast_mut()),
    );
    libc::puts(((b.as_mut_ptr()).cast_const()));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
