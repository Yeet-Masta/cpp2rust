// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

fn t1() -> libcc2rs::Utsname {
    Default::default()
}

fn f1(a0: Ptr<Utsname>) -> i32 {
    libcc2rs::c_uname(a0)
}
