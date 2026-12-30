// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

//! The functions of the C library that the crate `libc` does not declare.

use libc::{FILE, c_char, c_int, c_long, c_uint, clock_t, size_t, ssize_t, time_t, tm, wchar_t};

unsafe extern "C" {
    pub fn asctime(time: *const tm) -> *mut c_char;
    pub safe fn clock() -> clock_t;
    pub fn ctime(time: *const time_t) -> *mut c_char;
    pub fn dprintf(fd: c_int, format: *const c_char, ...) -> c_int;
    pub fn getdelim(
        line: *mut *mut c_char,
        capacity: *mut size_t,
        delimiter: c_int,
        stream: *mut FILE,
    ) -> ssize_t;
    pub fn rand_r(seed: *mut c_uint) -> c_int;
    pub safe fn random() -> c_long;
    pub safe fn srandom(seed: c_uint);
    pub fn strsep(string: *mut *mut c_char, delimiters: *const c_char) -> *mut c_char;
    pub fn stpncpy(to: *mut c_char, from: *const c_char, size: size_t) -> *mut c_char;

    pub fn wcscat(to: *mut wchar_t, from: *const wchar_t) -> *mut wchar_t;
    pub fn wcschr(string: *const wchar_t, c: wchar_t) -> *mut wchar_t;
    pub fn wcscmp(a: *const wchar_t, b: *const wchar_t) -> c_int;
    pub fn wcscpy(to: *mut wchar_t, from: *const wchar_t) -> *mut wchar_t;
    pub fn wcsncmp(a: *const wchar_t, b: *const wchar_t, size: size_t) -> c_int;
    pub fn wcsncpy(to: *mut wchar_t, from: *const wchar_t, size: size_t) -> *mut wchar_t;
    pub fn wcsrchr(string: *const wchar_t, c: wchar_t) -> *mut wchar_t;
    pub fn wcsstr(string: *const wchar_t, part: *const wchar_t) -> *mut wchar_t;
    pub fn wcstod(string: *const wchar_t, end: *mut *mut wchar_t) -> f64;
    pub fn wcstol(string: *const wchar_t, end: *mut *mut wchar_t, base: c_int) -> c_long;
    pub fn wmemcmp(a: *const wchar_t, b: *const wchar_t, size: size_t) -> c_int;
}
