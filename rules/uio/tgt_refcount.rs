// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

fn t1() -> libcc2rs::Iovec {
    Default::default()
}

fn f1(a0: i32, a1: Ptr<Iovec>, a2: i32) -> isize {
    libcc2rs::c_readv(a0, a1, a2)
}

fn f2(a0: i32, a1: Ptr<Iovec>, a2: i32) -> isize {
    libcc2rs::c_writev(a0, a1, a2)
}

fn f3(a0: i32, a1: AnyPtr, a2: usize, a3: i64) -> isize {
    libcc2rs::c_pread(a0, a1, a2, a3)
}

fn f4(a0: i32, a1: AnyPtr, a2: usize, a3: i64) -> isize {
    libcc2rs::c_pwrite(a0, a1, a2, a3)
}

fn f5(a0: i32, a1: Ptr<Iovec>, a2: i32, a3: i64) -> isize {
    libcc2rs::c_preadv(a0, a1, a2, a3)
}

fn f6(a0: i32, a1: Ptr<Iovec>, a2: i32, a3: i64) -> isize {
    libcc2rs::c_pwritev(a0, a1, a2, a3)
}
