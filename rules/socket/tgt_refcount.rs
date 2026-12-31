// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

fn t1() -> libcc2rs::Sockaddr {
    Default::default()
}

fn t2() -> libcc2rs::SockaddrStorage {
    Default::default()
}

fn t3() -> libcc2rs::SockaddrUn {
    Default::default()
}

fn t5() -> u16 {
    0
}

fn f6(a0: i32, a1: i32, a2: i32) -> i32 {
    libcc2rs::c_socket(a0, a1, a2)
}

fn f16(a0: i32, a1: i32) -> i32 {
    libcc2rs::c_listen(a0, a1)
}

fn f12(a0: i32, a1: Ptr<Sockaddr>, a2: Ptr<u32>) -> i32 {
    libcc2rs::c_getsockname(a0, a1, a2)
}

fn f13(a0: i32, a1: Ptr<Sockaddr>, a2: u32) -> i32 {
    libcc2rs::c_connect(a0, a1, a2)
}

fn f14(a0: i32, a1: Ptr<Sockaddr>, a2: Ptr<u32>) -> i32 {
    libcc2rs::c_getpeername(a0, a1, a2)
}

fn f15(a0: i32, a1: Ptr<Sockaddr>, a2: u32) -> i32 {
    libcc2rs::c_bind(a0, a1, a2)
}

fn f17(a0: i32, a1: AnyPtr, a2: usize, a3: i32, a4: Ptr<Sockaddr>, a5: Ptr<u32>) -> isize {
    libcc2rs::c_recvfrom(a0, a1, a2, a3, a4, a5)
}

fn f18(a0: i32, a1: AnyPtr, a2: usize, a3: i32, a4: Ptr<Sockaddr>, a5: u32) -> isize {
    libcc2rs::c_sendto(a0, a1, a2, a3, a4, a5)
}

fn f9(a0: i32, a1: AnyPtr, a2: usize, a3: i32) -> isize {
    libcc2rs::c_recv(a0, a1, a2, a3)
}

fn f10(a0: i32, a1: AnyPtr, a2: usize, a3: i32) -> isize {
    libcc2rs::c_send(a0, a1, a2, a3)
}

fn f11(a0: i32, a1: i32, a2: i32, a3: Ptr<i32>) -> i32 {
    libcc2rs::c_socketpair(a0, a1, a2, a3)
}

fn f7(a0: i32, a1: i32, a2: i32, a3: AnyPtr, a4: u32) -> i32 {
    libcc2rs::c_setsockopt(a0, a1, a2, a3, a4)
}

fn f8(a0: i32, a1: i32, a2: i32, a3: AnyPtr, a4: Ptr<u32>) -> i32 {
    libcc2rs::c_getsockopt(a0, a1, a2, a3, a4)
}

fn f24(a0: i32, a1: Ptr<Sockaddr>, a2: Ptr<u32>) -> i32 {
    libcc2rs::c_accept(a0, a1, a2)
}

#[cfg(target_os = "linux")]
fn f25(a0: i32, a1: Ptr<Sockaddr>, a2: Ptr<u32>, a3: i32) -> i32 {
    libcc2rs::c_accept4(a0, a1, a2, a3)
}
