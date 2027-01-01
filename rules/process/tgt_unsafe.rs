// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

unsafe extern "C" {
    fn f1(a0: *mut i32) -> i32;
    fn f2(a0: i32, a1: *mut i32, a2: i32) -> i32;
}

unsafe fn f3(a0: *const libc::c_char, a1: *const *mut libc::c_char) -> i32 {
    libc::execv(a0, a1.cast())
}

unsafe fn f4(a0: *const libc::c_char, a1: *const *mut libc::c_char) -> i32 {
    libc::execvp(a0, a1.cast())
}

unsafe fn f5(
    a0: *const libc::c_char,
    a1: *const *mut libc::c_char,
    a2: *const *mut libc::c_char,
) -> i32 {
    libc::execve(a0, a1.cast(), a2.cast())
}

unsafe fn f6(
    a0: *const libc::c_char,
    a1: *const *mut libc::c_char,
    a2: *const *mut libc::c_char,
) -> i32 {
    libc::execvpe(a0, a1.cast(), a2.cast())
}

unsafe fn f7(a0: *const libc::c_char, a1: *const libc::c_char, va: Box<[VaArg]>) -> i32 {
    libcc2rs::unsafe_exec::execl(a0, a1, &va, false, false)
}

unsafe fn f8(a0: *const libc::c_char, a1: *const libc::c_char, va: Box<[VaArg]>) -> i32 {
    libcc2rs::unsafe_exec::execl(a0, a1, &va, true, false)
}

unsafe fn f9(a0: *const libc::c_char, a1: *const libc::c_char, va: Box<[VaArg]>) -> i32 {
    libcc2rs::unsafe_exec::execl(a0, a1, &va, false, true)
}

unsafe fn f10() -> i32 {
    libc::fork()
}

unsafe fn f12(a0: i32, a1: u32, a2: *mut i32, a3: i32) -> i32 {
    let (__fields, __result) = libcc2rs::wait_for_child(a0, a1, a3);
    a2.cast::<[i32; 5]>().write(__fields);
    __result
}

#[cfg(target_os = "linux")]
unsafe fn f14(
    a0: i32,
    a1: *const libc::c_char,
    a2: *const *mut libc::c_char,
    a3: *const *mut libc::c_char,
    a4: i32,
) -> i32 {
    libc::syscall(libc::SYS_execveat, a0, a1, a2, a3, a4) as i32
}
