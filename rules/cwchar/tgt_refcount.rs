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
