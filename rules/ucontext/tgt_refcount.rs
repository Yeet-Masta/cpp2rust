// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

#[cfg(target_os = "linux")]
fn f1(a0: AnyPtr) -> u64 {
    libcc2rs::c_save_context(a0)
}

#[cfg(target_os = "linux")]
fn f2(a0: AnyPtr, a1: FnPtr<fn(AnyPtr) -> u64>, a2: AnyPtr) -> u64 {
    libcc2rs::c_make_context(a0, a1, a2)
}

#[cfg(target_os = "linux")]
fn f3(a0: AnyPtr, a1: AnyPtr, a2: Ptr<u64>, a3: u64) -> i32 {
    libcc2rs::c_switch_context(a0, a1, a2, a3)
}
