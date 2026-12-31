// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::{
    AnyPtr, CopyConstructible, DefaultConstructible, MoveConstructible, Swappable,
    TriviallyDefaultConstructible, read_blocking, with_foreign_errno, without_foreign_turn,
    write_blocking,
};
use crate::{ByteRepr, In6Addr, InAddr, Ptr, Record, TriviallyCopyable, ZeroInitialization};

// The fields are at the offsets of the byte representation below.
#[derive(
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    DefaultConstructible,
    TriviallyDefaultConstructible,
    CopyConstructible,
    MoveConstructible,
    Swappable,
    TriviallyCopyable,
)]
#[byte_size(16)]
pub struct Sockaddr {
    #[offset(0)]
    pub sa_family: u16,
    #[offset(2)]
    #[byte_size(14)]
    #[array_len(14)]
    pub sa_data: Box<[i8]>,
}

#[derive(
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    DefaultConstructible,
    TriviallyDefaultConstructible,
    CopyConstructible,
    MoveConstructible,
    Swappable,
    TriviallyCopyable,
)]
#[byte_size(16)]
pub struct SockaddrIn {
    #[offset(0)]
    pub sin_family: u16,
    #[offset(2)]
    pub sin_port: u16,
    #[offset(4)]
    pub sin_addr: InAddr,
    #[offset(8)]
    #[byte_size(8)]
    #[array_len(8)]
    pub sin_zero: Box<[u8]>,
}

#[derive(
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    DefaultConstructible,
    TriviallyDefaultConstructible,
    CopyConstructible,
    MoveConstructible,
    Swappable,
    TriviallyCopyable,
)]
#[byte_size(28)]
pub struct SockaddrIn6 {
    #[offset(0)]
    pub sin6_family: u16,
    #[offset(2)]
    pub sin6_port: u16,
    #[offset(4)]
    pub sin6_flowinfo: u32,
    #[offset(8)]
    pub sin6_addr: In6Addr,
    #[offset(24)]
    pub sin6_scope_id: u32,
}

#[derive(
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    DefaultConstructible,
    TriviallyDefaultConstructible,
    CopyConstructible,
    MoveConstructible,
    Swappable,
    TriviallyCopyable,
)]
#[byte_size(110)]
pub struct SockaddrUn {
    #[offset(0)]
    pub sun_family: u16,
    #[offset(2)]
    #[byte_size(108)]
    #[array_len(108)]
    pub sun_path: Box<[i8]>,
}

#[derive(
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    DefaultConstructible,
    TriviallyDefaultConstructible,
    CopyConstructible,
    MoveConstructible,
    Swappable,
    TriviallyCopyable,
)]
#[byte_size(128)]
pub struct SockaddrStorage {
    #[offset(0)]
    pub ss_family: u16,
    #[offset(2)]
    #[byte_size(126)]
    #[array_len(126)]
    pub __pad: Box<[u8]>,
}

impl SockaddrIn {
    #[allow(clippy::unnecessary_cast)]
    pub fn from_libc(l: &::libc::sockaddr_in) -> Self {
        Self {
            sin_family: l.sin_family as u16,
            sin_port: l.sin_port,
            sin_addr: InAddr {
                s_addr: l.sin_addr.s_addr,
            },
            sin_zero: l
                .sin_zero
                .iter()
                .map(|&b| b as u8)
                .collect::<Vec<u8>>()
                .into_boxed_slice(),
        }
    }

    pub fn from_ipv4(addr: &::std::net::Ipv4Addr, port: u16) -> Self {
        Self {
            sin_family: ::libc::AF_INET as u16,
            sin_port: port.to_be(),
            sin_addr: InAddr {
                s_addr: u32::from(*addr).to_be(),
            },
            ..Self::default()
        }
    }

