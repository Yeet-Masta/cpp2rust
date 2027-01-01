// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

#[cfg(target_os = "linux")]
fn f1(a0: i32, va: Box<[VaArg]>) -> i32 {
    libcc2rs::c_prctl(a0, &va)
}

#[cfg(target_os = "linux")]
fn f2(a0: i32, a1: i32, a2: i32, va: Box<[VaArg]>) -> i32 {
    libcc2rs::c_semctl(a0, a1, a2, &va)
}

#[cfg(target_os = "linux")]
fn f3(a0: Ptr<i8>, a1: Ptr<i8>, a2: Ptr<i8>, a3: u64, a4: AnyPtr) -> i32 {
    libcc2rs::c_mount(a0, a1, a2, a3, a4)
}

#[cfg(target_os = "linux")]
fn f4(a0: Ptr<u64>) {
    for (__i, __field) in libcc2rs::allocation_statistics().into_iter().enumerate() {
        a0.offset(__i).write(__field);
    }
}

#[cfg(target_os = "linux")]
fn f5(a0: i32, a1: AnyPtr, a2: AnyPtr) -> i32 {
    libcc2rs::c_utmp(a0, a1, a2)
}
