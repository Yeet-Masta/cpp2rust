// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

unsafe fn f1(a0: *const libc::c_char, va: Box<[VaArg]>) {
    libcc2rs::unsafe_err::warn(a0, va.iter())
}

unsafe fn f2(a0: *const libc::c_char, va: Box<[VaArg]>) {
    libcc2rs::unsafe_err::warnx(a0, va.iter())
}

unsafe fn f3(a0: i32, a1: *const libc::c_char, va: Box<[VaArg]>) {
    libcc2rs::unsafe_err::warn(a1, va.iter());
    libcc2rs::cpp2rust_exit(a0);
}

unsafe fn f4(a0: i32, a1: *const libc::c_char, va: Box<[VaArg]>) {
    libcc2rs::unsafe_err::warnx(a1, va.iter());
    libcc2rs::cpp2rust_exit(a0);
}

unsafe fn f5(a0: *const libc::c_char, a1: *const VaArg) {
    libcc2rs::unsafe_err::warn(a0, a1)
}

unsafe fn f6(a0: *const libc::c_char, a1: *const VaArg) {
    libcc2rs::unsafe_err::warnx(a0, a1)
}

unsafe fn f7(a0: i32, a1: *const libc::c_char, a2: *const VaArg) {
    libcc2rs::unsafe_err::warn(a1, a2);
    libcc2rs::cpp2rust_exit(a0);
}

unsafe fn f8(a0: i32, a1: *const libc::c_char, a2: *const VaArg) {
    libcc2rs::unsafe_err::warnx(a1, a2);
    libcc2rs::cpp2rust_exit(a0);
}
