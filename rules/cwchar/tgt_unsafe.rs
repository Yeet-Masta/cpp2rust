// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::unsafe_model::*;

unsafe fn f1(a0: *const i32) -> usize {
    libc::wcslen(a0)
}

unsafe fn f2(a0: *mut i32, a1: *const i32) -> *mut i32 {
    libcc2rs::c_api::wcscpy(a0, a1)
}

unsafe fn f3(a0: *mut i32, a1: *const i32, a2: usize) -> *mut i32 {
    libcc2rs::c_api::wcsncpy(a0, a1, a2)
}

unsafe fn f4(a0: *mut i32, a1: *const i32) -> *mut i32 {
    libcc2rs::c_api::wcscat(a0, a1)
}

unsafe fn f5(a0: *const i32, a1: *const i32) -> i32 {
    libcc2rs::c_api::wcscmp(a0, a1)
}

unsafe fn f6(a0: *const i32, a1: *const i32, a2: usize) -> i32 {
    libcc2rs::c_api::wcsncmp(a0, a1, a2)
}

unsafe fn f7(a0: *const i32, a1: i32) -> *mut i32 {
    libcc2rs::c_api::wcschr(a0, a1)
}

unsafe fn f8(a0: *const i32, a1: i32) -> *mut i32 {
    libcc2rs::c_api::wcsrchr(a0, a1)
}

unsafe fn f9(a0: *const i32, a1: *const i32) -> *mut i32 {
    libcc2rs::c_api::wcsstr(a0, a1)
}

unsafe fn f10(a0: *mut i32, a1: *const i32, a2: usize) -> *mut i32 {
    std::ptr::copy_nonoverlapping(a1, a0, a2);
    a0
}

unsafe fn f11(a0: *mut i32, a1: *const i32, a2: usize) -> *mut i32 {
    std::ptr::copy(a1, a0, a2);
    a0
}

unsafe fn f12(a0: *mut i32, a1: i32, a2: usize) -> *mut i32 {
    std::slice::from_raw_parts_mut(a0, a2).fill(a1);
    a0
}

unsafe fn f13(a0: *const i32, a1: *const i32, a2: usize) -> i32 {
    libcc2rs::c_api::wmemcmp(a0, a1, a2)
}

unsafe fn f14(a0: *const i32, a1: i32, a2: usize) -> *mut i32 {
    libc::wmemchr(a0, a1, a2)
}

unsafe fn f15(a0: *const i32, a1: *mut *mut i32, a2: i32) -> i64 {
    libcc2rs::c_api::wcstol(a0, a1, a2)
}

unsafe fn f16(a0: *const i32, a1: *mut *mut i32) -> f64 {
    libcc2rs::c_api::wcstod(a0, a1)
}

unsafe fn f17(a0: *const i32, a1: i32) -> *const i32 {
    libcc2rs::c_api::wcschr(a0, a1).cast_const()
}

unsafe fn f18(a0: *mut i32, a1: i32) -> *mut i32 {
    libcc2rs::c_api::wcschr(a0.cast_const(), a1)
}

unsafe fn f19(a0: *const i32, a1: i32) -> *const i32 {
    libcc2rs::c_api::wcsrchr(a0, a1).cast_const()
}

unsafe fn f20(a0: *mut i32, a1: i32) -> *mut i32 {
    libcc2rs::c_api::wcsrchr(a0.cast_const(), a1)
}

unsafe fn f21(a0: *const i32, a1: *const i32) -> *const i32 {
    libcc2rs::c_api::wcsstr(a0, a1).cast_const()
}

unsafe fn f22(a0: *mut i32, a1: *const i32) -> *mut i32 {
    libcc2rs::c_api::wcsstr(a0.cast_const(), a1)
}

unsafe fn f23(a0: *const i32, a1: i32, a2: usize) -> *const i32 {
    libc::wmemchr(a0, a1, a2).cast_const()
}

unsafe fn f24(a0: *mut i32, a1: i32, a2: usize) -> *mut i32 {
    libc::wmemchr(a0.cast_const(), a1, a2)
}

unsafe fn f25(a0: *mut i32, a1: *const libc::c_char, a2: usize) -> usize {
    libcc2rs::c_api::mbstowcs(a0, a1, a2)
}

