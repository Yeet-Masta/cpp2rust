// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

unsafe fn f1(a0: i32, a1: *const libc::c_char, va: Box<[VaArg]>) {
    libcc2rs::unsafe_syslog::syslog(a0, a1, va.iter())
}

unsafe fn f2(a0: i32, a1: *const libc::c_char, a2: *const VaArg) {
    libcc2rs::unsafe_syslog::syslog(a0, a1, a2)
}

unsafe fn f3(a0: *const libc::c_char, a1: i32, a2: i32) {
    libc::openlog(a0, a1, a2)
}