    #[cfg(target_os = "linux")]
    pub fn to_libc(&self) -> ::libc::sockaddr_in {
        let mut sin_zero = [0u8; 8];
        sin_zero.copy_from_slice(&self.sin_zero);
        ::libc::sockaddr_in {
            sin_family: self.sin_family,
            sin_port: self.sin_port,
            sin_addr: ::libc::in_addr {
                s_addr: self.sin_addr.s_addr,
            },
            sin_zero,
        }
    }

    #[cfg(target_os = "macos")]
    pub fn to_libc(&self) -> ::libc::sockaddr_in {
        let mut sin_zero = [0i8; 8];
        for (dst, src) in sin_zero.iter_mut().zip(self.sin_zero.iter()) {
            *dst = *src as i8;
        }
        ::libc::sockaddr_in {
            sin_len: ::std::mem::size_of::<::libc::sockaddr_in>() as u8,
            sin_family: self.sin_family as u8,
            sin_port: self.sin_port,
            sin_addr: ::libc::in_addr {
                s_addr: self.sin_addr.s_addr,
            },
            sin_zero,
        }
    }
}

impl SockaddrIn6 {
    #[allow(clippy::unnecessary_cast)]
    pub fn from_libc(l: &::libc::sockaddr_in6) -> Self {
        Self {
            sin6_family: l.sin6_family as u16,
            sin6_port: l.sin6_port,
            sin6_flowinfo: l.sin6_flowinfo,
            sin6_addr: In6Addr {
                s6_addr: l.sin6_addr.s6_addr.to_vec().into_boxed_slice(),
            },
            sin6_scope_id: l.sin6_scope_id,
        }
    }

    pub fn from_ipv6(addr: &::std::net::Ipv6Addr, port: u16) -> Self {
        let mut s = Self {
            sin6_family: ::libc::AF_INET6 as u16,
            sin6_port: port.to_be(),
            ..Self::default()
        };
        s.sin6_addr.s6_addr.copy_from_slice(&addr.octets());
        s
    }

    #[cfg(target_os = "linux")]
    pub fn to_libc(&self) -> ::libc::sockaddr_in6 {
        let mut s6_addr = [0u8; 16];
        s6_addr.copy_from_slice(&self.sin6_addr.s6_addr);
        ::libc::sockaddr_in6 {
            sin6_family: self.sin6_family,
            sin6_port: self.sin6_port,
            sin6_flowinfo: self.sin6_flowinfo,
            sin6_addr: ::libc::in6_addr { s6_addr },
            sin6_scope_id: self.sin6_scope_id,
        }
    }

    #[cfg(target_os = "macos")]
    pub fn to_libc(&self) -> ::libc::sockaddr_in6 {
        let mut s6_addr = [0u8; 16];
        s6_addr.copy_from_slice(&self.sin6_addr.s6_addr);
        ::libc::sockaddr_in6 {
            sin6_len: ::std::mem::size_of::<::libc::sockaddr_in6>() as u8,
            sin6_family: self.sin6_family as u8,
            sin6_port: self.sin6_port,
            sin6_flowinfo: self.sin6_flowinfo,
            sin6_addr: ::libc::in6_addr { s6_addr },
            sin6_scope_id: self.sin6_scope_id,
        }
    }
}

impl ByteRepr for ::libc::sockaddr {}
impl ByteRepr for ::libc::sockaddr_in {}
impl ByteRepr for ::libc::sockaddr_in6 {}
impl ByteRepr for ::libc::sockaddr_un {}
impl ByteRepr for ::libc::sockaddr_storage {}

// The bytes of an address for the system. Only macOS has them in another order.
fn swap_family(bytes: &mut [u8], to_system: bool) {
    if cfg!(target_os = "macos") && bytes.len() >= 2 {
        let size = bytes.len() as u8;
        if to_system {
            bytes[1] = bytes[0];
            bytes[0] = size;
        } else {
            bytes[0] = bytes[1];
            bytes[1] = 0;
        }
    }
}

