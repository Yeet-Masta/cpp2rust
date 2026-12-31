// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

#[cfg(target_os = "linux")]
fn f1(a0: i32, a1: i32, a2: i32, a3: u64, a4: i32) -> i64 {
    libcc2rs::with_foreign_errno(|| libcc2rs::new_timer(a0, a1, a2, a3, a4))
}

#[cfg(target_os = "linux")]
fn f2(a0: i32, a1: FnPtr<fn(AnyPtr)>, a2: AnyPtr) -> i64 {
    libcc2rs::c_timer_create_thread(a0, a1, a2)
}

#[cfg(target_os = "linux")]
fn f3(a0: i64) -> i32 {
    libcc2rs::with_foreign_errno(|| libcc2rs::delete_timer(a0))
}

#[cfg(target_os = "linux")]
fn f4(a0: i64, a1: i32, a2: Ptr<i64>, a3: Ptr<i64>) -> i32 {
    libcc2rs::c_timer_settime(a0, a1, a2, a3)
}

#[cfg(target_os = "linux")]
fn f5(a0: i64, a1: Ptr<i64>) -> i32 {
    libcc2rs::c_timer_gettime(a0, a1)
}

#[cfg(target_os = "linux")]
fn f6(a0: i64) -> i32 {
    libcc2rs::with_foreign_errno(|| libcc2rs::overrun_of_timer(a0))
}
