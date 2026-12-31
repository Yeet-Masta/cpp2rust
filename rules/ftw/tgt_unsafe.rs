// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

unsafe fn t1() -> libcc2rs::Ftw {
    std::mem::zeroed()
}

unsafe fn f1(
    a0: *const libc::c_char,
    a1: Option<unsafe fn(*const libc::c_char, *const ::libc::stat, i32) -> i32>,
    a2: i32,
) -> i32 {
    libcc2rs::unsafe_ftw::ftw(a0, a1, a2)
}

unsafe fn f2(
    a0: *const libc::c_char,
    a1: Option<unsafe fn(*const libc::c_char, *const ::libc::stat, i32, *mut libcc2rs::Ftw) -> i32>,
    a2: i32,
    a3: i32,
) -> i32 {
    libcc2rs::unsafe_ftw::nftw(a0, a1, a2, a3)
}
