// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

fn f1(a0: i32, a1: Ptr<i8>, va: Box<[VaArg]>) {
    libcc2rs::c_syslog(a0, a1, va.iter())
}

fn f2(a0: i32, a1: Ptr<i8>, a2: Ptr<VaArg>) {
    libcc2rs::c_syslog(a0, a1, a2)
}

fn f3(a0: Ptr<i8>, a1: i32, a2: i32) {
    libcc2rs::c_openlog(a0, a1, a2)
}
