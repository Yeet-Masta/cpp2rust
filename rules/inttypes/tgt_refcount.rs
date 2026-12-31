// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

fn f1(a0: Ptr<i8>, a1: Ptr<Ptr<i8>>, a2: i32) -> i64 {
    libcc2rs::c_strtol(a0, a1, a2)
}

fn f2(a0: Ptr<i8>, a1: Ptr<Ptr<i8>>, a2: i32) -> u64 {
    libcc2rs::c_strtoul(a0, a1, a2)
}
