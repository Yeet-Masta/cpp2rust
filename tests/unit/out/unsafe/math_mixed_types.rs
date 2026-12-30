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
    assert!((((fmod_0(7, 4_f64,)) == (3_f64)) && ((fmod_1(7, 4,)) == (3_f64))));
    assert!((((hypot_2(3, 4,)) == (5_f64)) && ((pow_3(2, 3_f64,)) == (8_f64))));
    assert!((((pow_4(2_f32, 2,)) == (4_f64)) && ((atan2_5(0, 1_f64,)) == (0_f64))));
    assert!((((fmax_6(1, 2.5_f64,)) == (2.5_f64)) && ((fmin_7(1_f32, 2_f64,)) == (1_f64))));
    return 0;
}
pub unsafe fn fmod_0(mut x: i32, mut y: f64) -> f64 {
    return (x as f64) % (y as f64);
}
pub unsafe fn fmod_1(mut x: i32, mut y: i32) -> f64 {
    return (x as f64) % (y as f64);
}
pub unsafe fn atan2_5(mut x: i32, mut y: f64) -> f64 {
    return (x as f64).atan2((y as f64));
}
pub unsafe fn hypot_2(mut x: i32, mut y: i32) -> f64 {
    return (x as f64).hypot((y as f64));
}
pub unsafe fn pow_3(mut x: i32, mut y: f64) -> f64 {
    return (x as f64).powf((y as f64));
}
pub unsafe fn pow_4(mut x: f32, mut y: i32) -> f64 {
    return (x as f64).powf((y as f64));
}
pub unsafe fn fmax_6(mut x: i32, mut y: f64) -> f64 {
    return (x as f64).max((y as f64));
}
pub unsafe fn fmin_7(mut x: f32, mut y: f64) -> f64 {
    return (x as f64).min((y as f64));
}
pub unsafe fn __cpp2rust_init_globals() {}
