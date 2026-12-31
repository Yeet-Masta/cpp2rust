// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

fn t1() -> libcc2rs::GetoptOption {
    Default::default()
}

fn f1(a0: i32, a1: Ptr<Ptr<i8>>, a2: Ptr<i8>) -> i32 {
    libcc2rs::c_getopt(a0, a1, a2, Ptr::null(), Ptr::null(), false)
}

fn f2(a0: i32, a1: Ptr<Ptr<i8>>, a2: Ptr<i8>, a3: Ptr<GetoptOption>, a4: Ptr<i32>) -> i32 {
    libcc2rs::c_getopt(a0, a1, a2, a3, a4, false)
}

fn f3(a0: i32, a1: Ptr<Ptr<i8>>, a2: Ptr<i8>, a3: Ptr<GetoptOption>, a4: Ptr<i32>) -> i32 {
    libcc2rs::c_getopt(a0, a1, a2, a3, a4, true)
}

fn f4() -> Ptr<Ptr<i8>> {
    libcc2rs::c_optarg()
}

fn f5() -> Ptr<i32> {
    libcc2rs::c_optind()
}

fn f6() -> Ptr<i32> {
    libcc2rs::c_opterr()
}

fn f7() -> Ptr<i32> {
    libcc2rs::c_optopt()
}
