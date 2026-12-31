// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#[cfg(target_os = "linux")]
unsafe extern "C" {
    fn f1(a0: *const i8, a1: i32, ...) -> i32;
}

#[cfg(target_os = "linux")]
fn f2(a0: i32, a1: i32, a2: i32, a3: u64) -> i32 {
    libcc2rs::c_mq_notify(a0, a1, a2, a3)
}
