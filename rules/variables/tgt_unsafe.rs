// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

fn f1() -> *const ::libc::in6_addr {
    libcc2rs::in6addr_any_unsafe()
}

fn f2() -> *const ::libc::in6_addr {
    libcc2rs::in6addr_loopback_unsafe()
}

fn f3() -> *mut i32 {
    libcc2rs::daylight_unsafe()
}

fn f4() -> *mut i64 {
    libcc2rs::timezone_unsafe()
}

fn f5() -> *mut [*mut libc::c_char; 2] {
    libcc2rs::tzname_unsafe()
}

fn f6() -> *mut i32 {
    libcc2rs::signgam_unsafe()
}

#[cfg(target_os = "linux")]
fn f7() -> *mut *mut libc::c_char {
    libcc2rs::program_name_unsafe()
}

#[cfg(target_os = "linux")]
fn f8() -> *mut *mut libc::c_char {
    libcc2rs::program_short_name_unsafe()
}

#[cfg(target_os = "linux")]
fn f9() -> *mut libc::c_char {
    libcc2rs::single_threaded_unsafe()
}
