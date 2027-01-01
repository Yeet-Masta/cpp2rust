#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn fun_0(mut t: Option<unsafe fn(i32)>) {
    (t).unwrap()(60);
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    fun_0(Some(|mut p: i32| {
        libc::printf(c"%d\n".as_ptr() as *const libc::c_char, p);
    }));
    fun_0(Some(|mut p: i32| {
        libc::printf(c"%d\n".as_ptr() as *const libc::c_char, p);
    }));
    let mut l: FnPtr<Generic> = lambda!(
        Generic,
        {},
        |mut a: i32, mut b: i32| -> i32 {
            return (a) + (b);
        },
        |mut a: f64, mut b: f64| -> f64 {
            return (a) + (b);
        }
    );
    let mut fp: Option<unsafe fn(i32, i32) -> i32> = Some(|mut a: i32, mut b: i32| -> i32 {
        return (a) + (b);
    });
    let mut fd: Option<unsafe fn(f64, f64) -> f64> = Some(|mut a: f64, mut b: f64| -> f64 {
        return (a) + (b);
    });
    libc::printf(
        c"%d %f %d\n".as_ptr() as *const libc::c_char,
        (fp).unwrap()(1, 2),
        (fd).unwrap()(1.5_f64, 2_f64),
        l.spec::<fn(i32, i32) -> i32>(0).call(3, 4),
    );
    let mut g: Option<unsafe fn(i32) -> i32> = Some(|mut x: i32| -> i32 {
        unsafe {
            return (x) * (2);
        }
    });
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, (g).unwrap()(4));
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