unsafe fn f26(a0: *mut libc::c_char, a1: *const i32, a2: usize) -> usize {
    libcc2rs::c_api::wcstombs(a0, a1, a2)
}

unsafe fn f27(a0: *mut i32, a1: *const libc::c_char, a2: usize) -> i32 {
    libcc2rs::c_api::mbtowc(a0, a1, a2)
}

unsafe fn f28(a0: *mut libc::c_char, a1: i32) -> i32 {
    libcc2rs::c_api::wctomb(a0, a1)
}

unsafe fn f29(a0: *const libc::c_char, a1: usize) -> i32 {
    libcc2rs::c_api::mblen(a0, a1)
}

fn f30(a0: i32) -> u32 {
    libcc2rs::c_api::btowc(a0)
}

fn f31(a0: u32) -> i32 {
    libcc2rs::c_api::wctob(a0)
}

unsafe fn f32(a0: *const i32, a1: *mut *mut i32, a2: i32) -> u64 {
    libcc2rs::c_api::wcstoul(a0, a1, a2)
}

unsafe fn f33(a0: *const i32, a1: *mut *mut i32, a2: i32) -> i64 {
    libcc2rs::c_api::wcstol(a0, a1, a2)
}

unsafe fn f34(a0: *const i32, a1: *mut *mut i32, a2: i32) -> u64 {
    libcc2rs::c_api::wcstoul(a0, a1, a2)
}

unsafe fn f35(a0: *const i32, a1: *mut *mut i32) -> f32 {
    libcc2rs::c_api::wcstof(a0, a1)
}

unsafe fn f36(a0: *const i32, a1: *const i32) -> usize {
    libcc2rs::c_api::wcsspn(a0, a1)
}

unsafe fn f37(a0: *const i32, a1: *const i32) -> usize {
    libcc2rs::c_api::wcscspn(a0, a1)
}

unsafe fn f38(a0: *const i32) -> *mut i32 {
    libcc2rs::c_api::wcsdup(a0)
}

unsafe fn f39(a0: i32, a1: *mut ::libc::FILE) -> u32 {
    libcc2rs::c_api::fputwc(a0, a1)
}

unsafe fn f40(a0: i32, a1: *mut ::libc::FILE) -> u32 {
    libcc2rs::c_api::putwc(a0, a1)
}

unsafe fn f41(a0: i32) -> u32 {
    libcc2rs::c_api::putwc(a0, c_stdout())
}

unsafe fn f42(a0: *const i32, a1: *mut ::libc::FILE) -> i32 {
    libcc2rs::c_api::fputws(a0, a1)
}

unsafe extern "C" {
    fn f43(a0: *const i32, ...) -> i32;
}

unsafe extern "C" {
    fn f44(a0: *mut ::libc::FILE, a1: *const i32, ...) -> i32;
}

unsafe extern "C" {
    fn f45(a0: *mut i32, a1: usize, a2: *const i32, ...) -> i32;
}

unsafe fn f46(a0: *const i32, a1: *const i32) -> *mut i32 {
    libcc2rs::c_api::wcspbrk(a0, a1)
}

unsafe fn f47(a0: *const i32, a1: *const i32) -> *const i32 {
    libcc2rs::c_api::wcspbrk(a0, a1).cast_const()
}

unsafe fn f48(a0: *mut i32, a1: *const i32) -> *mut i32 {
    libcc2rs::c_api::wcspbrk(a0.cast_const(), a1)
}

fn f49(a0: u32, a1: i32) -> i32 {
    libcc2rs::decode_character(a0, a1)
}

fn f50(a0: i32) -> i64 {
    libcc2rs::encode_character(a0)
}

fn f51(a0: i32) -> i32 {
    libcc2rs::c_api::wcwidth(a0)
}

unsafe fn f52(a0: *mut ::libc::FILE) -> u32 {
    libcc2rs::c_api::fgetwc(a0)
}

unsafe fn f53(a0: u32, a1: *mut ::libc::FILE) -> u32 {
    libcc2rs::c_api::ungetwc(a0, a1)
}

unsafe fn f54(a0: *mut *mut i32, a1: *mut usize) -> *mut ::libc::FILE {
    libcc2rs::c_api::open_wmemstream(a0, a1)
}
