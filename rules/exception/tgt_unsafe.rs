// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::unsafe_model::*;

fn t1() -> ExceptionPtr {
    ExceptionPtr::default()
}

fn f1() -> ExceptionPtr {
    ExceptionPtr::default()
}

fn f2() -> ExceptionPtr {
    ExceptionPtr::default()
}

fn f3(a0: &ExceptionPtr, a1: &ExceptionPtr) -> bool {
    *a0 == *a1
}

fn f4(a0: &ExceptionPtr) -> bool {
    !a0.is_null()
}

fn f5() -> ExceptionPtr {
    libcc2rs::current_exception()
}

fn f6(a0: ExceptionPtr) {
    libcc2rs::rethrow_exception(a0)
}

fn f7() {
    libcc2rs::terminate()
}

fn f8() -> i32 {
    libcc2rs::uncaught_exceptions()
}

fn f9() -> bool {
    libcc2rs::uncaught_exceptions() > 0
}

fn f10(a0: Option<unsafe fn()>) -> Option<unsafe fn()> {
    libcc2rs::set_terminate::<Option<unsafe fn()>>(a0)
}

fn f11() -> Option<unsafe fn()> {
    libcc2rs::get_terminate::<Option<unsafe fn()>>()
}

fn f12(a0: *const libc::c_char) {
    std::process::abort()
}

fn f13(a0: *const libc::c_char) {
    std::process::abort()
}

fn f14(a0: *const libc::c_char) {
    std::process::abort()
}

fn f15(a0: *const libc::c_char) {
    std::process::abort()
}

fn f16(a0: *const libc::c_char) {
    std::process::abort()
}

fn f17(a0: *const libc::c_char) {
    std::process::abort()
}

fn f18(a0: *const libc::c_char) {
    std::process::abort()
}

fn f19(a0: *const libc::c_char) {
    std::process::abort()
}

fn f20(a0: *const libc::c_char) {
    std::process::abort()
}

fn f21() {
    std::process::abort()
}

fn f22() {
    std::process::abort()
}

fn f23() {
    std::process::abort()
}

fn f24() {
    std::process::abort()
}

fn f25() {
    std::process::abort()
}

fn f26() {
    std::process::abort()
}

fn f27() {
    std::process::abort()
}

fn f28() {
    std::process::abort()
}

fn f29() {
    std::process::abort()
}

fn f40(a0: &ExceptionPtr, a1: &ExceptionPtr) -> bool {
    *a0 != *a1
}

fn f41(a0: &mut ExceptionPtr) -> ExceptionPtr {
    ::std::mem::take(a0)
}

fn f42(a0: Option<unsafe fn()>) -> Option<unsafe fn()> {
    libcc2rs::set_unexpected::<Option<unsafe fn()>>(a0)
}

fn f43() -> Option<unsafe fn()> {
    libcc2rs::get_unexpected::<Option<unsafe fn()>>()
}

fn f44() {
    libcc2rs::unexpected()
}

fn f45<'a>(a0: &'a mut ExceptionPtr, a1: &mut ExceptionPtr) -> &'a mut ExceptionPtr {
    *a0 = ::std::mem::take(a1);
    a0
}
