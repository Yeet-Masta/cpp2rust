// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

fn t1() -> Group {
    <Group>::zero_init()
}

fn f1(a0: u32) -> Ptr<Group> {
    libcc2rs::c_getgrgid(a0)
}

fn f2(a0: Ptr<i8>) -> Ptr<Group> {
    libcc2rs::c_getgrnam(a0)
}

fn f3(a0: u32, a1: Ptr<Group>, a2: Ptr<i8>, a3: usize, a4: Ptr<Ptr<Group>>) -> i32 {
    libcc2rs::c_getgrgid_r(a0, a1, a2, a3, a4)
}

fn f4(a0: Ptr<i8>, a1: Ptr<Group>, a2: Ptr<i8>, a3: usize, a4: Ptr<Ptr<Group>>) -> i32 {
    libcc2rs::c_getgrnam_r(a0, a1, a2, a3, a4)
}

fn f5() -> Ptr<Group> {
    libcc2rs::c_getgrent()
}
