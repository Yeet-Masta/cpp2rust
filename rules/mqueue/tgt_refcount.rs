// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

#[cfg(target_os = "linux")]
fn f1(a0: Ptr<i8>, a1: i32, va: Box<[VaArg]>) -> i32 {
    libcc2rs::c_mq_open(a0, a1, &va)
}
