// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

fn f1(a0: Ptr<i32>) -> usize {
    libcc2rs::wide(&a0).len()
}

fn f2(a0: Ptr<i32>, a1: Ptr<i32>) -> Ptr<i32> {
    libcc2rs::c_wcscpy(a0, a1)
}

fn f3(a0: Ptr<i32>, a1: Ptr<i32>, a2: usize) -> Ptr<i32> {
    libcc2rs::c_wcsncpy(a0, a1, a2)
}

fn f4(a0: Ptr<i32>, a1: Ptr<i32>) -> Ptr<i32> {
    libcc2rs::c_wcscat(a0, a1)
}

fn f5(a0: Ptr<i32>, a1: Ptr<i32>) -> i32 {
    libcc2rs::c_wcscmp(a0, a1)
}

fn f6(a0: Ptr<i32>, a1: Ptr<i32>, a2: usize) -> i32 {
    libcc2rs::c_wcsncmp(a0, a1, a2)
}

fn f7(a0: Ptr<i32>, a1: i32) -> Ptr<i32> {
    libcc2rs::c_wcschr(a0, a1)
}

fn f8(a0: Ptr<i32>, a1: i32) -> Ptr<i32> {
    libcc2rs::c_wcsrchr(a0, a1)
}

fn f9(a0: Ptr<i32>, a1: Ptr<i32>) -> Ptr<i32> {
    libcc2rs::c_wcsstr(a0, a1)
}

fn f10(a0: Ptr<i32>, a1: Ptr<i32>, a2: usize) -> Ptr<i32> {
    libcc2rs::c_wmemcpy(a0, a1, a2)
}

fn f11(a0: Ptr<i32>, a1: Ptr<i32>, a2: usize) -> Ptr<i32> {
    libcc2rs::c_wmemcpy(a0, a1, a2)
}

fn f12(a0: Ptr<i32>, a1: i32, a2: usize) -> Ptr<i32> {
    libcc2rs::c_wmemset(a0, a1, a2)
}

fn f13(a0: Ptr<i32>, a1: Ptr<i32>, a2: usize) -> i32 {
    libcc2rs::c_wmemcmp(a0, a1, a2)
}

fn f14(a0: Ptr<i32>, a1: i32, a2: usize) -> Ptr<i32> {
    libcc2rs::c_wmemchr(a0, a1, a2)
}

fn f15(a0: Ptr<i32>, a1: Ptr<Ptr<i32>>, a2: i32) -> i64 {
    libcc2rs::c_wcstol(a0, a1, a2)
}

fn f16(a0: Ptr<i32>, a1: Ptr<Ptr<i32>>) -> f64 {
    libcc2rs::c_wcstod(a0, a1)
}

fn f17(a0: Ptr<i32>, a1: i32) -> Ptr<i32> {
    libcc2rs::c_wcschr(a0, a1)
}

fn f18(a0: Ptr<i32>, a1: i32) -> Ptr<i32> {
    libcc2rs::c_wcschr(a0, a1)
}

fn f19(a0: Ptr<i32>, a1: i32) -> Ptr<i32> {
    libcc2rs::c_wcsrchr(a0, a1)
}

fn f20(a0: Ptr<i32>, a1: i32) -> Ptr<i32> {
    libcc2rs::c_wcsrchr(a0, a1)
}

fn f21(a0: Ptr<i32>, a1: Ptr<i32>) -> Ptr<i32> {
    libcc2rs::c_wcsstr(a0, a1)
}

fn f22(a0: Ptr<i32>, a1: Ptr<i32>) -> Ptr<i32> {
    libcc2rs::c_wcsstr(a0, a1)
}

fn f23(a0: Ptr<i32>, a1: i32, a2: usize) -> Ptr<i32> {
    libcc2rs::c_wmemchr(a0, a1, a2)
}

fn f24(a0: Ptr<i32>, a1: i32, a2: usize) -> Ptr<i32> {
    libcc2rs::c_wmemchr(a0, a1, a2)
}

fn f25(a0: Ptr<i32>, a1: Ptr<i8>, a2: usize) -> usize {
    libcc2rs::c_mbstowcs(a0, a1, a2)
}

