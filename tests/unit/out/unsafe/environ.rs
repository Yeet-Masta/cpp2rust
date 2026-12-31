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
    let mut n: i32 = 0;
    {
        let mut e: *mut *mut libc::c_char = (*libcc2rs::environ_unsafe());
        'loop_: while !(*e).is_null() {
            'for_body: {
                n.prefix_inc();
            }
            e.prefix_inc();
        }
    }
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((n) > (0)) as i32),
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
