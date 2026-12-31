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
    libcc2rs::c_api::wprintf(
        ([
            37 as i32, 100 as i32, 32 as i32, 37 as i32, 108 as i32, 115 as i32, 32 as i32,
            37 as i32, 115 as i32, 10 as i32, 0 as i32,
        ]
        .as_ptr()
        .cast_mut())
        .cast_const() as *const i32,
        (5),
        ([119 as i32, 105 as i32, 100 as i32, 101 as i32, 0 as i32]
            .as_ptr()
            .cast_mut()),
        (c"narrow".as_ptr().cast_mut()),
    );
    libcc2rs::c_api::fputws(
        (([
            108 as i32, 105 as i32, 110 as i32, 101 as i32, 10 as i32, 0 as i32,
        ]
        .as_ptr()
        .cast_mut())
        .cast_const()),
        (c_stdout()),
    );
    libcc2rs::c_api::putwc((120 as i32), c_stdout());
    libcc2rs::c_api::fputwc((10 as i32), (c_stdout()));
    libcc2rs::c_api::fwprintf(
        c_stdout() as *mut ::libc::FILE,
        ([
            37 as i32, 53 as i32, 46 as i32, 49 as i32, 102 as i32, 124 as i32, 10 as i32, 0 as i32,
        ]
        .as_ptr()
        .cast_mut())
        .cast_const() as *const i32,
        (2.25_f64),
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
