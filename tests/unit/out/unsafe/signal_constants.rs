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
    let mut a: Option<unsafe fn(i32)> =
        (std::mem::transmute::<usize, Option<unsafe fn(i32)>>(1 as usize));
    let mut b: Option<unsafe fn(i32)> =
        (std::mem::transmute::<usize, Option<unsafe fn(i32)>>(0 as usize));
    let mut c: Option<unsafe fn(i32)> =
        (std::mem::transmute::<usize, Option<unsafe fn(i32)>>(-1_i32 as usize));
    libc::printf(
        (c"%d %d %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((a) == (std::mem::transmute::<usize, Option<unsafe fn(i32)>>(1 as usize))) as i32),
        (((b).is_none()) as i32),
        (((c) == (std::mem::transmute::<usize, Option<unsafe fn(i32)>>(-1_i32 as usize))) as i32),
        (((a) == (c)) as i32),
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