fn f26(a0: Ptr<i8>, a1: Ptr<i32>, a2: usize) -> usize {
    libcc2rs::c_wcstombs(a0, a1, a2)
}

fn f27(a0: Ptr<i32>, a1: Ptr<i8>, a2: usize) -> i32 {
    libcc2rs::c_mbtowc(a0, a1, a2)
}

fn f28(a0: Ptr<i8>, a1: i32) -> i32 {
    libcc2rs::c_wctomb(a0, a1)
}

fn f29(a0: Ptr<i8>, a1: usize) -> i32 {
    libcc2rs::c_mblen(a0, a1)
}

fn f32(a0: Ptr<i32>, a1: Ptr<Ptr<i32>>, a2: i32) -> u64 {
    libcc2rs::c_wcstoul(a0, a1, a2)
}

fn f33(a0: Ptr<i32>, a1: Ptr<Ptr<i32>>, a2: i32) -> i64 {
    libcc2rs::c_wcstol(a0, a1, a2)
}

fn f34(a0: Ptr<i32>, a1: Ptr<Ptr<i32>>, a2: i32) -> u64 {
    libcc2rs::c_wcstoul(a0, a1, a2)
}

fn f35(a0: Ptr<i32>, a1: Ptr<Ptr<i32>>) -> f32 {
    libcc2rs::c_wcstof(a0, a1)
}

fn f36(a0: Ptr<i32>, a1: Ptr<i32>) -> usize {
    libcc2rs::c_wcsspn(a0, a1)
}

fn f37(a0: Ptr<i32>, a1: Ptr<i32>) -> usize {
    libcc2rs::c_wcscspn(a0, a1)
}

fn f38(a0: Ptr<i32>) -> Ptr<i32> {
    libcc2rs::c_wcsdup(a0)
}

fn f39(a0: i32, a1: Ptr<CFile>) -> u32 {
    libcc2rs::c_fputwc(a0, a1)
}

fn f40(a0: i32, a1: Ptr<CFile>) -> u32 {
    libcc2rs::c_fputwc(a0, a1)
}

fn f41(a0: i32) -> u32 {
    libcc2rs::c_fputwc(a0, libcc2rs::c_stdout())
}

fn f42(a0: Ptr<i32>, a1: Ptr<CFile>) -> i32 {
    libcc2rs::c_fputws(a0, a1)
}

fn f43(a0: Ptr<i32>, va: Box<[VaArg]>) -> i32 {
    libcc2rs::c_fwprintf(libcc2rs::c_stdout(), a0, &va)
}

fn f44(a0: Ptr<CFile>, a1: Ptr<i32>, va: Box<[VaArg]>) -> i32 {
    libcc2rs::c_fwprintf(a0, a1, &va)
}

fn f45(a0: Ptr<i32>, a1: usize, a2: Ptr<i32>, va: Box<[VaArg]>) -> i32 {
    libcc2rs::c_swprintf(a0, a1, a2, &va)
}

fn f46(a0: Ptr<i32>, a1: Ptr<i32>) -> Ptr<i32> {
    libcc2rs::c_wcspbrk(a0, a1)
}

fn f47(a0: Ptr<i32>, a1: Ptr<i32>) -> Ptr<i32> {
    libcc2rs::c_wcspbrk(a0, a1)
}

fn f48(a0: Ptr<i32>, a1: Ptr<i32>) -> Ptr<i32> {
    libcc2rs::c_wcspbrk(a0, a1)
}

fn f49(a0: u32, a1: i32) -> i32 {
    libcc2rs::c_decode_character(a0, a1)
}

fn f50(a0: i32) -> i64 {
    libcc2rs::c_encode_character(a0)
}

fn f52(a0: Ptr<CFile>) -> u32 {
    libcc2rs::c_fgetwc(a0)
}

fn f53(a0: u32, a1: Ptr<CFile>) -> u32 {
    libcc2rs::c_ungetwc(a0, a1)
}

fn f54(a0: Ptr<Ptr<i32>>, a1: Ptr<usize>) -> Ptr<CFile> {
    libcc2rs::c_open_wmemstream(a0, a1)
}
