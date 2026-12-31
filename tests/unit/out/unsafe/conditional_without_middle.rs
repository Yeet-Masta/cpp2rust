#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut calls_0: libcc2rs::LazyStatic<i32> = libcc2rs::LazyStatic::new(|| unsafe { 0_i32 });
pub unsafe fn next_1(mut n: i32) -> i32 {
    (*libcc2rs::LazyStatic::get(&raw mut calls_0)).prefix_inc();
    return n;
}
pub unsafe fn name_2(mut known: bool) -> *const libc::c_char {
    (*libcc2rs::LazyStatic::get(&raw mut calls_0)).prefix_inc();
    return if known {
        c"name".as_ptr()
    } else {
        std::ptr::null()
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: i32 = 0;
    let mut b: i32 = 3;
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (if (a != 0) { a } else { b }),
        (if (b != 0) { b } else { a }),
    );
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        ({
            let __tmp_0 = next_1(4);
            if (__tmp_0 != 0) { __tmp_0 } else { 9 }
        }),
        ({
            let __tmp_1 = next_1(0);
            if (__tmp_1 != 0) { __tmp_1 } else { 9 }
        }),
        (*libcc2rs::LazyStatic::get(&raw mut calls_0)),
    );
    libc::printf(
        c"%s %s %d\n".as_ptr() as *const libc::c_char,
        ({
            let __tmp_2 = name_2(true);
            if !(__tmp_2.clone()).is_null() {
                __tmp_2.clone()
            } else {
                c"none".as_ptr()
            }
        }),
        ({
            let __tmp_3 = name_2(false);
            if !(__tmp_3.clone()).is_null() {
                __tmp_3.clone()
            } else {
                c"none".as_ptr()
            }
        }),
        (*libcc2rs::LazyStatic::get(&raw mut calls_0)),
    );
    (*if (a != 0) {
        (&mut a as *mut i32)
    } else {
        (&mut b as *mut i32)
    }) = 7;
    libc::printf(c"%d %d\n".as_ptr() as *const libc::c_char, (a), (b));
    let mut d: f64 = {
        let __tmp_4 = a.postfix_inc();
        if (__tmp_4 != 0) {
            (__tmp_4 as f64)
        } else {
            2.5_f64
        }
    };
    libc::printf(
        c"%g %d %g\n".as_ptr() as *const libc::c_char,
        (d),
        (a),
        ({
            let __tmp_5 = next_1(2);
            if (__tmp_5 != 0) {
                (__tmp_5 as f64)
            } else {
                0.5_f64
            }
        }),
    );
    let mut nested: i32 = {
        let __tmp_6 = next_1(0);
        if (__tmp_6 != 0) {
            __tmp_6
        } else {
            {
                let __tmp_7 = next_1(0);
                if (__tmp_7 != 0) { __tmp_7 } else { next_1(6) }
            }
        }
    };
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (nested),
        (*libcc2rs::LazyStatic::get(&raw mut calls_0)),
    );
    let mut p: *mut i32 = std::ptr::null_mut();
    let mut q: *mut i32 = if !(p).is_null() {
        p
    } else {
        (&mut b as *mut i32)
    };
    (*q) = 8;
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, (b));
    0
}
pub unsafe fn __cpp2rust_init_globals() {
    libcc2rs::LazyStatic::get(&raw mut calls_0);
}
