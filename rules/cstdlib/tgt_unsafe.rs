// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::unsafe_model::*;

fn f1() {
    std::process::abort();
}

unsafe fn f2(a0: *mut ::libc::c_void) {
    c_free(a0)
}

unsafe fn f3(a0: usize) -> *mut ::libc::c_void {
    c_malloc(a0)
}

unsafe fn f4(a0: *mut ::libc::c_void, a1: usize) -> *mut ::libc::c_void {
    c_realloc(a0, a1)
}

unsafe fn f5(a0: usize, a1: usize) -> *mut ::libc::c_void {
    c_calloc(a0, a1)
}

unsafe fn f6(a0: *const libc::c_char) -> *mut libc::c_char {
    libc::getenv(a0)
}

unsafe fn f7(
    a0: *const ::libc::c_void,
    a1: *const ::libc::c_void,
    a2: usize,
    a3: usize,
    a4: Option<unsafe fn(*const ::libc::c_void, *const ::libc::c_void) -> i32>,
) -> *mut ::libc::c_void {
    libc::bsearch(
        a0,
        a1,
        a2,
        a3,
        Some(std::mem::transmute::<
            *const (),
            unsafe extern "C" fn(*const ::libc::c_void, *const ::libc::c_void) -> i32,
        >(a4.expect("ub: null fn pointer call") as *const ())),
    )
}

unsafe fn f8(
    a0: *mut ::libc::c_void,
    a1: usize,
    a2: usize,
    a3: Option<unsafe fn(*const ::libc::c_void, *const ::libc::c_void) -> i32>,
) {
    libc::qsort(
        a0,
        a1,
        a2,
        Some(std::mem::transmute::<
            *const (),
            unsafe extern "C" fn(*const ::libc::c_void, *const ::libc::c_void) -> i32,
        >(a3.expect("ub: null fn pointer call") as *const ())),
    )
}

unsafe fn f9(a0: *const libc::c_char, a1: *mut libc::c_char) -> *mut libc::c_char {
    libc::realpath(a0, a1)
}

fn f10(a0: i32) {
    libcc2rs::cpp2rust_exit(a0);
}

unsafe fn f11(a0: *const libc::c_char) -> i32 {
    libc::atoi(a0)
}

unsafe fn f12(a0: *const libc::c_char) -> i64 {
    libc::atol(a0)
}

unsafe fn f13(a0: *const libc::c_char) -> i64 {
    libc::atoll(a0)
}

unsafe fn f14(a0: *const libc::c_char, a1: *mut *mut libc::c_char, a2: i32) -> i64 {
    libc::strtol(a0, a1, a2)
}

unsafe fn f15(a0: *const libc::c_char, a1: *mut *mut libc::c_char, a2: i32) -> u64 {
    libc::strtoul(a0, a1, a2)
}

unsafe fn f16(a0: *const libc::c_char, a1: *mut *mut libc::c_char, a2: i32) -> i64 {
    libc::strtoll(a0, a1, a2)
}

unsafe fn f17(a0: *const libc::c_char, a1: *mut *mut libc::c_char, a2: i32) -> u64 {
    libc::strtoull(a0, a1, a2)
}

unsafe fn f18(a0: *const libc::c_char, a1: *mut *mut libc::c_char) -> f64 {
    libc::strtod(a0, a1)
}

unsafe fn f19(a0: *const libc::c_char, a1: *mut *mut libc::c_char) -> f32 {
    libc::strtof(a0, a1)
}

fn f20(a0: i32) {
    libcc2rs::cpp2rust_quick_exit(a0);
}
