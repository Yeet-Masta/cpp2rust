// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

unsafe fn t1() -> ::libc::option {
    std::mem::zeroed()
}

unsafe fn f1(a0: i32, a1: *const *mut libc::c_char, a2: *const libc::c_char) -> i32 {
    libc::getopt(a0, a1, a2)
}

unsafe fn f2(
    a0: i32,
    a1: *const *mut libc::c_char,
    a2: *const libc::c_char,
    a3: *const ::libc::option,
    a4: *mut i32,
) -> i32 {
    libc::getopt_long(a0, a1, a2, a3, a4)
}

unsafe fn f3(
    a0: i32,
    a1: *const *mut libc::c_char,
    a2: *const libc::c_char,
    a3: *const ::libc::option,
    a4: *mut i32,
) -> i32 {
    libcc2rs::getopt_long_only(a0, a1, a2, a3, a4)
}

fn f4() -> *mut *mut libc::c_char {
    libcc2rs::optarg_unsafe()
}

fn f5() -> *mut i32 {
    libcc2rs::optind_unsafe()
}

fn f6() -> *mut i32 {
    libcc2rs::opterr_unsafe()
}

fn f7() -> *mut i32 {
    libcc2rs::optopt_unsafe()
}
