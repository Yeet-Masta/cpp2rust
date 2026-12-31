// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

fn f1(a0: Ptr<i8>, va: Box<[VaArg]>) {
    libcc2rs::c_warn(a0, va.iter())
}

fn f2(a0: Ptr<i8>, va: Box<[VaArg]>) {
    libcc2rs::c_warnx(a0, va.iter())
}

fn f3(a0: i32, a1: Ptr<i8>, va: Box<[VaArg]>) {
    libcc2rs::c_warn(a1, va.iter());
    libcc2rs::cpp2rust_exit(a0);
}

fn f4(a0: i32, a1: Ptr<i8>, va: Box<[VaArg]>) {
    libcc2rs::c_warnx(a1, va.iter());
    libcc2rs::cpp2rust_exit(a0);
}

fn f5(a0: Ptr<i8>, a1: Ptr<VaArg>) {
    libcc2rs::c_warn(a0, a1)
}

fn f6(a0: Ptr<i8>, a1: Ptr<VaArg>) {
    libcc2rs::c_warnx(a0, a1)
}

fn f7(a0: i32, a1: Ptr<i8>, a2: Ptr<VaArg>) {
    libcc2rs::c_warn(a1, a2);
    libcc2rs::cpp2rust_exit(a0);
}

fn f8(a0: i32, a1: Ptr<i8>, a2: Ptr<VaArg>) {
    libcc2rs::c_warnx(a1, a2);
    libcc2rs::cpp2rust_exit(a0);
}
