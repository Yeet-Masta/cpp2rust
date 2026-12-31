// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

fn f1(a0: AnyPtr, a1: usize, a2: i32, a3: i32, a4: i32, a5: i64) -> AnyPtr {
    libcc2rs::c_mmap(a0, a1, a2, a3, a4, a5)
}

fn f2(a0: AnyPtr, a1: usize) -> i32 {
    libcc2rs::c_munmap(a0, a1)
}

fn f3(a0: AnyPtr, a1: usize, a2: i32) -> i32 {
    libcc2rs::c_msync(a0, a1, a2)
}

fn f4(a0: AnyPtr, a1: usize, a2: i32) -> i32 {
    0
}

fn f5(a0: AnyPtr, a1: usize, a2: i32) -> i32 {
    0
}

fn f6(a0: AnyPtr, a1: usize) -> i32 {
    0
}

fn f7(a0: AnyPtr, a1: usize) -> i32 {
    0
}

#[cfg(target_os = "linux")]
fn f8(a0: AnyPtr, a1: usize, a2: usize, a3: i32, va: Box<[VaArg]>) -> AnyPtr {
    libcc2rs::c_mremap(a0, a1, a2, a3, &va)
}

#[cfg(target_os = "linux")]
fn f9(a0: AnyPtr, a1: usize, a2: Ptr<u8>) -> i32 {
    libcc2rs::c_mincore(a1, a2)
}

#[cfg(target_os = "linux")]
fn f10(a0: AnyPtr, a1: usize, a2: u32) -> i32 {
    0
}

fn f11(a0: AnyPtr, a1: usize, a2: i32) -> i32 {
    0
}
