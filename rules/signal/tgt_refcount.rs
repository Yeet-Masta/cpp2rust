// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

fn t1() -> FnPtr<fn(i32)> {
    FnPtr::null()
}

fn f1(a0: i32, a1: FnPtr<fn(i32)>) -> FnPtr<fn(i32)> {
    libcc2rs::set_signal_handler(a0, a1)
}

fn f2(a0: i32) -> i32 {
    libcc2rs::raise_signal(a0)
}

fn f3(a0: libc::pid_t, a1: i32) -> i32 {
    libcc2rs::send_signal(a0, a1)
}
