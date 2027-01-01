// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

fn t1() -> Option<unsafe fn(i32)> {
    None
}

unsafe fn f1(a0: i32, a1: Option<unsafe fn(i32)>) -> Option<unsafe fn(i32)> {
    libcc2rs::set_signal_handler_unsafe(a0, a1)
}

unsafe fn f2(a0: i32) -> i32 {
    libcc2rs::raise_signal_unsafe(a0)
}

unsafe fn f3(a0: libc::pid_t, a1: i32) -> i32 {
    libc::kill(a0, a1)
}

unsafe fn f4(
    a0: i32,
    a1: i32,
    a2: Option<unsafe fn(i32)>,
    a3: *mut i32,
    a4: *mut u64,
    a5: *mut i32,
) -> Option<unsafe fn(i32)> {
    libcc2rs::set_signal_action_unsafe(a0, a1, a2, a3, a4, a5)
}

unsafe fn f5(a0: Option<unsafe fn(i32, i32, i32, i32, u32, i32, i64, i32, u64)>) {
    libcc2rs::set_siginfo_handler_unsafe(a0)
}

unsafe fn f6(a0: i32, a1: u64, a2: *mut i32) -> u64 {
    let (__mask, __error) = libcc2rs::signal_mask(a0, a1);
    a2.write(__error);
    __mask
}

fn f7() -> u64 {
    libcc2rs::pending_signals()
}

fn f8(a0: u64) -> i32 {
    libcc2rs::suspend_until_signal(a0)
}

unsafe fn f9(a0: u64, a1: *mut i32) -> i32 {
    let (__signal, __error) = libcc2rs::wait_for_signal(a0);
    a1.write(__signal);
    __error
}

unsafe fn f10(a0: libc::pid_t, a1: i32) -> i32 {
    libc::killpg(a0, a1)
}

unsafe fn f11(a0: u64, a1: i64, a2: i64, a3: *mut i64) -> i32 {
    let (__fields, __signal) = libcc2rs::wait_for_signal_info(a0, a1, a2);
    a3.cast::<[i64; 8]>().write(__fields);
    __signal
}

fn f12(a0: i32, a1: i32, a2: u64) -> i32 {
    libcc2rs::queue_signal(a0, a1, a2)
}

unsafe fn f13() {
    libcc2rs::raise_signal_unsafe(libc::SIGTRAP);
}
