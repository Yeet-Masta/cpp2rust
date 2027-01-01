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

fn f4(
    a0: i32,
    a1: i32,
    a2: FnPtr<fn(i32)>,
    a3: Ptr<i32>,
    a4: Ptr<u64>,
    a5: Ptr<i32>,
) -> FnPtr<fn(i32)> {
    libcc2rs::set_signal_action(a0, a1, a2, a3, a4, a5)
}

fn f5(a0: FnPtr<fn(i32, i32, i32, i32, u32, i32, i64, i32, u64)>) {
    libcc2rs::set_siginfo_handler(a0)
}

fn f6(a0: i32, a1: u64, a2: Ptr<i32>) -> u64 {
    let (__mask, __error) = libcc2rs::signal_mask(a0, a1);
    a2.write(__error);
    __mask
}

fn f8(a0: u64) -> i32 {
    libcc2rs::wait_until_signal(Some(a0))
}

fn f9(a0: u64, a1: Ptr<i32>) -> i32 {
    let (__signal, __error) = libcc2rs::wait_for_signal(a0);
    a1.write(__signal);
    __error
}

fn f10(a0: libc::pid_t, a1: i32) -> i32 {
    libcc2rs::send_signal_to_group(a0, a1)
}

fn f11(a0: u64, a1: i64, a2: i64, a3: Ptr<i64>) -> i32 {
    let (__fields, __signal) =
        libcc2rs::without_foreign_turn(|| libcc2rs::wait_for_signal_info(a0, a1, a2));
    for (__i, __field) in __fields.into_iter().enumerate() {
        a3.offset(__i).write(__field);
    }
    __signal
}

fn f12(a0: i32, a1: i32, a2: u64) -> i32 {
    libcc2rs::without_foreign_turn(|| libcc2rs::queue_signal(a0, a1, a2))
}

fn f13() {
    libcc2rs::raise_signal(libc::SIGTRAP);
}

fn f14(a0: i32, a1: AnyPtr, a2: i32, a3: u64, a4: Ptr<AnyPtr>, a5: Ptr<i32>, a6: Ptr<u64>) -> i32 {
    libcc2rs::c_sigaltstack((a0 != 0).then_some((a1, a2, a3)), a4, a5, a6)
}

fn f15(a0: Ptr<i8>, a1: i32, a2: i32, a3: i64, a4: u32, a5: i32) {
    let __text = if a0.is_null() {
        Vec::new()
    } else {
        a0.to_c_u8_bytes()
    };
    libcc2rs::print_signal(&__text, (a1, a2), a3, a4, a5)
}
