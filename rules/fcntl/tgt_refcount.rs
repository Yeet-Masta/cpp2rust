// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

fn t1() -> Flock {
    <Flock>::zero_init()
}

fn f1(a0: i32, a1: i32, va: Box<[VaArg]>) -> i32 {
    libcc2rs::c_fcntl(a0, a1, &va)
}

fn f2(a0: Ptr<i8>, a1: i32, va: Box<[VaArg]>) -> i32 {
    libcc2rs::c_openat(::libc::AT_FDCWD, a0, a1, &va)
}
