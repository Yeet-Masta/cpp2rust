// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

unsafe extern "C" {
    fn f1(a0: *const libc::c_char, a1: u32) -> i32;
    fn f3(a0: *mut i32, a1: i32) -> i32;
    fn f4(a0: i32, a1: i32, a2: i32) -> i32;
    fn f5(a0: i32) -> i32;
}

unsafe fn f2(a0: i32, a1: *const libc::c_char, a2: i32, va: Box<[VaArg]>) -> i32 {
    libc::openat(a0, a1, a2, va.first().map_or(0, i32::get))
}

#[cfg(target_os = "linux")]
unsafe extern "C" {
    fn f6(a0: i32) -> i32;
    fn f7(a0: i32) -> i32;
    fn f8(a0: i32, a1: i32) -> i32;
    fn f9() -> i32;
    fn f10(a0: i32) -> i32;
    fn f11(a0: *const libc::c_char, a1: u32) -> i32;
}

#[cfg(target_os = "linux")]
fn f12(a0: i32, a1: u64, a2: i32) -> i32 {
    libcc2rs::new_signalfd(a0, a1, a2)
}
