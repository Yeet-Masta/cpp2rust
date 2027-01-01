// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

#[cfg(target_os = "linux")]
fn f1(a0: i32, va: Box<[VaArg]>) -> i32 {
    libcc2rs::c_prctl(a0, &va)
}

#[cfg(target_os = "linux")]
fn f2(a0: i32, a1: i32, a2: i32, va: Box<[VaArg]>) -> i32 {
    libcc2rs::c_semctl(a0, a1, a2, &va)
}

#[cfg(target_os = "linux")]
fn f3(a0: Ptr<i8>, a1: Ptr<i8>, a2: Ptr<i8>, a3: u64, a4: AnyPtr) -> i32 {
    libcc2rs::c_mount(a0, a1, a2, a3, a4)
}

#[cfg(target_os = "linux")]
fn f4(a0: Ptr<u64>) {
    for (__i, __field) in libcc2rs::allocation_statistics().into_iter().enumerate() {
        a0.offset(__i).write(__field);
    }
}

#[cfg(target_os = "linux")]
fn f5(a0: i32, a1: AnyPtr, a2: AnyPtr) -> i32 {
    libcc2rs::c_utmp(a0, a1, a2)
}

#[cfg(target_os = "linux")]
fn f6(a0: i64, va: Box<[VaArg]>) -> i64 {
    libcc2rs::c_syscall(a0, &va)
}

#[cfg(target_os = "linux")]
fn f7(a0: i32, a1: AnyPtr, a2: i32, a3: i64, a4: i32, a5: u64) -> i32 {
    libcc2rs::c_epoll_pwait(a0, a1, a2, a3, (a4 != 0).then_some(a5))
}

#[cfg(target_os = "linux")]
fn f8(a0: Ptr<AnyPtr>, a1: i32) -> i32 {
    // Rust has no addresses of the callers.
    0
}

#[cfg(target_os = "linux")]
fn f9(a0: Ptr<AnyPtr>, a1: i32) -> Ptr<Ptr<i8>> {
    Ptr::alloc_array(vec![Ptr::<i8>::null(); 1].into_boxed_slice())
}

#[cfg(target_os = "linux")]
fn f10(a0: Ptr<AnyPtr>, a1: i32, a2: i32) {
    // There are none, as above.
    ()
}

#[cfg(target_os = "linux")]
fn f11(a0: Ptr<i8>, a1: i32) -> AnyPtr {
    libcc2rs::c_dlopen(a0)
}

#[cfg(target_os = "linux")]
fn f12(a0: AnyPtr, a1: Ptr<i8>) -> AnyPtr {
    libcc2rs::c_dlsym(a1)
}

#[cfg(target_os = "linux")]
fn f13(a0: AnyPtr) -> i32 {
    0
}

#[cfg(target_os = "linux")]
fn f14() -> Ptr<i8> {
    libcc2rs::c_dlerror()
}

#[cfg(target_os = "linux")]
fn f15(a0: AnyPtr, a1: Ptr<i8>, a2: Ptr<i8>) -> AnyPtr {
    libcc2rs::c_dlsym(a1)
}
