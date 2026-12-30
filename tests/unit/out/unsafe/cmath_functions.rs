#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn all_0(mut x: f64, mut y: f64) {
    let mut e: i32 = 0_i32;
    let mut ip: f64 = 0_f64;
    let mut q: i32 = 0_i32;
    libc::printf(
        c"%g %g %g %g %g %g\n".as_ptr() as *const libc::c_char,
        ((x).sqrt()),
        ((x).sin()),
        ((x).cos()),
        ((x).tan()),
        ((x).exp()),
        ((x).ln()),
    );
    libc::printf(
        c"%g %g %g %g %g %g\n".as_ptr() as *const libc::c_char,
        (libcc2rs::math::asinh((x))),
        (libcc2rs::math::acosh((x))),
        (libcc2rs::math::atanh((y))),
        (libcc2rs::math::erf((x))),
        (libcc2rs::math::tgamma((x))),
        (libcc2rs::math::lgamma((x))),
    );
    libc::printf(
        c"%g %g %g %g %g\n".as_ptr() as *const libc::c_char,
        ((x).powf((y))),
        ((x) % (y)),
        (libcc2rs::math::remainder((x), (y))),
        ((x).hypot((y))),
        ((x).mul_add((y), (x))),
    );
    libc::printf(
        c"%g %d ".as_ptr() as *const libc::c_char,
        ({
            let (__result, __out) = libcc2rs::math::frexp((x));
            *(&mut e as *mut i32) = __out;
            __result
        }),
        (e),
    );
    libc::printf(
        c"%g %g ".as_ptr() as *const libc::c_char,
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
        (ip as f64),
    );
    libc::printf(
        c"%g %d\n".as_ptr() as *const libc::c_char,
        ({
            let (__result, __out) = libcc2rs::math::remquo((x), (y));
            *(&mut q as *mut i32) = __out;
            __result
        }),
        ((q) & (7)),
    );
    libc::printf(
        c"%g %g %g %d %g\n".as_ptr() as *const libc::c_char,
        (libcc2rs::math::scalbn((x), (3))),
        (libcc2rs::math::scalbn((x), (-1_i32))),
        (libcc2rs::math::logb((x))),
        (libcc2rs::math::ilogb((x))),
        (libcc2rs::math::nextafter((x), (y))),
    );
    libc::printf(
        c"%ld %lld %ld %g %g %g\n".as_ptr() as *const libc::c_char,
        ((x).round() as i64),
        ((y).round() as i64),
        ((x).round_ties_even() as i64),
        ((x).round_ties_even()),
        ((y).round_ties_even()),
        (libcc2rs::math::fdim((x), (y))),
    );
    libc::printf(
        c"%d %d %d %d %d %d\n".as_ptr() as *const libc::c_char,
        (((x).is_nan()) as i32),
        (((x).is_infinite()) as i32),
        (((x).is_normal()) as i32),
        (((y).is_sign_negative()) as i32),
        (((libcc2rs::math::fpclassify((x).classify())) == (4)) as i32),
        (((x) > (y)) as i32),
    );
}
pub unsafe fn all_1(mut x: f32, mut y: f32) {
    let mut e: i32 = 0_i32;
    let mut ip: f32 = 0_f32;
    let mut q: i32 = 0_i32;
    libc::printf(
        c"%g %g %g %g %g %g\n".as_ptr() as *const libc::c_char,
        (((x).sqrt()) as f64),
        (((x).sin()) as f64),
        (((x).cos()) as f64),
        (((x).tan()) as f64),
        (((x).exp()) as f64),
        (((x).ln()) as f64),
    );
    libc::printf(
        c"%g %g %g %g %g %g\n".as_ptr() as *const libc::c_char,
        ((libcc2rs::math::asinhf((x))) as f64),
        ((libcc2rs::math::acoshf((x))) as f64),
        ((libcc2rs::math::atanhf((y))) as f64),
        ((libcc2rs::math::erff((x))) as f64),
        ((libcc2rs::math::tgammaf((x))) as f64),
        ((libcc2rs::math::lgammaf((x))) as f64),
    );
    libc::printf(
        c"%g %g %g %g %g\n".as_ptr() as *const libc::c_char,
        (((x).powf((y))) as f64),
        (((x) % (y)) as f64),
        ((libcc2rs::math::remainderf((x), (y))) as f64),
        (((x).hypot((y))) as f64),
        (((x).mul_add((y), (x))) as f64),
    );
    libc::printf(
        c"%g %d ".as_ptr() as *const libc::c_char,
        (({
            let (__result, __out) = libcc2rs::math::frexpf((x));
            *(&mut e as *mut i32) = __out;
            __result
        }) as f64),
        (e),
    );
    libc::printf(
        c"%g %g ".as_ptr() as *const libc::c_char,
        (({
            let __x = (x);
            let __out = __x.trunc();
            *(&mut ip as *mut f32) = __out;
            if __x.is_infinite() {
                0.0_f32.copysign(__x)
            } else {
                (__x - __out).copysign(__x)
            }
        }) as f64),
        (ip as f64),
    );
    libc::printf(
        c"%g %d\n".as_ptr() as *const libc::c_char,
        (({
            let (__result, __out) = libcc2rs::math::remquof((x), (y));
            *(&mut q as *mut i32) = __out;
            __result
        }) as f64),
        ((q) & (7)),
    );
    libc::printf(
        c"%g %g %g %d %g\n".as_ptr() as *const libc::c_char,
        ((libcc2rs::math::scalbnf((x), (3))) as f64),
        ((libcc2rs::math::scalbnf((x), (-1_i32))) as f64),
        ((libcc2rs::math::logbf((x))) as f64),
        (libcc2rs::math::ilogbf((x))),
        ((libcc2rs::math::nextafterf((x), (y))) as f64),
    );
    libc::printf(
        c"%ld %lld %ld %g %g %g\n".as_ptr() as *const libc::c_char,
        ((x).round() as i64),
        ((y).round() as i64),
        ((x).round_ties_even() as i64),
        (((x).round_ties_even()) as f64),
        (((y).round_ties_even()) as f64),
        ((libcc2rs::math::fdimf((x), (y))) as f64),
    );
    libc::printf(
        c"%d %d %d %d %d %d\n".as_ptr() as *const libc::c_char,
        (((x).is_nan()) as i32),
        (((x).is_infinite()) as i32),
        (((x).is_normal()) as i32),
        (((y).is_sign_negative()) as i32),
        (((libcc2rs::math::fpclassify((x).classify())) == (4)) as i32),
        (((x) > (y)) as i32),
    );
}
pub unsafe fn all_2(mut x: f64, mut y: f64) {
    let mut e: i32 = 0_i32;
    let mut ip: f64 = 0_f64;
    let mut q: i32 = 0_i32;
    libc::printf(
        c"%g %g %g %g %g %g\n".as_ptr() as *const libc::c_char,
        ((x).sqrt()),
        ((x).sin()),
        ((x).cos()),
        ((x).tan()),
        ((x).exp()),
        ((x).ln()),
    );
    libc::printf(
        c"%g %g %g %g %g %g\n".as_ptr() as *const libc::c_char,
        (libcc2rs::math::asinh((x))),
        (libcc2rs::math::acosh((x))),
        (libcc2rs::math::atanh((y))),
        (libcc2rs::math::erf((x))),
        (libcc2rs::math::tgamma((x))),
        (libcc2rs::math::lgamma((x))),
    );
    libc::printf(
        c"%g %g %g %g %g\n".as_ptr() as *const libc::c_char,
        ((x).powf((y))),
        ((x) % (y)),
        (libcc2rs::math::remainder((x), (y))),
        ((x).hypot((y))),
        ((x).mul_add((y), (x))),
    );
    libc::printf(
        c"%g %d ".as_ptr() as *const libc::c_char,
        ({
            let (__result, __out) = libcc2rs::math::frexp((x));
            *(&mut e as *mut i32) = __out;
            __result
        }),
        (e),
    );
    libc::printf(
        c"%g %g ".as_ptr() as *const libc::c_char,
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
        c"%g %d\n".as_ptr() as *const libc::c_char,
        ({
            let (__result, __out) = libcc2rs::math::remquo((x), (y));
            *(&mut q as *mut i32) = __out;
            __result
        }),
        ((q) & (7)),
    );
    libc::printf(
        c"%g %g %g %d %g\n".as_ptr() as *const libc::c_char,
        (libcc2rs::math::scalbn((x), (3))),
        (libcc2rs::math::scalbn((x), (-1_i32))),
        (libcc2rs::math::logb((x))),
        (libcc2rs::math::ilogb((x))),
        (libcc2rs::math::nextafter((x), (y))),
    );
    libc::printf(
        c"%ld %lld %ld %g %g %g\n".as_ptr() as *const libc::c_char,
        ((x).round() as i64),
        ((y).round() as i64),
        ((x).round_ties_even() as i64),
        ((x).round_ties_even()),
        ((y).round_ties_even()),
        (libcc2rs::math::fdim((x), (y))),
    );
    libc::printf(
        c"%d %d %d %d %d %d\n".as_ptr() as *const libc::c_char,
        (((x).is_nan()) as i32),
        (((x).is_infinite()) as i32),
        (((x).is_normal()) as i32),
        (((y).is_sign_negative()) as i32),
        (((libcc2rs::math::fpclassify((x).classify())) == (4)) as i32),
        (((x) > (y)) as i32),
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    all_0(2.5_f64, 0.75_f64);
    all_1(2.5_f32, 0.75_f32);
    all_2(2.5_f64, 0.75_f64);
    all_0(1000_f64, -3.5_f64);
    let mut i: i32 = 4;
    libc::printf(
        c"%g %g %g %g %g\n".as_ptr() as *const libc::c_char,
        (((i) as f64).sqrt()),
        (sin_3(i)),
        (floor_4(i)),
        (exp_5(i)),
        (pow_6(i, 2)),
    );
    libc::printf(
        c"%d %g %g\n".as_ptr() as *const libc::c_char,
        (((f32::NAN).is_nan()) as i32),
        ((9_f64).sqrt()),
        ((-2.5_f64).abs()),
    );
    let mut d: f64 = 0_f64;
    libc::printf(
        c"%g %g\n".as_ptr() as *const libc::c_char,
        ({
            let __x = (-3.25_f64);
            let __out = __x.trunc();
            *(&mut d as *mut f64) = __out;
            if __x.is_infinite() {
                0.0_f64.copysign(__x)
            } else {
                (__x - __out).copysign(__x)
            }
        }),
        (d),
    );
    0
}
pub unsafe fn pow_6(mut x: i32, mut y: i32) -> f64 {
    return (x as f64).powf((y as f64));
}
pub unsafe fn sin_3(mut x: i32) -> f64 {
    return (x as f64).sin();
}
pub unsafe fn exp_5(mut x: i32) -> f64 {
    return (x as f64).exp();
}
pub unsafe fn floor_4(mut x: i32) -> f64 {
    return (x as f64).floor();
}
pub unsafe fn __cpp2rust_init_globals() {}
