// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

fn f1(a0: usize) -> AnyPtr {
    libcc2rs::c_malloc(a0)
}

fn f2(a0: AnyPtr) {
    libcc2rs::c_free(a0)
}

fn f3(a0: usize) -> AnyPtr {
    libcc2rs::c_malloc(a0)
}

fn f4(a0: AnyPtr) {
    libcc2rs::c_free(a0)
}

fn f5<T1: ByteRepr>(a0: Ptr<T1>) -> Ptr<T1> {
    a0
}

fn f6(a0: usize, a1: usize) -> AnyPtr {
    libcc2rs::c_aligned_alloc(a1, a0)
}

fn f7(a0: AnyPtr, a1: usize) {
    libcc2rs::c_free(a0)
}

fn f8(a0: usize, a1: usize) -> AnyPtr {
    libcc2rs::c_aligned_alloc(a1, a0)
}

fn f9(a0: AnyPtr, a1: usize) {
    libcc2rs::c_free(a0)
}

fn f10(a0: AnyPtr, a1: usize) {
    libcc2rs::c_free(a0)
}

fn f11(a0: AnyPtr, a1: usize) {
    libcc2rs::c_free(a0)
}

fn f12() -> Ptr<u8> {
    Ptr::alloc(0)
}

fn f13(a0: usize, a1: &u8) -> AnyPtr {
    libcc2rs::c_malloc(a0)
}

fn f14(a0: usize, a1: &u8) -> AnyPtr {
    libcc2rs::c_malloc(a0)
}

fn f16(a0: AnyPtr, a1: AnyPtr) {
    let _: (AnyPtr, AnyPtr) = (a0, a1);
}

fn f17(a0: AnyPtr, a1: AnyPtr) {
    let _: (AnyPtr, AnyPtr) = (a0, a1);
}

fn f18(a0: AnyPtr, a1: usize, a2: usize) {
    libcc2rs::c_free(a0)
}

fn f19(a0: AnyPtr, a1: usize, a2: usize) {
    libcc2rs::c_free(a0)
}

fn f20(a0: usize, a1: usize, a2: &u8) -> AnyPtr {
    libcc2rs::c_aligned_alloc(a1, a0)
}

fn f21(a0: usize, a1: usize, a2: &u8) -> AnyPtr {
    libcc2rs::c_aligned_alloc(a1, a0)
}

fn f22(a0: AnyPtr, a1: &u8) {
    libcc2rs::c_free(a0)
}

fn f23(a0: AnyPtr, a1: &u8) {
    libcc2rs::c_free(a0)
}

fn f24(a0: AnyPtr, a1: usize, a2: &u8) {
    libcc2rs::c_free(a0)
}

fn f25(a0: AnyPtr, a1: usize, a2: &u8) {
    libcc2rs::c_free(a0)
}
