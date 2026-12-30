#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn show_0() {
    libc::printf(
        c"%.17g %.17g %.17g %.17g %.17g %.17g\n".as_ptr() as *const libc::c_char,
        (f64::MIN_POSITIVE),
        (<f64>::MAX),
        (-1.7976931348623157e+308_f64 as f64),
        (2.220446049250313e-16_f64 as f64),
        (f64::INFINITY),
        (5e-324_f64 as f64),
    );
    libc::printf(
        c"%d %d %d %d %d %d %d\n".as_ptr() as *const libc::c_char,
        (53 as i32),
        (15 as i32),
        (17 as i32),
        (true as i32),
        (false as i32),
        (true as i32),
        (1024 as i32),
    );
}
pub unsafe fn show_1() {
    libc::printf(
        c"%.17g %.17g %.17g %.17g %.17g %.17g\n".as_ptr() as *const libc::c_char,
        ((f32::MIN_POSITIVE) as f64),
        ((<f32>::MAX) as f64),
        ((-3.4028235e+38_f32 as f32) as f64),
        ((1.1920929e-07_f32 as f32) as f64),
        ((f32::INFINITY) as f64),
        ((1e-45_f32 as f32) as f64),
    );
    libc::printf(
        c"%d %d %d %d %d %d %d\n".as_ptr() as *const libc::c_char,
        (24 as i32),
        (6 as i32),
        (9 as i32),
        (true as i32),
        (false as i32),
        (true as i32),
        (128 as i32),
    );
}
pub unsafe fn show_2() {
    libc::printf(
        c"%.17g %.17g %.17g %.17g %.17g %.17g\n".as_ptr() as *const libc::c_char,
        ((<i32>::MIN) as f64),
        ((<i32>::MAX) as f64),
        ((-2147483648 as i32) as f64),
        ((0 as i32) as f64),
        ((0 as i32) as f64),
        ((0 as i32) as f64),
    );
    libc::printf(
        c"%d %d %d %d %d %d %d\n".as_ptr() as *const libc::c_char,
        (31 as i32),
        (9 as i32),
        (0 as i32),
        (true as i32),
        (true as i32),
        (false as i32),
        (0 as i32),
    );
}
pub unsafe fn show_3() {
    libc::printf(
        c"%.17g %.17g %.17g %.17g %.17g %.17g\n".as_ptr() as *const libc::c_char,
        ((<u8>::MIN) as f64),
        ((<u8>::MAX) as f64),
        ((0 as u8) as f64),
        ((0 as u8) as f64),
        ((0 as u8) as f64),
        ((0 as u8) as f64),
    );
    libc::printf(
        c"%d %d %d %d %d %d %d\n".as_ptr() as *const libc::c_char,
        (8 as i32),
        (2 as i32),
        (0 as i32),
        (false as i32),
        (true as i32),
        (false as i32),
        (0 as i32),
    );
}
pub unsafe fn show_4() {
    libc::printf(
        c"%.17g %.17g %.17g %.17g %.17g %.17g\n".as_ptr() as *const libc::c_char,
        ((<i64>::MIN) as f64),
        ((<i64>::MAX) as f64),
        ((-9223372036854775808 as i64) as f64),
        ((0 as i64) as f64),
        ((0 as i64) as f64),
        ((0 as i64) as f64),
    );
    libc::printf(
        c"%d %d %d %d %d %d %d\n".as_ptr() as *const libc::c_char,
        (63 as i32),
        (18 as i32),
        (0 as i32),
        (true as i32),
        (true as i32),
        (false as i32),
        (0 as i32),
    );
}
pub unsafe fn show_5() {
    libc::printf(
        c"%.17g %.17g %.17g %.17g %.17g %.17g\n".as_ptr() as *const libc::c_char,
        ((<libc::c_char>::MIN) as f64),
        ((<libc::c_char>::MAX) as f64),
        ((-128 as libc::c_char) as f64),
        ((0 as libc::c_char) as f64),
        ((0 as libc::c_char) as f64),
        ((0 as libc::c_char) as f64),
    );
    libc::printf(
        c"%d %d %d %d %d %d %d\n".as_ptr() as *const libc::c_char,
        (7 as i32),
        (2 as i32),
        (0 as i32),
        (true as i32),
        (true as i32),
        (false as i32),
        (0 as i32),
    );
}
pub unsafe fn show_6() {
    libc::printf(
        c"%.17g %.17g %.17g %.17g %.17g %.17g\n".as_ptr() as *const libc::c_char,
        ((false) as u8 as f64),
        ((true) as u8 as f64),
        (false as u8 as f64),
        (false as u8 as f64),
        (false as u8 as f64),
        (false as u8 as f64),
    );
    libc::printf(
        c"%d %d %d %d %d %d %d\n".as_ptr() as *const libc::c_char,
        (1 as i32),
        (0 as i32),
        (0 as i32),
        (false as i32),
        (true as i32),
        (false as i32),
        (0 as i32),
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    show_0();
    show_1();
    show_2();
    show_3();
    show_4();
    show_5();
    show_6();
    let mut q: f64 = (f64::NAN);
    libc::printf(
        c"%d %g %g %d\n".as_ptr() as *const libc::c_char,
        (((q) != (q)) as i32),
        (2.220446049250313e-16_f64),
        (3.4028235e+38_f32 as f64),
        ((-2147483647_i32) - (1)),
    );
    let b: bool = true;
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, (b as i32));
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
