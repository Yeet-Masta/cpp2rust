// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::{ByteRepr, Ptr, Record, TriviallyCopyable, ZeroInitialization};
use crate::{
    CopyConstructible, DefaultConstructible, MoveConstructible, Swappable,
    TriviallyDefaultConstructible,
};

#[derive(
    Clone,
    Record,
    ZeroInitialization,
    DefaultConstructible,
    TriviallyDefaultConstructible,
    CopyConstructible,
    MoveConstructible,
    Swappable,
    TriviallyCopyable,
)]
#[byte_size(4)]
pub struct InAddr {
    #[offset(0)]
    pub s_addr: u32,
}

#[derive(
    Clone,
    Record,
    ZeroInitialization,
    DefaultConstructible,
    TriviallyDefaultConstructible,
    CopyConstructible,
    MoveConstructible,
    Swappable,
    TriviallyCopyable,
)]
#[byte_size(16)]
pub struct In6Addr {
    #[offset(0)]
    #[byte_size(16)]
    #[array_len(16)]
    pub s6_addr: Box<[u8]>,
}

impl In6Addr {
    pub fn s6_addr(this: Ptr<Self>) -> Ptr<u8> {
        this.reinterpret_cast()
    }
}

impl ByteRepr for ::libc::in_addr {}
impl ByteRepr for ::libc::in6_addr {}

crate::constructor::impl_trivial_copy_move!(::libc::in_addr, ::libc::in6_addr,);

crate::constructor::impl_default_by_zeroed!(::libc::in_addr, ::libc::in6_addr,);

/// The part of an address that is for the hosts, in the classes of networks.
pub fn host_mask(address: u32) -> u32 {
    match address >> 30 {
        0 | 1 => 0xff_ffff,
        2 => 0xffff,
        _ => 0xff,
    }
}

pub fn c_inet_makeaddr(network: u32, host: u32) -> InAddr {
    let address = if network < 0x80 {
        (network << 24) | (host & 0xff_ffff)
    } else if network < 0x1_0000 {
        (network << 16) | (host & 0xffff)
    } else if network < 0x100_0000 {
        (network << 8) | (host & 0xff)
    } else {
        network | host
    };
    InAddr {
        s_addr: address.to_be(),
    }
}

pub fn in6addr_of(bytes: [u8; 16]) -> In6Addr {
    In6Addr {
        s6_addr: Box::new(bytes),
    }
}

pub const fn unsafe_in6addr_of(bytes: [u8; 16]) -> libc::in6_addr {
    libc::in6_addr { s6_addr: bytes }
}
