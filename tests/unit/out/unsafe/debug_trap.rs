#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn on_trap_0(mut s: i32) {
    libc::printf(
        (c"trap %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((s) == (5)) as i32),
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    libcc2rs::set_signal_handler_unsafe((5), (Some(on_trap_0 as unsafe fn(i32))));
    libcc2rs::raise_signal_unsafe(libc::SIGTRAP);
    libc::puts(((c"after".as_ptr().cast_mut()).cast_const()));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
