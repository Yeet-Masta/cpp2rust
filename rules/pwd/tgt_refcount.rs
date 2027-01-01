// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

fn t1() -> libcc2rs::Passwd {
    Default::default()
}

fn f2(a0: u32, a1: Ptr<Passwd>, a2: Ptr<i8>, a3: usize, a4: Ptr<Ptr<Passwd>>) -> i32 {
    libcc2rs::c_getpwuid_r(a0, a1, a2, a3, a4)
}

fn f1(a0: u32) -> Ptr<Passwd> {
    match nix::unistd::User::from_uid(nix::unistd::Uid::from_raw(a0)) {
        Ok(Some(__u)) => Ptr::alloc(Passwd::from_user(&__u)),
        Ok(None) => Ptr::null(),
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e as i32);
            Ptr::null()
        }
    }
}

fn f3(a0: Ptr<i8>) -> Ptr<Passwd> {
    libcc2rs::c_getpwnam(a0)
}

fn f4(a0: Ptr<i8>, a1: Ptr<Passwd>, a2: Ptr<i8>, a3: usize, a4: Ptr<Ptr<Passwd>>) -> i32 {
    libcc2rs::c_getpwnam_r(a0, a1, a2, a3, a4)
}

fn f5() -> Ptr<Passwd> {
    libcc2rs::c_getpwent()
}

#[cfg(target_os = "linux")]
fn f6(a0: Ptr<Passwd>, a1: Ptr<CFile>) -> i32 {
    libcc2rs::c_putpwent(a0, a1)
}

#[cfg(target_os = "linux")]
fn f7(a0: Ptr<Passwd>, a1: Ptr<i8>, a2: usize, a3: Ptr<Ptr<Passwd>>) -> i32 {
    libcc2rs::c_getpwent_r(a0, a1, a2, a3)
}

#[cfg(target_os = "linux")]
fn f8(a0: Ptr<CFile>) -> Ptr<Passwd> {
    libcc2rs::c_fgetpwent(a0)
}

#[cfg(target_os = "linux")]
fn f9(a0: Ptr<CFile>, a1: Ptr<Passwd>, a2: Ptr<i8>, a3: usize, a4: Ptr<Ptr<Passwd>>) -> i32 {
    libcc2rs::c_fgetpwent_r(a0, a1, a2, a3, a4)
}
