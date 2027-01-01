// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

#[cfg(target_os = "linux")]
unsafe fn f1(a0: *mut ::libc::c_void) -> u64 {
    libcc2rs::unsafe_context::save(a0)
}

#[cfg(target_os = "linux")]
unsafe fn f2(
    a0: *mut ::libc::c_void,
    a1: Option<unsafe fn(*mut ::libc::c_void) -> u64>,
    a2: *mut ::libc::c_void,
) -> u64 {
    libcc2rs::unsafe_context::make(a0, a1, a2)
}

#[cfg(target_os = "linux")]
unsafe fn f3(a0: *mut ::libc::c_void, a1: *const ::libc::c_void, a2: *mut u64, a3: u64) -> i32 {
    libcc2rs::unsafe_context::switch(a0, a1, a2, a3)
}
