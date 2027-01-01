#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub type foo = u32;
pub const foo_e0: foo = 0;
pub const foo_e1: foo = 1;
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct anon_0 {
    pub eval: foo,
}
pub static mut s_1: std::cell::LazyCell<anon_0> =
    std::cell::LazyCell::new(|| unsafe { <anon_0>::default() });
pub unsafe fn next_2(mut e: foo) -> foo {
    return (if (e as u32) == ((foo_e0 as i32) as u32) {
        foo_e1 as i32
    } else {
        foo_e0 as i32
    }) as foo;
}
pub unsafe fn early_3(mut x: i32) -> i32 {
    if x != 0 {
        return 0_i32;
    }
    return 3;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut s_1)).eval = next_2((foo_e0 as i32) as foo);
    switch!(
        match (*std::cell::LazyCell::force_mut(&mut *&raw mut s_1)).eval as u32 {
            __v if __v == ((foo_e0 as i32) as u32) => {
                libc::puts((c"0".as_ptr().cast_mut()).cast_const());
                break;
            }
            __v if __v == ((foo_e1 as i32) as u32) => {
                libc::puts((c"1".as_ptr().cast_mut()).cast_const());
            }
            _ => {}
        }
    );
    early_3(1);
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        early_3(0),
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const s_1);
}
