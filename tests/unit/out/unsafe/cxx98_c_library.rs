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
    libc::printf(
        c"%g %g %d %zu\n".as_ptr() as *const libc::c_char,
        (2_f64).sqrt(),
        (-1.5_f64).abs(),
        (-3_i32).abs(),
        libc::strlen(c"abc".as_ptr()),
    );
    let mut p: *mut libc::c_char = (c_malloc(4_usize)) as *mut libc::c_char;
    libc::strcpy(p, c"ok".as_ptr());
    libc::puts((p).cast_const());
    c_free(p as *mut ::libc::c_void);
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
