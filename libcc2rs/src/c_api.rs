// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

//! The functions of the C library that the crate `libc` does not declare.

use libc::{
    FILE, c_char, c_int, c_long, c_uint, c_ulong, clock_t, size_t, ssize_t, time_t, tm, wchar_t,
};

#[allow(non_camel_case_types)]
type wint_t = c_uint;

unsafe extern "C" {
    pub fn asprintf(to: *mut *mut c_char, format: *const c_char, ...) -> c_int;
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

    pub safe fn btowc(c: c_int) -> wint_t;
    pub fn mblen(string: *const c_char, size: size_t) -> c_int;
    pub fn mbstowcs(to: *mut wchar_t, from: *const c_char, size: size_t) -> size_t;
    pub fn mbrtowc(
        to: *mut wchar_t,
        from: *const c_char,
        size: size_t,
        state: *mut [u32; 2],
    ) -> size_t;
    pub fn mbtowc(to: *mut wchar_t, from: *const c_char, size: size_t) -> c_int;
    pub fn wcrtomb(to: *mut c_char, c: wchar_t, state: *mut [u32; 2]) -> size_t;
    pub fn wcstombs(to: *mut c_char, from: *const wchar_t, size: size_t) -> size_t;
    pub safe fn wctob(c: wint_t) -> c_int;
    pub safe fn wcwidth(c: wchar_t) -> c_int;
    pub fn wctomb(to: *mut c_char, c: wchar_t) -> c_int;

    pub fn fgetwc(stream: *mut FILE) -> wint_t;
    pub fn fputwc(c: wchar_t, stream: *mut FILE) -> wint_t;
    pub fn putwc(c: wchar_t, stream: *mut FILE) -> wint_t;
    pub fn fputws(string: *const wchar_t, stream: *mut FILE) -> c_int;
    pub fn fwide(stream: *mut FILE, mode: c_int) -> c_int;
    pub fn fwprintf(stream: *mut FILE, format: *const wchar_t, ...) -> c_int;
    pub fn swprintf(to: *mut wchar_t, size: size_t, format: *const wchar_t, ...) -> c_int;
    pub fn open_wmemstream(buffer: *mut *mut wchar_t, size: *mut size_t) -> *mut FILE;
    pub fn ungetwc(c: wint_t, stream: *mut FILE) -> wint_t;
    pub fn wprintf(format: *const wchar_t, ...) -> c_int;

    pub fn seed48(seed: *mut u16) -> *mut u16;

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
    pub fn wcscspn(string: *const wchar_t, set: *const wchar_t) -> size_t;
    pub fn wcsdup(string: *const wchar_t) -> *mut wchar_t;
    pub fn wcspbrk(string: *const wchar_t, set: *const wchar_t) -> *mut wchar_t;
    pub fn wcsspn(string: *const wchar_t, set: *const wchar_t) -> size_t;
    pub fn wcstof(string: *const wchar_t, end: *mut *mut wchar_t) -> f32;
    pub fn wcstoul(string: *const wchar_t, end: *mut *mut wchar_t, base: c_int) -> c_ulong;
    pub fn wmemcmp(a: *const wchar_t, b: *const wchar_t, size: size_t) -> c_int;
}

#[cfg(target_os = "linux")]
unsafe extern "C" {
    pub fn pthread_attr_getschedparam(
        attr: *const libc::pthread_attr_t,
        param: *mut libc::sched_param,
    ) -> c_int;
    pub fn pthread_attr_setschedparam(
        attr: *mut libc::pthread_attr_t,
        param: *const libc::sched_param,
    ) -> c_int;
    pub fn pthread_setschedprio(thread: libc::pthread_t, priority: c_int) -> c_int;

    pub fn sem_clockwait(
        semaphore: *mut libc::sem_t,
        clock: libc::clockid_t,
        time: *const libc::timespec,
    ) -> c_int;

    pub fn getdate_r(string: *const c_char, time: *mut libc::tm) -> c_int;
    pub fn strverscmp(a: *const c_char, b: *const c_char) -> c_int;
}
