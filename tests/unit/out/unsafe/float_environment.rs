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
    libcc2rs::feclearexcept((((((32) | (4)) | (16)) | (8)) | (1)));
    let mut z: f64 = 0_f64;
    let mut o: f64 = 1_f64;
    let mut three: f64 = 3_f64;
    let mut r: f64 = ::std::hint::black_box(
        ((::libcc2rs::volatile_load_unsafe(&mut o)) / (::libcc2rs::volatile_load_unsafe(&mut z))),
    );
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((libcc2rs::fetestexcept((4))) != (0)) as i32),
        (((libcc2rs::fegetround()) == (0)) as i32),
    );
    libcc2rs::feraiseexcept(((1) | (8)));
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((libcc2rs::fetestexcept(((1) | (8)))) == ((1) | (8))) as i32),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libcc2rs::fesetround((2048))),
    );
    let mut up: f64 = ::std::hint::black_box(
        ((::libcc2rs::volatile_load_unsafe(&mut o))
            / (::libcc2rs::volatile_load_unsafe(&mut three))),
    );
    libcc2rs::fesetround((1024));
    let mut down: f64 = ::std::hint::black_box(
        ((::libcc2rs::volatile_load_unsafe(&mut o))
            / (::libcc2rs::volatile_load_unsafe(&mut three))),
    );
    libc::printf(
        (c"%d %d %g\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((::libcc2rs::volatile_load_unsafe(&mut up))
            > (::libcc2rs::volatile_load_unsafe(&mut down))) as i32),
        (((libcc2rs::math::isinf_sign((::libcc2rs::volatile_load_unsafe(&mut r)) as f64)) != (0))
            as i32),
        ((2.5_f64).round_ties_even()),
    );
    libcc2rs::fesetround((0));
    libc::printf(
        (c"%g\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((2.5_f64).round_ties_even()),
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
