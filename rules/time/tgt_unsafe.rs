// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

unsafe fn t1() -> ::libc::tm {
    std::mem::zeroed()
}

unsafe fn t2() -> ::libc::timeval {
    std::mem::zeroed()
}

unsafe fn t3() -> ::libc::timespec {
    std::mem::zeroed()
}

fn t4() -> ::libc::time_t {
    0 as ::libc::time_t
}

fn t5() -> ::libc::time_t {
    0 as ::libc::time_t
}

unsafe fn f1(a0: *mut ::libc::time_t) -> ::libc::time_t {
    libc::time(a0)
}

unsafe fn f2(a0: ::libc::clockid_t, a1: *mut ::libc::timespec) -> i32 {
    libc::clock_gettime(a0, a1)
}

unsafe fn f4(a0: *const ::libc::time_t, a1: *mut ::libc::tm) -> *mut ::libc::tm {
    libc::gmtime_r(a0, a1)
}

unsafe fn f5(a0: *const ::libc::time_t, a1: *mut ::libc::tm) -> *mut ::libc::tm {
    libc::localtime_r(a0, a1)
}

unsafe fn f6(
    a0: *mut libc::c_char,
    a1: usize,
    a2: *const libc::c_char,
    a3: *const ::libc::tm,
) -> usize {
    libc::strftime(a0, a1, a2, a3)
}

unsafe fn f7(a0: *const libc::c_char, a1: *const ::libc::timeval) -> i32 {
    libc::utimes(a0, a1)
}

#[cfg(target_os = "linux")]
unsafe fn f8(a0: *mut libc::timeval, a1: *mut libc::timezone) -> i32 {
    libc::gettimeofday(a0, a1 as *mut libc::timezone)
}

#[cfg(target_os = "macos")]
unsafe fn f8(a0: *mut libc::timeval, a1: *mut libc::c_void) -> i32 {
    libc::gettimeofday(a0, a1)
}

fn f9() -> libc::clockid_t {
    libc::CLOCK_REALTIME
}

fn f10() -> libc::clockid_t {
    libc::CLOCK_MONOTONIC
}

#[cfg(target_os = "linux")]
fn f11() -> libc::clockid_t {
    libc::CLOCK_MONOTONIC_RAW
}

unsafe fn f20(a0: *const ::libc::timespec, a1: *mut ::libc::timespec) -> i32 {
    libc::nanosleep(a0, a1)
}

fn f21() -> i64 {
    libcc2rs::c_api::clock()
}

fn f22(a0: ::libc::time_t, a1: ::libc::time_t) -> f64 {
    a0 as f64 - a1 as f64
}

unsafe fn f23(a0: *mut ::libc::tm) -> ::libc::time_t {
    libc::mktime(a0)
}

unsafe fn f24(a0: *mut ::libc::tm) -> ::libc::time_t {
    libc::timegm(a0)
}

unsafe fn f25(a0: *const ::libc::time_t) -> *mut ::libc::tm {
    libc::gmtime(a0)
}

unsafe fn f26(a0: *const ::libc::time_t) -> *mut ::libc::tm {
    libc::localtime(a0)
}

unsafe fn f27(a0: *const ::libc::tm) -> *mut libc::c_char {
    libcc2rs::c_api::asctime(a0)
}

unsafe fn f28(a0: *const ::libc::time_t) -> *mut libc::c_char {
    libcc2rs::c_api::ctime(a0)
}

unsafe fn f29(
    a0: *const libc::c_char,
    a1: *const libc::c_char,
    a2: *mut ::libc::tm,
) -> *mut libc::c_char {
    libc::strptime(a0, a1, a2)
}

unsafe fn f30(a0: ::libc::clockid_t, a1: *mut ::libc::timespec) -> i32 {
    libc::clock_getres(a0, a1)
}