fn address_bytes(address: &Ptr<Sockaddr>, size: u32) -> Vec<u8> {
    if address.is_null() || size == 0 {
        return Vec::new();
    }
    let bytes = address.reinterpret_cast::<u8>();
    let mut bytes = bytes.with_slice(size as usize, <[u8]>::to_vec);
    swap_family(&mut bytes, true);
    bytes
}

/// Calls a function with an address, which may be null.
pub(crate) fn with_address(
    address: Ptr<Sockaddr>,
    size: u32,
    call: impl FnOnce(*const libc::sockaddr, u32) -> i32,
) -> i32 {
    let bytes = address_bytes(&address, size);
    without_foreign_turn(|| call(pointer_to(&bytes), size))
}

fn pointer_to(bytes: &[u8]) -> *const libc::sockaddr {
    if bytes.is_empty() {
        std::ptr::null()
    } else {
        bytes.as_ptr().cast()
    }
}

// The buffer for an address that a function returns, unless it is null.
struct AddressBuffer {
    bytes: Vec<u8>,
    size: u32,
}

impl AddressBuffer {
    fn new(address: &Ptr<Sockaddr>, size: &Ptr<u32>) -> Self {
        let size = if address.is_null() { 0 } else { size.read() };
        AddressBuffer {
            bytes: vec![0; size as usize],
            size,
        }
    }

    fn pointers(&mut self, address: &Ptr<Sockaddr>) -> (*mut libc::sockaddr, *mut u32) {
        if address.is_null() {
            (std::ptr::null_mut(), std::ptr::null_mut())
        } else {
            (self.bytes.as_mut_ptr().cast(), &mut self.size)
        }
    }

    fn write_to(mut self, address: Ptr<Sockaddr>, size: Ptr<u32>) {
        if address.is_null() {
            return;
        }
        let count = self.bytes.len().min(self.size as usize);
        let bytes = &mut self.bytes[..count];
        swap_family(bytes, false);
        if count > 0 {
            let address = address.reinterpret_cast::<u8>();
            address.with_slice_mut(count, |to| to.copy_from_slice(bytes));
        }
        size.write(self.size);
    }
}

/// Calls a function that returns an address.
pub(crate) fn with_new_address(
    address: Ptr<Sockaddr>,
    size: Ptr<u32>,
    call: impl FnOnce(*mut libc::sockaddr, *mut u32) -> i32,
) -> i32 {
    let mut buffer = AddressBuffer::new(&address, &size);
    let (to, to_size) = buffer.pointers(&address);
    let result = without_foreign_turn(|| call(to, to_size));
    if result >= 0 {
        buffer.write_to(address, size);
    }
    result
}

pub fn c_socket(domain: i32, kind: i32, protocol: i32) -> i32 {
    with_foreign_errno(|| unsafe { libc::socket(domain, kind, protocol) })
}

pub fn c_listen(fd: i32, backlog: i32) -> i32 {
    with_foreign_errno(|| unsafe { libc::listen(fd, backlog) })
}

pub fn c_socketpair(domain: i32, kind: i32, protocol: i32, fds: Ptr<i32>) -> i32 {
    let mut pair = [0; 2];
    let result = with_foreign_errno(|| unsafe {
        libc::socketpair(domain, kind, protocol, pair.as_mut_ptr())
    });
    if result == 0 {
        fds.write(pair[0]);
        fds.offset(1).write(pair[1]);
    }
    result
}

pub fn c_connect(fd: i32, address: Ptr<Sockaddr>, size: u32) -> i32 {
    with_address(address, size, |address, size| unsafe {
        libc::connect(fd, address, size)
    })
}

pub fn c_bind(fd: i32, address: Ptr<Sockaddr>, size: u32) -> i32 {
    with_address(address, size, |address, size| unsafe {
        libc::bind(fd, address, size)
    })
}

pub fn c_getsockname(fd: i32, address: Ptr<Sockaddr>, size: Ptr<u32>) -> i32 {
    with_new_address(address, size, |address, size| unsafe {
        libc::getsockname(fd, address, size)
    })
}

