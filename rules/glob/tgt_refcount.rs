// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

fn t1() -> Glob {
    <Glob>::zero_init()
}

fn f1(a0: Ptr<i8>, a1: i32, a2: FnPtr<fn(Ptr<i8>, i32) -> i32>, a3: Ptr<Glob>) -> i32 {
    libcc2rs::c_glob(a0, a1, a2, a3)
}

fn f2(a0: Ptr<Glob>) {
    libcc2rs::c_globfree(a0)
}
