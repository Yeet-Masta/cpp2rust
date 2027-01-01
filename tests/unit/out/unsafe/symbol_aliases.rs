#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn impl_0(mut x: i32) -> i32 {
    return ((x) * (2));
}
pub static mut counter_1: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 3 });
pub unsafe fn resolve_2() -> Option<unsafe fn(i32) -> i32> {
    return Some(impl_0 as unsafe fn(i32) -> i32);
}
pub unsafe fn chosen_3(mut x: i32) -> i32 {
    return (resolve_2()).unwrap()(x);
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut counter_1)).postfix_inc();
    libc::printf(
        (c"%d %d %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (impl_0(2)),
        (impl_0(3)),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut counter_1)),
        (chosen_3(4)),
    );
    let mut f: Option<unsafe fn(i32) -> i32> = Some(impl_0 as unsafe fn(i32) -> i32);
    return (((f).unwrap()(1)) - (2));
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const counter_1);
}
