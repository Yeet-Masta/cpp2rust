// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

unsafe fn f1(a0: i32, a1: *const libc::c_char) -> *mut libc::c_char {
    libc::setlocale(a0, a1)
}

unsafe fn f2(a0: i32) -> *mut libc::c_char {
    libc::nl_langinfo(a0)
}

fn f3(a0: i32) -> *mut libc::c_char {
    libcc2rs::c_locale_string_unsafe(a0)
}

fn f4(a0: i32) -> i8 {
    libcc2rs::c_locale_number(a0)
}

unsafe fn f17(
    a0: *mut libc::c_char,
    a1: usize,
    a2: *const libc::c_char,
    va: Box<[VaArg]>,
) -> isize {
    libcc2rs::c_strfmon_unsafe(a0, a1, None, a2, &va)
}

unsafe fn f18(
    a0: *mut libc::c_char,
    a1: usize,
    a2: libc::locale_t,
    a3: *const libc::c_char,
    va: Box<[VaArg]>,
) -> isize {
    libcc2rs::c_strfmon_unsafe(a0, a1, Some(a2.cast()), a3, &va)
}
