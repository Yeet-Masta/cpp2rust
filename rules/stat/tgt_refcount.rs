// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

fn t1() -> libcc2rs::Stat {
    Default::default()
}

fn t2() -> libcc2rs::Statvfs {
    Default::default()
}

fn f1(a0: Ptr<i8>, a1: Ptr<Stat>) -> i32 {
    match a0.with_c_bytes(nix::sys::stat::stat) {
        Ok(__s) => {
            a1.with_mut(|__st| *__st = Stat::from_libc(&__s));
            0
        }
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e as i32);
            -1
        }
    }
}

fn f2(a0: i32, a1: Ptr<Stat>) -> i32 {
    match FdRegistry::with_fd(a0, |__fd| nix::sys::stat::fstat(__fd)) {
        Ok(__s) => {
            a1.with_mut(|__st| *__st = Stat::from_libc(&__s));
            0
        }
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e as i32);
            -1
        }
    }
}

fn f3(a0: Ptr<i8>, a1: ::libc::mode_t) -> i32 {
    match a0.with_c_bytes(|__path| {
        nix::unistd::mkdir(__path, nix::sys::stat::Mode::from_bits_truncate(a1))
    }) {
        Ok(()) => 0,
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e as i32);
            -1
        }
    }
}

fn f4(a0: Ptr<Stat>) -> Ptr<Timespec> {
    field_ptr!(a0, st_atim)
}

fn f5(a0: Ptr<Stat>) -> Ptr<Timespec> {
    field_ptr!(a0, st_mtim)
}

fn f6(a0: Ptr<Stat>) -> Ptr<Timespec> {
    field_ptr!(a0, st_ctim)
}

fn f7(a0: Ptr<i8>, a1: Ptr<Stat>) -> i32 {
    libcc2rs::c_lstat(a0, a1)
}

fn f8(a0: Ptr<i8>, a1: ::libc::mode_t) -> i32 {
    libcc2rs::c_chmod(a0, a1)
}

fn f9(a0: i32, a1: ::libc::mode_t) -> i32 {
    libcc2rs::c_fchmod(a0, a1)
}

fn f10(a0: i32, a1: Ptr<i8>, a2: Ptr<Timespec>, a3: i32) -> i32 {
    libcc2rs::c_utimensat(a0, a1, a2, a3)
}

fn f11(a0: Ptr<i8>, a1: ::libc::mode_t) -> i32 {
    libcc2rs::c_mkfifo(a0, a1)
}

fn f12(a0: ::libc::mode_t) -> ::libc::mode_t {
    nix::sys::stat::umask(nix::sys::stat::Mode::from_bits_retain(a0)).bits()
}

fn f13(a0: Ptr<i8>, a1: Ptr<Statvfs>) -> i32 {
    libcc2rs::c_statvfs(a0, a1)
}

fn f14(a0: i32, a1: Ptr<Statvfs>) -> i32 {
    libcc2rs::c_fstatvfs(a0, a1)
}

fn f15(a0: Ptr<Stat>) -> Ptr<i64> {
    field_ptr!(field_ptr!(a0, st_atim), tv_sec)
}

fn f16(a0: Ptr<Stat>) -> Ptr<i64> {
    field_ptr!(field_ptr!(a0, st_mtim), tv_sec)
}

fn f17(a0: Ptr<Stat>) -> Ptr<i64> {
    field_ptr!(field_ptr!(a0, st_ctim), tv_sec)
}

fn f18(a0: i32, a1: Ptr<i8>, a2: Ptr<Stat>, a3: i32) -> i32 {
    libcc2rs::c_fstatat(a0, a1, a2, a3)
}
