// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

fn f10(a0: FnPtr<fn()>) -> FnPtr<fn()> {
    libcc2rs::set_terminate(a0)
}

fn f11() -> FnPtr<fn()> {
    libcc2rs::get_terminate::<FnPtr<fn()>>()
}

fn f42(a0: FnPtr<fn()>) -> FnPtr<fn()> {
    libcc2rs::set_unexpected(a0)
}

fn f43() -> FnPtr<fn()> {
    libcc2rs::get_unexpected::<FnPtr<fn()>>()
}

fn f12(a0: Ptr<i8>) {
    std::process::abort()
}

fn f13(a0: Ptr<i8>) {
    std::process::abort()
}

fn f14(a0: Ptr<i8>) {
    std::process::abort()
}

fn f15(a0: Ptr<i8>) {
    std::process::abort()
}

fn f16(a0: Ptr<i8>) {
    std::process::abort()
}

fn f17(a0: Ptr<i8>) {
    std::process::abort()
}

fn f18(a0: Ptr<i8>) {
    std::process::abort()
}

fn f19(a0: Ptr<i8>) {
    std::process::abort()
}

fn f20(a0: Ptr<i8>) {
    std::process::abort()
}
