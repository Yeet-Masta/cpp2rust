#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn apply_0(mut f: Option<unsafe fn(i32) -> i32>, mut x: i32) -> i32 {
    return (f).unwrap()(x);
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((libc::getppid()) > (1)) as i32),
    );
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (getpgid_foreign(-5_i32)),
        (((*libcc2rs::cpp2rust_errno_unsafe()) == (libc::ESRCH)) as i32),
    );
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::access(((c"/dev/null".as_ptr().cast_mut()).cast_const()), (0))),
        (libc::chdir(((c"/nonexistent".as_ptr().cast_mut()).cast_const()))),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((*libcc2rs::cpp2rust_errno_unsafe()) == (libc::ENOENT)) as i32),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((apply_0(Some(getsid_foreign as unsafe fn(i32) -> i32), 0)) > (0)) as i32),
    );
    libc::printf(
        (c"%f\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (drem_foreign(7.5_f64, 2_f64)),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((nice_foreign(0)) >= (-20_i32)) as i32),
    );
    (*libcc2rs::cpp2rust_errno_unsafe()) = 0;
    libc::printf(
        (c"%ld\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (a64l_foreign((c"abc".as_ptr().cast_mut()).cast_const())),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::rmdir(((c"/dev/null".as_ptr().cast_mut()).cast_const()))),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((*libcc2rs::cpp2rust_errno_unsafe()) == (libc::ENOTDIR)) as i32),
    );
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (ffsl_foreign(8_i64)),
        ({
            ::std::thread::sleep(::std::time::Duration::from_micros((1_u32) as u64));
            0
        }),
    );
    libc::setenv(
        ((c"X_Y".as_ptr().cast_mut()).cast_const()),
        ((c"1".as_ptr().cast_mut()).cast_const()),
        (1),
    );
    libc::printf(
        (c"%s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::getenv(((c"X_Y".as_ptr().cast_mut()).cast_const()))),
    );
    0
}
::libcc2rs::foreign_function_unsafe!(getpgid_foreign = getpgid(a0: i32 , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(getsid_foreign = getsid(a0: i32 , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(drem_foreign = drem(a0: f64 , a1: f64 , ) -> f64 );
::libcc2rs::foreign_function_unsafe!(nice_foreign = nice(a0: i32 , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(a64l_foreign = a64l(a0: *const libc::c_char , ) -> i64 );
::libcc2rs::foreign_function_unsafe!(ffsl_foreign = ffsl(a0: i64 , ) -> i32 );
pub unsafe fn __cpp2rust_init_globals() {}
