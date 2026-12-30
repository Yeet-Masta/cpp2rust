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
    let mut r: i32 = 0_i32;
    let mut u: u32 = 0_u32;
    let mut l: i64 = 0_i64;
    let mut ul: u64 = 0_u64;
    let mut c: u8 = 0_u8;
    let mut s: i16 = 0_i16;
    let mut ll: i64 = 0_i64;
    libc::printf(
        (c"%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (::libcc2rs::add_overflow_unsafe(2147483647, 1, (&mut r as *mut i32)) as i32),
    );
    libc::printf(
        (c"%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (r),
    );
    libc::printf(
        (c"%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (::libcc2rs::sub_overflow_unsafe(1_u32, 2_u32, (&mut u as *mut u32)) as i32),
    );
    libc::printf(
        (c"%u ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (u),
    );
    libc::printf(
        (c"%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (::libcc2rs::sub_overflow_unsafe(1_u32, 2_u32, (&mut r as *mut i32)) as i32),
    );
    libc::printf(
        (c"%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (r),
    );
    r = 5;
    if !(::libcc2rs::mul_overflow_unsafe(r, r, (&mut r as *mut i32))) {
        libc::printf(
            (c"%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (r),
        );
    }
    let mut p: *mut i32 = (&mut r as *mut i32);
    if ::libcc2rs::mul_overflow_unsafe((*p), 2147483647, p) {
        libc::printf(
            (c"[%d] ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (*p),
        );
    }
    let mut n: usize = ((18446744073709551615_u64) as usize);
    let mut z: usize = 0_usize;
    libc::printf(
        (c"%d %zu ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (::libcc2rs::add_overflow_unsafe(n, 1, (&mut z as *mut usize)) as i32),
        (z),
    );
    libc::printf(
        (c"%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (::libcc2rs::add_overflow_unsafe(200, 55, (&mut c as *mut u8)) as i32),
    );
    libc::printf(
        (c"%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (c as i32),
    );
    libc::printf(
        (c"%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (::libcc2rs::add_overflow_unsafe(((-2147483647_i32) - (1)), -1_i32, (&mut r as *mut i32))
            as i32),
    );
    libc::printf(
        (c"%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (r),
    );
    libc::printf(
        (c"%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (::libcc2rs::mul_overflow_unsafe(
            (((9223372036854775807_u64).wrapping_mul((2_u64 as u64)) as u64)
                .wrapping_add((1_u64 as u64))),
            2_u64,
            (&mut ul as *mut u64),
        ) as i32),
    );
    libc::printf(
        (c"%lu ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (ul),
    );
    libc::printf(
        (c"%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (::libcc2rs::sub_overflow_unsafe(
            ((-9223372036854775807_i64) - (1_i64)),
            1_i64,
            (&mut ll as *mut i64),
        ) as i32),
    );
    libc::printf(
        (c"%lld ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (ll),
    );
    let mut a: i64 = (-3_i32 as i64);
    let mut b: u8 = 7_u8;
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (::libcc2rs::mul_overflow_unsafe(a, b, (&mut s as *mut i16)) as i32),
        (s as i32),
    );
    let mut arr: [i32; 2] = [1, 2];
    ::libcc2rs::add_overflow_unsafe(
        arr[(0) as usize],
        arr[(1) as usize],
        (&mut arr[(0) as usize] as *mut i32),
    );
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (arr[(0) as usize]),
        (if ((::libcc2rs::mul_overflow_unsafe(4_i64, 5_i64, (&mut l as *mut i64)) as i32) != 0) {
            -1_i32
        } else {
            (l as i32)
        }),
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
