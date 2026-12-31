// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

fn t1() -> Option<unsafe fn(i32)> {
    None
}

unsafe fn f1(a0: i32, a1: Option<unsafe fn(i32)>) -> Option<unsafe fn(i32)> {
    libcc2rs::set_signal_handler_unsafe(a0, a1)
}

unsafe fn f2(a0: i32) -> i32 {
    libc::raise(a0)
}

unsafe fn f3(a0: libc::pid_t, a1: i32) -> i32 {
    libc::kill(a0, a1)
}
