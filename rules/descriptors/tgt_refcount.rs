// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

fn f1(a0: Ptr<i8>, a1: u32) -> i32 {
    libcc2rs::c_openat(
        ::libc::AT_FDCWD,
        a0,
        ::libc::O_CREAT | ::libc::O_WRONLY | ::libc::O_TRUNC,
        &[VaArg::from(a1 as i32)],
    )
}

fn f2(a0: i32, a1: Ptr<i8>, a2: i32, va: Box<[VaArg]>) -> i32 {
    libcc2rs::c_openat(a0, a1, a2, &va)
}

fn f3(a0: Ptr<i32>, a1: i32) -> i32 {
    libcc2rs::c_pipe2(a0, a1)
}

fn f4(a0: i32, a1: i32, a2: i32) -> i32 {
    libcc2rs::c_dup3(a0, a1, a2)
}

fn f5(a0: i32) -> i32 {
    libcc2rs::c_posix_openpt(a0)
}

#[cfg(target_os = "linux")]
fn f6(a0: i32) -> i32 {
    libcc2rs::c_epoll_create(a0)
}

#[cfg(target_os = "linux")]
fn f7(a0: i32) -> i32 {
    libcc2rs::c_epoll_create1(a0)
}

#[cfg(target_os = "linux")]
fn f8(a0: i32, a1: i32) -> i32 {
    libcc2rs::c_timerfd_create(a0, a1)
}

#[cfg(target_os = "linux")]
fn f9() -> i32 {
    libcc2rs::c_inotify_init()
}

#[cfg(target_os = "linux")]
fn f10(a0: i32) -> i32 {
    libcc2rs::c_inotify_init1(a0)
}

#[cfg(target_os = "linux")]
fn f11(a0: Ptr<i8>, a1: u32) -> i32 {
    libcc2rs::c_memfd_create(a0, a1)
}

#[cfg(target_os = "linux")]
fn f12(a0: i32, a1: u64, a2: i32) -> i32 {
    libcc2rs::with_foreign_errno(|| libcc2rs::new_signalfd(a0, a1, a2))
}
