#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn f_0(mut x: i32) -> i32 {
    if ((::std::arch::is_x86_feature_detected!("avx2")) as bool) {
        return f_avx2_1(x);
    }
    {
        return ((x) + (1));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn f_avx2_1(mut x: i32) -> i32 {
    return ((x) + (2));
}
pub unsafe fn g_2(mut x: i32) -> i32 {
    return ((x) * (3));
}
pub unsafe fn lab_3(mut x: i32) -> i32 {
    return ((x) - (1));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut r: i32 = f_0(1);
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        ((((r) == (2)) || ((r) == (3))) as i32),
        (g_2(2)),
        (lab_3(3)),
    );
    let mut p: Option<unsafe fn(i32) -> i32> = Some(f_0 as unsafe fn(i32) -> i32);
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        ((((p).unwrap()(1)) == (r)) as i32),
    );
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
