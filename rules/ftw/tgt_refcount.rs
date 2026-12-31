// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

fn t1() -> Ftw {
    <Ftw>::zero_init()
}

fn f1(a0: Ptr<i8>, a1: FnPtr<fn(Ptr<i8>, Ptr<Stat>, i32) -> i32>, a2: i32) -> i32 {
    libcc2rs::c_ftw(a0, a1, a2)
}

fn f2(
    a0: Ptr<i8>,
    a1: FnPtr<fn(Ptr<i8>, Ptr<Stat>, i32, Ptr<Ftw>) -> i32>,
    a2: i32,
    a3: i32,
) -> i32 {
    libcc2rs::c_nftw(a0, a1, a2, a3)
}
