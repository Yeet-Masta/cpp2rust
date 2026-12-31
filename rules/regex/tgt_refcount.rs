// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

fn t1() -> Regex {
    <Regex>::zero_init()
}

fn t2() -> Regmatch {
    <Regmatch>::zero_init()
}

fn f1(a0: Ptr<Regex>, a1: Ptr<i8>, a2: i32) -> i32 {
    libcc2rs::c_regcomp(a0, a1, a2)
}

fn f2(a0: Ptr<Regex>, a1: Ptr<i8>, a2: usize, a3: Ptr<Regmatch>, a4: i32) -> i32 {
    libcc2rs::c_regexec(a0, a1, a2, a3, a4)
}

fn f3(a0: i32, a1: Ptr<Regex>, a2: Ptr<i8>, a3: usize) -> usize {
    libcc2rs::c_regerror(a0, a1, a2, a3)
}

fn f4(a0: Ptr<Regex>) {
    libcc2rs::c_regfree(a0)
}
