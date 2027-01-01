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

fn f7(
    a0: i32,
    a1: AnyPtr,
    a2: u32,
    a3: Ptr<Iovec>,
    a4: usize,
    a5: AnyPtr,
    a6: usize,
    a7: i32,
) -> isize {
    libcc2rs::c_sendmsg(a0, (a1, a2), (a3, a4), (a5, a6), a7)
}

fn f8(
    a0: i32,
    a1: AnyPtr,
    a2: Ptr<u32>,
    a3: Ptr<Iovec>,
    a4: usize,
    a5: AnyPtr,
    a6: Ptr<usize>,
    a7: Ptr<i32>,
) -> isize {
    libcc2rs::c_recvmsg(a0, (a1, a2), (a3, a4), (a5, a6), a7)
}

#[cfg(target_os = "linux")]
fn f9(a0: i32, a1: Ptr<Iovec>, a2: usize, a3: u32) -> isize {
    libcc2rs::c_vmsplice(a0, a1, a2, a3)
}

#[cfg(target_os = "linux")]
fn f10(a0: i32, a1: Ptr<Iovec>, a2: i32, a3: i64, a4: i32) -> isize {
    libcc2rs::c_preadv2(a0, a1, a2, a3, a4)
}

#[cfg(target_os = "linux")]
fn f11(a0: i32, a1: Ptr<Iovec>, a2: i32, a3: i64, a4: i32) -> isize {
    libcc2rs::c_pwritev2(a0, a1, a2, a3, a4)
}
