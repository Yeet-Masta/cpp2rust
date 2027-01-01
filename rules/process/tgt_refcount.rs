// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

fn f1(a0: Ptr<i32>) -> i32 {
    libcc2rs::c_waitpid(-1, a0, 0)
}

fn f2(a0: i32, a1: Ptr<i32>, a2: i32) -> i32 {
    libcc2rs::c_waitpid(a0, a1, a2)
}

fn f3(a0: Ptr<i8>, a1: Ptr<Ptr<i8>>) -> i32 {
    libcc2rs::c_execv(a0, a1, false)
}

fn f4(a0: Ptr<i8>, a1: Ptr<Ptr<i8>>) -> i32 {
    libcc2rs::c_execv(a0, a1, true)
}

fn f5(a0: Ptr<i8>, a1: Ptr<Ptr<i8>>, a2: Ptr<Ptr<i8>>) -> i32 {
    libcc2rs::c_execve(a0, a1, a2, false)
}

fn f6(a0: Ptr<i8>, a1: Ptr<Ptr<i8>>, a2: Ptr<Ptr<i8>>) -> i32 {
    libcc2rs::c_execve(a0, a1, a2, true)
}

fn f7(a0: Ptr<i8>, a1: Ptr<i8>, va: Box<[VaArg]>) -> i32 {
    libcc2rs::c_execl(a0, a1, &va, false, false)
}

fn f8(a0: Ptr<i8>, a1: Ptr<i8>, va: Box<[VaArg]>) -> i32 {
    libcc2rs::c_execl(a0, a1, &va, true, false)
}

fn f9(a0: Ptr<i8>, a1: Ptr<i8>, va: Box<[VaArg]>) -> i32 {
    libcc2rs::c_execl(a0, a1, &va, false, true)
}

fn f10() -> i32 {
    libcc2rs::c_fork()
}

fn f11() -> i32 {
    libcc2rs::c_fork()
}

fn f12(a0: i32, a1: u32, a2: Ptr<i32>, a3: i32) -> i32 {
    let (__fields, __result) =
        libcc2rs::without_foreign_turn(|| libcc2rs::wait_for_child(a0, a1, a3));
    for (__i, __field) in __fields.into_iter().enumerate() {
        a2.offset(__i).write(__field);
    }
    __result
}

fn f13(a0: i32, a1: Ptr<Ptr<i8>>, a2: Ptr<Ptr<i8>>) -> i32 {
    libcc2rs::c_execve(
        libcc2rs::c_string(format!("/proc/self/fd/{}", a0).as_bytes()),
        a1,
        a2,
        false,
    )
}

#[cfg(target_os = "linux")]
fn f14(a0: i32, a1: Ptr<i8>, a2: Ptr<Ptr<i8>>, a3: Ptr<Ptr<i8>>, a4: i32) -> i32 {
    libcc2rs::c_execveat(a0, a1, (a2, a3), a4)
}
