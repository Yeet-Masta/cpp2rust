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

fn f21(a0: i32) -> i32 {
    a0.wrapping_abs()
}

fn f22(a0: i64) -> i64 {
    a0.wrapping_abs()
}

fn f23(a0: i64) -> i64 {
    a0.wrapping_abs()
}

unsafe fn f24(a0: *const libc::c_char) -> f64 {
    libc::atof(a0)
}

unsafe fn f25(a0: *const libc::c_char, a1: *mut *mut libc::c_char) -> f64 {
    libc::strtod(a0, a1)
}

fn f26() -> i32 {
    libcc2rs::c_rand()
}

fn f27(a0: u32) {
    libcc2rs::c_srand(a0)
}

fn f28() -> i64 {
    libcc2rs::c_api::random()
}

fn f29(a0: u32) {
    libcc2rs::c_api::srandom(a0)
}

fn f30() -> f64 {
    libcc2rs::c_drand48()
}

fn f31() -> i64 {
    libcc2rs::c_lrand48()
}

fn f32() -> i64 {
    libcc2rs::c_mrand48()
}

fn f33(a0: i64) {
    libcc2rs::c_srand48(a0)
}

unsafe fn f34(a0: *mut u32) -> i32 {
    libcc2rs::c_api::rand_r(a0)
}

unsafe fn f35(a0: usize, a1: usize) -> *mut ::libc::c_void {
    libc::aligned_alloc(a0, a1)
}

unsafe fn f36(a0: *mut *mut ::libc::c_void, a1: usize, a2: usize) -> i32 {
    libc::posix_memalign(a0, a1, a2)
}

unsafe fn f37(a0: *const libc::c_char, a1: *const libc::c_char, a2: i32) -> i32 {
    libc::setenv(a0, a1, a2)
}

unsafe fn f38(a0: *const libc::c_char) -> i32 {
    libc::unsetenv(a0)
}

unsafe fn f39(a0: *const libc::c_char) -> i32 {
    libc::system(a0)
}

unsafe fn f40(a0: *mut libc::c_char) -> i32 {
    libc::mkstemp(a0)
}

unsafe fn f41(a0: Option<unsafe fn()>) -> i32 {
    libcc2rs::c_atexit_unsafe(a0)
}

fn t1() -> libcc2rs::DivResult<i32> {
    Default::default()
}

fn t2() -> libcc2rs::DivResult<i64> {
    Default::default()
}

fn t3() -> libcc2rs::DivResult<i64> {
    Default::default()
}

fn f42(a0: i32, a1: i32) -> libcc2rs::DivResult<i32> {
    libcc2rs::DivResult {
        quot: a0 / a1,
        rem: a0 % a1,
    }
}

fn f43(a0: i64, a1: i64) -> libcc2rs::DivResult<i64> {
    libcc2rs::DivResult {
        quot: a0 / a1,
        rem: a0 % a1,
    }
}

fn f44(a0: i64, a1: i64) -> libcc2rs::DivResult<i64> {
    libcc2rs::DivResult {
        quot: a0 / a1,
        rem: a0 % a1,
    }
}

unsafe fn f45(a0: *mut ::libc::c_void, a1: usize, a2: usize) -> *mut ::libc::c_void {
    libc::reallocarray(a0, a1, a2)
}

unsafe fn f46(a0: *const libc::c_char) -> *mut libc::c_char {
    libc::getenv(a0)
}

unsafe fn f47(a0: *mut libc::c_char) -> *mut libc::c_char {
    libc::mkdtemp(a0)
}

unsafe fn f48(a0: f64, a1: i32, a2: *mut i32, a3: *mut i32) -> *mut libc::c_char {
    libcc2rs::unsafe_stdlib::ecvt(a0, a1, a2, a3)
}

unsafe fn f49(a0: f64, a1: i32, a2: *mut i32, a3: *mut i32) -> *mut libc::c_char {
    libcc2rs::unsafe_stdlib::fcvt(a0, a1, a2, a3)
}

unsafe fn f50(a0: f64, a1: i32, a2: *mut libc::c_char) -> *mut libc::c_char {
    libcc2rs::unsafe_stdlib::gcvt(a0, a1, a2)
}

unsafe fn f51(a0: *mut libc::c_char) -> i32 {
    libc::putenv(a0)
}

unsafe fn f52(
    a0: *mut *mut libc::c_char,
    a1: *const *mut libc::c_char,
    a2: *mut *mut libc::c_char,
) -> i32 {
    libcc2rs::unsafe_stdlib::getsubopt(a0, a1, a2)
}

fn f53(a0: i32) {
    libcc2rs::c_quick_exit(a0);
}

unsafe fn f54(a0: Option<unsafe fn()>) -> i32 {
    libcc2rs::c_at_quick_exit_unsafe(a0)
}

#[cfg(target_os = "linux")]
unsafe fn f57(a0: Option<unsafe fn(i32, *mut ::libc::c_void)>, a1: *mut ::libc::c_void) -> i32 {
    libcc2rs::c_on_exit_unsafe(a0, a1)
}

#[cfg(target_os = "linux")]
unsafe fn f58(a0: *const libc::c_char, a1: *mut *mut libc::c_char, a2: i32) -> i64 {
    libc::strtoll(a0, a1, a2)
}

#[cfg(target_os = "linux")]
unsafe fn f59(a0: *const libc::c_char, a1: *mut *mut libc::c_char, a2: i32) -> u64 {
    libc::strtoull(a0, a1, a2)
}

unsafe fn f60(a0: *mut u16) -> *mut u16 {
    libcc2rs::c_api::seed48(a0)
}

fn f65(a0: i64, a1: i64) -> libcc2rs::DivResult<i64> {
    libcc2rs::DivResult {
        quot: a0 / a1,
        rem: a0 % a1,
    }
}

fn f66(a0: i64, a1: i64) -> libcc2rs::DivResult<i64> {
    libcc2rs::DivResult {
        quot: a0 / a1,
        rem: a0 % a1,
    }
}
