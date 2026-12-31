// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

#[cfg(target_os = "linux")]
fn f1(a0: i32, a1: i32, a2: i32, a3: u64, a4: i32) -> i64 {
    libcc2rs::new_timer(a0, a1, a2, a3, a4)
}

#[cfg(target_os = "linux")]
unsafe fn f2(a0: i32, a1: Option<unsafe fn(*mut ::libc::c_void)>, a2: *mut ::libc::c_void) -> i64 {
    libcc2rs::unsafe_timer::create_thread(a0, a1, a2)
}

#[cfg(target_os = "linux")]
fn f3(a0: i64) -> i32 {
    libcc2rs::delete_timer(a0)
}

#[cfg(target_os = "linux")]
unsafe fn f4(a0: i64, a1: i32, a2: *const i64, a3: *mut i64) -> i32 {
    let (__old, __result) = libcc2rs::set_timer(a0, a1, a2.cast::<[i64; 4]>().read());
    a3.cast::<[i64; 4]>().write(__old);
    __result
}

#[cfg(target_os = "linux")]
unsafe fn f5(a0: i64, a1: *mut i64) -> i32 {
    let (__time, __result) = libcc2rs::time_of_timer(a0);
    a1.cast::<[i64; 4]>().write(__time);
    __result
}

#[cfg(target_os = "linux")]
fn f6(a0: i64) -> i32 {
    libcc2rs::overrun_of_timer(a0)
}