pub fn c_getpeername(fd: i32, address: Ptr<Sockaddr>, size: Ptr<u32>) -> i32 {
    with_new_address(address, size, |address, size| unsafe {
        libc::getpeername(fd, address, size)
    })
}

pub fn c_accept(fd: i32, address: Ptr<Sockaddr>, size: Ptr<u32>) -> i32 {
    with_new_address(address, size, |address, size| unsafe {
        libc::accept(fd, address, size)
    })
}

#[cfg(target_os = "linux")]
pub fn c_accept4(fd: i32, address: Ptr<Sockaddr>, size: Ptr<u32>, flags: i32) -> i32 {
    with_new_address(address, size, |address, size| unsafe {
        libc::accept4(fd, address, size, flags)
    })
}

pub fn c_recv(fd: i32, to: AnyPtr, size: usize, flags: i32) -> isize {
    read_blocking(to.reinterpret_cast(), size, |to, size| unsafe {
        libc::recv(fd, to, size, flags)
    })
}

pub fn c_send(fd: i32, from: AnyPtr, size: usize, flags: i32) -> isize {
    write_blocking(from.reinterpret_cast(), size, |from, size| unsafe {
        libc::send(fd, from, size, flags)
    })
}

pub fn c_recvfrom(
    fd: i32,
    to: AnyPtr,
    size: usize,
    flags: i32,
    address: Ptr<Sockaddr>,
    address_size: Ptr<u32>,
) -> isize {
    let mut buffer = AddressBuffer::new(&address, &address_size);
    let (from, from_size) = buffer.pointers(&address);
    let result = read_blocking(to.reinterpret_cast(), size, |to, size| unsafe {
        libc::recvfrom(fd, to, size, flags, from, from_size)
    });
    if result >= 0 {
        buffer.write_to(address, address_size);
    }
    result
}

pub fn c_sendto(
    fd: i32,
    from: AnyPtr,
    size: usize,
    flags: i32,
    address: Ptr<Sockaddr>,
    address_size: u32,
) -> isize {
    let bytes = address_bytes(&address, address_size);
    write_blocking(from.reinterpret_cast(), size, |from, size| unsafe {
        libc::sendto(fd, from, size, flags, pointer_to(&bytes), address_size)
    })
}

pub fn c_setsockopt(fd: i32, level: i32, name: i32, value: AnyPtr, size: u32) -> i32 {
    let mut bytes = Vec::new();
    if !value.is_null() && size > 0 {
        let value = value.reinterpret_cast::<u8>();
        bytes = value.with_slice(size as usize, <[u8]>::to_vec);
    }
    let pointer = if bytes.is_empty() {
        std::ptr::null()
    } else {
        bytes.as_ptr().cast()
    };
    with_foreign_errno(|| unsafe { libc::setsockopt(fd, level, name, pointer, size) })
}

pub fn c_getsockopt(fd: i32, level: i32, name: i32, value: AnyPtr, size: Ptr<u32>) -> i32 {
    let mut found = size.read();
    let mut bytes = vec![0_u8; found as usize];
    let result = with_foreign_errno(|| unsafe {
        libc::getsockopt(fd, level, name, bytes.as_mut_ptr().cast(), &mut found)
    });
    if result == 0 {
        let count = bytes.len().min(found as usize);
        if count > 0 {
            let value = value.reinterpret_cast::<u8>();
            value.with_slice_mut(count, |to| to.copy_from_slice(&bytes[..count]));
        }
        size.write(found);
    }
    result
}

crate::constructor::impl_trivial_copy_move!(
    ::libc::sockaddr,
    ::libc::sockaddr_in,
    ::libc::sockaddr_in6,
    ::libc::sockaddr_un,
    ::libc::sockaddr_storage,
);

crate::constructor::impl_default_by_zeroed!(
    ::libc::sockaddr,
    ::libc::sockaddr_in,
    ::libc::sockaddr_in6,
    ::libc::sockaddr_un,
    ::libc::sockaddr_storage,
);
