// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::{ByteRepr, Ptr, Record, Sockaddr, TriviallyCopyable, ZeroInitialization};
use crate::{
    CopyConstructible, DefaultConstructible, MoveConstructible, Swappable,
    TriviallyDefaultConstructible,
};
use std::ffi::{CStr, CString, c_char};
use std::mem::{offset_of, size_of};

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
#[byte_size(size_of::<::libc::addrinfo>())]
pub struct Addrinfo {
    #[offset(offset_of!(::libc::addrinfo, ai_flags))]
    pub ai_flags: i32,
    #[offset(offset_of!(::libc::addrinfo, ai_family))]
    pub ai_family: i32,
    #[offset(offset_of!(::libc::addrinfo, ai_socktype))]
    pub ai_socktype: i32,
    #[offset(offset_of!(::libc::addrinfo, ai_protocol))]
    pub ai_protocol: i32,
    #[offset(offset_of!(::libc::addrinfo, ai_addrlen))]
    pub ai_addrlen: u32,
    #[offset(offset_of!(::libc::addrinfo, ai_addr))]
    pub ai_addr: Ptr<Sockaddr>,
    #[offset(offset_of!(::libc::addrinfo, ai_canonname))]
    pub ai_canonname: Ptr<i8>,
    #[offset(offset_of!(::libc::addrinfo, ai_next))]
    pub ai_next: Ptr<Addrinfo>,
}

impl ByteRepr for ::libc::addrinfo {}

crate::constructor::impl_trivial_copy_move!(::libc::addrinfo,);

crate::constructor::impl_default_by_zeroed!(::libc::addrinfo,);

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
#[byte_size(size_of::<::libc::hostent>())]
pub struct Hostent {
    #[offset(offset_of!(::libc::hostent, h_name))]
    pub h_name: Ptr<i8>,
    #[offset(offset_of!(::libc::hostent, h_aliases))]
    pub h_aliases: Ptr<Ptr<i8>>,
    #[offset(offset_of!(::libc::hostent, h_addrtype))]
    pub h_addrtype: i32,
    #[offset(offset_of!(::libc::hostent, h_length))]
    pub h_length: i32,
    #[offset(offset_of!(::libc::hostent, h_addr_list))]
    pub h_addr_list: Ptr<Ptr<i8>>,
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
#[byte_size(size_of::<::libc::servent>())]
pub struct Servent {
    #[offset(offset_of!(::libc::servent, s_name))]
    pub s_name: Ptr<i8>,
    #[offset(offset_of!(::libc::servent, s_aliases))]
    pub s_aliases: Ptr<Ptr<i8>>,
    #[offset(offset_of!(::libc::servent, s_port))]
    pub s_port: i32,
    #[offset(offset_of!(::libc::servent, s_proto))]
    pub s_proto: Ptr<i8>,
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
#[byte_size(size_of::<::libc::protoent>())]
pub struct Protoent {
    #[offset(offset_of!(::libc::protoent, p_name))]
    pub p_name: Ptr<i8>,
    #[offset(offset_of!(::libc::protoent, p_aliases))]
    pub p_aliases: Ptr<Ptr<i8>>,
    #[offset(offset_of!(::libc::protoent, p_proto))]
    pub p_proto: i32,
}

// Copies of the strings, or of the addresses of the given size, up to a null
// pointer.
unsafe fn copy_array(array: *mut *mut c_char, size: Option<usize>) -> Ptr<Ptr<i8>> {
    let mut result = Vec::new();
    unsafe {
        let mut next = array;
        while !next.is_null() && !(*next).is_null() {
            result.push(match size {
                Some(size) => {
                    let bytes = std::slice::from_raw_parts((*next).cast::<i8>(), size);
                    Ptr::alloc_array(bytes.into())
                }
                None => copy_string(*next),
            });
            next = next.add(1);
        }
    }
    result.push(Ptr::null());
    Ptr::alloc_array(result.into_boxed_slice())
}

unsafe fn copy_string(string: *const c_char) -> Ptr<i8> {
    if string.is_null() {
        return Ptr::null();
    }
    Ptr::alloc_c_str(unsafe { CStr::from_ptr(string) }.to_bytes())
}

fn c_name(name: Ptr<i8>) -> Option<CString> {
    let name = (!name.is_null()).then(|| name.to_c_u8_bytes())?;
    Some(CString::new(name).expect("no zero is in a C string"))
}

unsafe extern "C" {
    fn gethostbyname(name: *const c_char) -> *mut libc::hostent;
}

pub fn c_gethostbyname(name: Ptr<i8>) -> Ptr<Hostent> {
    let name = c_name(name).expect("ub: the name of a host is null");
    unsafe {
        let host = gethostbyname(name.as_ptr());
        if host.is_null() {
            return Ptr::null();
        }
        let host = &*host;
        Ptr::alloc(Hostent {
            h_name: copy_string(host.h_name),
            h_aliases: copy_array(host.h_aliases, None),
            h_addrtype: host.h_addrtype,
            h_length: host.h_length,
            h_addr_list: copy_array(host.h_addr_list, Some(host.h_length as usize)),
        })
    }
}

unsafe fn copy_service(service: *const libc::servent) -> Ptr<Servent> {
    if service.is_null() {
        return Ptr::null();
    }
    unsafe {
        let service = &*service;
        Ptr::alloc(Servent {
            s_name: copy_string(service.s_name),
            s_aliases: copy_array(service.s_aliases, None),
            s_port: service.s_port,
            s_proto: copy_string(service.s_proto),
        })
    }
}

pub fn c_getservbyname(name: Ptr<i8>, protocol: Ptr<i8>) -> Ptr<Servent> {
    let name = c_name(name).expect("ub: the name of a service is null");
    let protocol = c_name(protocol);
    let protocol = protocol.as_ref().map_or(std::ptr::null(), |p| p.as_ptr());
    unsafe { copy_service(libc::getservbyname(name.as_ptr(), protocol)) }
}

pub fn c_getservbyport(port: i32, protocol: Ptr<i8>) -> Ptr<Servent> {
    let protocol = c_name(protocol);
    let protocol = protocol.as_ref().map_or(std::ptr::null(), |p| p.as_ptr());
    unsafe { copy_service(libc::getservbyport(port, protocol)) }
}

unsafe fn copy_protocol(protocol: *const libc::protoent) -> Ptr<Protoent> {
    if protocol.is_null() {
        return Ptr::null();
    }
    unsafe {
        let protocol = &*protocol;
        Ptr::alloc(Protoent {
            p_name: copy_string(protocol.p_name),
            p_aliases: copy_array(protocol.p_aliases, None),
            p_proto: protocol.p_proto,
        })
    }
}

pub fn c_getprotobyname(name: Ptr<i8>) -> Ptr<Protoent> {
    let name = c_name(name).expect("ub: the name of a protocol is null");
    unsafe { copy_protocol(libc::getprotobyname(name.as_ptr())) }
}

pub fn c_getprotobynumber(number: i32) -> Ptr<Protoent> {
    unsafe { copy_protocol(libc::getprotobynumber(number)) }
}
