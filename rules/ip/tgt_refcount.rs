// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

fn t1() -> libcc2rs::SockaddrIn {
    Default::default()
}

fn t2() -> libcc2rs::InAddr {
    Default::default()
}

fn t3() -> libcc2rs::SockaddrIn6 {
    Default::default()
}

fn t4() -> libcc2rs::In6Addr {
    Default::default()
}

fn f7(a0: Ptr<In6Addr>) -> Ptr<u8> {
    In6Addr::s6_addr(a0)
}

#[cfg(target_os = "linux")]
fn f8(a0: Ptr<In6Addr>) -> Ptr<u16> {
    a0.reinterpret_cast::<u16>()
}

#[cfg(target_os = "linux")]
fn f9(a0: Ptr<In6Addr>) -> Ptr<u32> {
    a0.reinterpret_cast::<u32>()
}
