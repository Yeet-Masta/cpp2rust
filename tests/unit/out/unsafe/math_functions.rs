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
    let mut x: f64 = 2.5_f64;
    let mut f: f32 = 1.5_f32;
    let mut e: i32 = 0_i32;
    let mut ip: f64 = 0_f64;
    libc::printf(
        (c"%g %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ({
            let (__result, __out) = libcc2rs::math::frexp((x));
            *(&mut e as *mut i32) = __out;
            __result
        }),
        (e),
    );
    libc::printf(
        (c"%g %g\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ({
            let __x = (x);
            let __out = __x.trunc();
            *(&mut ip as *mut f64) = __out;
            if __x.is_infinite() {
                0.0_f64.copysign(__x)
            } else {
                (__x - __out).copysign(__x)
            }
        }),
        (ip),
    );
    libc::printf(
        (c"%g %g %g %ld\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((4_f64).sqrt()) as f64),
        ((libcc2rs::math::erff((f))) as f64),
        ((x).mul_add((x), (1_f64))),
        ((x).round_ties_even() as i64),
    );
    libc::printf(
        (c"%d %d %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((((x).is_nan() as i32) != (0)) as i32),
        (((libcc2rs::math::isinf_sign((x) as f64)) != (0)) as i32),
        ((((x).is_finite() as i32) != (0)) as i32),
        ((((-x).is_sign_negative() as i32) != (0)) as i32),
    );
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((((x).is_normal() as i32) != (0)) as i32),
        (((x) > (f as f64)) as i32),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((match (0_f64).classify() {
            std::num::FpCategory::Nan => (0),
            std::num::FpCategory::Infinite => (1),
            std::num::FpCategory::Normal => (4),
            std::num::FpCategory::Subnormal => (3),
            std::num::FpCategory::Zero => (2),
        }) == (2)) as i32),
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
