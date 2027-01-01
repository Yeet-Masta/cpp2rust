// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

fn t1() -> libcc2rs::Addrinfo {
    Default::default()
}

fn f1(a0: Ptr<i8>, a1: Ptr<i8>, a2: Ptr<Addrinfo>, a3: Ptr<Ptr<Addrinfo>>) -> i32 {
    let __family = if a2.is_null() {
        ::libc::AF_UNSPEC
    } else {
        a2.with(|__h| __h.ai_family)
    };
    let __socktype = if a2.is_null() {
        0
    } else {
        a2.with(|__h| __h.ai_socktype)
    };
    let __protocol = if a2.is_null() {
        0
    } else {
        a2.with(|__h| __h.ai_protocol)
    };
    let __port: u16 = if a1.is_null() {
        0
    } else {
        a1.with_c_bytes(|__s| str::from_utf8(__s).ok()?.parse().ok())
            .unwrap_or(0)
    };
    let mut __addrs: Vec<::std::net::IpAddr> = Vec::new();
    if a0.is_null() {
        if __family == ::libc::AF_INET6 {
            __addrs.push(::std::net::IpAddr::V6(::std::net::Ipv6Addr::UNSPECIFIED));
        } else {
            __addrs.push(::std::net::IpAddr::V4(::std::net::Ipv4Addr::UNSPECIFIED));
        }
    } else {
        // A host name that is not UTF-8 is not found, as the resolver takes a
        // str.
        match a0.with_c_bytes(|__s| str::from_utf8(__s).map(str::to_owned)) {
            Ok(__host) => match __host.parse::<::std::net::IpAddr>() {
                Ok(__ip) => __addrs.push(__ip),
                Err(_) => {
                    use ::std::net::ToSocketAddrs;
                    match (__host.as_str(), __port).to_socket_addrs() {
                        Ok(__it) => {
                            for __sa in __it {
                                __addrs.push(__sa.ip());
                            }
                        }
                        Err(_) => {}
                    }
                }
            },
            Err(_) => {}
        }
    }
    __addrs.retain(|__ip| match __family {
        ::libc::AF_INET => __ip.is_ipv4(),
        ::libc::AF_INET6 => __ip.is_ipv6(),
        _ => true,
    });
    if __addrs.is_empty() {
        ::libc::EAI_NONAME
    } else {
        let mut __next = Ptr::<Addrinfo>::null();
        for __ip in __addrs.iter().rev() {
            let mut __ai = Addrinfo::default();
            __ai.ai_socktype = __socktype;
            __ai.ai_protocol = __protocol;
            let __storage = Ptr::alloc(SockaddrStorage::default());
            match __ip {
                ::std::net::IpAddr::V4(__v4) => {
                    __ai.ai_family = ::libc::AF_INET;
                    __ai.ai_addrlen = ::std::mem::size_of::<::libc::sockaddr_in>() as u32;
                    __storage
                        .reinterpret_cast::<SockaddrIn>()
                        .write(SockaddrIn::from_ipv4(__v4, __port));
                }
                ::std::net::IpAddr::V6(__v6) => {
                    __ai.ai_family = ::libc::AF_INET6;
                    __ai.ai_addrlen = ::std::mem::size_of::<::libc::sockaddr_in6>() as u32;
                    __storage
                        .reinterpret_cast::<SockaddrIn6>()
                        .write(SockaddrIn6::from_ipv6(__v6, __port));
                }
            }
            __ai.ai_addr = __storage.reinterpret_cast::<Sockaddr>();
            __ai.ai_next = __next;
            __next = Ptr::alloc(__ai);
        }
        a3.write(__next);
        0
    }
}

fn f2(a0: Ptr<Addrinfo>) {
    let mut __cur = a0;
    while !__cur.is_null() {
        let __next = __cur.with(|__ai| {
            if !__ai.ai_addr.is_null() {
                __ai.ai_addr.delete();
            }
            __ai.ai_next.clone()
        });
        __cur.delete();
        __cur = __next;
    }
}

fn t2() -> Hostent {
    <Hostent>::zero_init()
}

fn t3() -> Servent {
    <Servent>::zero_init()
}

fn t4() -> Protoent {
    <Protoent>::zero_init()
}

fn f3(a0: Ptr<i8>) -> Ptr<Hostent> {
    libcc2rs::c_gethostbyname(a0)
}

fn f4(a0: Ptr<i8>, a1: Ptr<i8>) -> Ptr<Servent> {
    libcc2rs::c_getservbyname(a0, a1)
}

fn f5(a0: i32, a1: Ptr<i8>) -> Ptr<Servent> {
    libcc2rs::c_getservbyport(a0, a1)
}

fn f6(a0: Ptr<i8>) -> Ptr<Protoent> {
    libcc2rs::c_getprotobyname(a0)
}

fn f7(a0: i32) -> Ptr<Protoent> {
    libcc2rs::c_getprotobynumber(a0)
}

fn f8(a0: AnyPtr, a1: u32, a2: i32) -> Ptr<Hostent> {
    libcc2rs::c_gethostbyaddr(a0, a1, a2)
}

fn f9(a0: Ptr<i8>, a1: i32) -> Ptr<Hostent> {
    libcc2rs::c_gethostbyname2(a0, a1)
}

fn f10() -> Ptr<Hostent> {
    libcc2rs::c_gethostent()
}

fn f11() -> Ptr<Servent> {
    libcc2rs::c_getservent()
}

fn f12() -> Ptr<Protoent> {
    libcc2rs::c_getprotoent()
}

fn t5() -> Netent {
    <Netent>::zero_init()
}

fn f13(a0: Ptr<i8>) -> Ptr<Netent> {
    libcc2rs::c_getnetbyname(a0)
}

fn f14(a0: u32, a1: i32) -> Ptr<Netent> {
    libcc2rs::c_getnetbyaddr(a0, a1)
}

fn f15() -> Ptr<Netent> {
    libcc2rs::c_getnetent()
}

#[cfg(target_os = "linux")]
fn t6() -> Rpcent {
    <Rpcent>::zero_init()
}

#[cfg(target_os = "linux")]
fn f16(a0: Ptr<i8>) -> Ptr<Rpcent> {
    libcc2rs::c_getrpcbyname(a0)
}

#[cfg(target_os = "linux")]
fn f17(a0: i32) -> Ptr<Rpcent> {
    libcc2rs::c_getrpcbynumber(a0)
}

#[cfg(target_os = "linux")]
fn f18() -> Ptr<Rpcent> {
    libcc2rs::c_getrpcent()
}

#[cfg(target_os = "linux")]
fn f19(
    a0: Ptr<i8>,
    a1: Ptr<Hostent>,
    a2: Ptr<i8>,
    a3: usize,
    a4: Ptr<Ptr<Hostent>>,
    a5: Ptr<i32>,
) -> i32 {
    let __entry = libcc2rs::c_gethostbyname(a0);
    a5.write(libcc2rs::h_errno());
    libcc2rs::copy_entry(__entry, a1, a4, false)
}

#[cfg(target_os = "linux")]
fn f20(
    a0: Ptr<i8>,
    a1: i32,
    a2: Ptr<Hostent>,
    a3: Ptr<i8>,
    a4: usize,
    a5: Ptr<Ptr<Hostent>>,
    a6: Ptr<i32>,
) -> i32 {
    let __entry = libcc2rs::c_gethostbyname2(a0, a1);
    a6.write(libcc2rs::h_errno());
    libcc2rs::copy_entry(__entry, a2, a5, false)
}

#[cfg(target_os = "linux")]
fn f21(
    a0: AnyPtr,
    a1: u32,
    a2: i32,
    a3: Ptr<Hostent>,
    a4: Ptr<i8>,
    a5: usize,
    a6: Ptr<Ptr<Hostent>>,
    a7: Ptr<i32>,
) -> i32 {
    let __entry = libcc2rs::c_gethostbyaddr(a0, a1, a2);
    a7.write(libcc2rs::h_errno());
    libcc2rs::copy_entry(__entry, a3, a6, false)
}

#[cfg(target_os = "linux")]
fn f22(a0: Ptr<Hostent>, a1: Ptr<i8>, a2: usize, a3: Ptr<Ptr<Hostent>>, a4: Ptr<i32>) -> i32 {
    let __entry = libcc2rs::c_gethostent();
    a4.write(libcc2rs::h_errno());
    libcc2rs::copy_entry(__entry, a0, a3, true)
}

#[cfg(target_os = "linux")]
fn f23(
    a0: Ptr<i8>,
    a1: Ptr<i8>,
    a2: Ptr<Servent>,
    a3: Ptr<i8>,
    a4: usize,
    a5: Ptr<Ptr<Servent>>,
) -> i32 {
    let __entry = libcc2rs::c_getservbyname(a0, a1);
    libcc2rs::copy_entry(__entry, a2, a5, false)
}

#[cfg(target_os = "linux")]
fn f24(
    a0: i32,
    a1: Ptr<i8>,
    a2: Ptr<Servent>,
    a3: Ptr<i8>,
    a4: usize,
    a5: Ptr<Ptr<Servent>>,
) -> i32 {
    let __entry = libcc2rs::c_getservbyport(a0, a1);
    libcc2rs::copy_entry(__entry, a2, a5, false)
}

#[cfg(target_os = "linux")]
fn f25(a0: Ptr<Servent>, a1: Ptr<i8>, a2: usize, a3: Ptr<Ptr<Servent>>) -> i32 {
    let __entry = libcc2rs::c_getservent();
    libcc2rs::copy_entry(__entry, a0, a3, true)
}

#[cfg(target_os = "linux")]
fn f26(a0: Ptr<i8>, a1: Ptr<Protoent>, a2: Ptr<i8>, a3: usize, a4: Ptr<Ptr<Protoent>>) -> i32 {
    let __entry = libcc2rs::c_getprotobyname(a0);
    libcc2rs::copy_entry(__entry, a1, a4, false)
}

#[cfg(target_os = "linux")]
fn f27(a0: i32, a1: Ptr<Protoent>, a2: Ptr<i8>, a3: usize, a4: Ptr<Ptr<Protoent>>) -> i32 {
    let __entry = libcc2rs::c_getprotobynumber(a0);
    libcc2rs::copy_entry(__entry, a1, a4, false)
}

#[cfg(target_os = "linux")]
fn f28(a0: Ptr<Protoent>, a1: Ptr<i8>, a2: usize, a3: Ptr<Ptr<Protoent>>) -> i32 {
    let __entry = libcc2rs::c_getprotoent();
    libcc2rs::copy_entry(__entry, a0, a3, true)
}

#[cfg(target_os = "linux")]
fn f29(
    a0: Ptr<i8>,
    a1: Ptr<Netent>,
    a2: Ptr<i8>,
    a3: usize,
    a4: Ptr<Ptr<Netent>>,
    a5: Ptr<i32>,
) -> i32 {
    let __entry = libcc2rs::c_getnetbyname(a0);
    a5.write(libcc2rs::h_errno());
    libcc2rs::copy_entry(__entry, a1, a4, false)
}

#[cfg(target_os = "linux")]
fn f30(
    a0: u32,
    a1: i32,
    a2: Ptr<Netent>,
    a3: Ptr<i8>,
    a4: usize,
    a5: Ptr<Ptr<Netent>>,
    a6: Ptr<i32>,
) -> i32 {
    let __entry = libcc2rs::c_getnetbyaddr(a0, a1);
    a6.write(libcc2rs::h_errno());
    libcc2rs::copy_entry(__entry, a2, a5, false)
}

#[cfg(target_os = "linux")]
fn f31(a0: Ptr<Netent>, a1: Ptr<i8>, a2: usize, a3: Ptr<Ptr<Netent>>, a4: Ptr<i32>) -> i32 {
    let __entry = libcc2rs::c_getnetent();
    a4.write(libcc2rs::h_errno());
    libcc2rs::copy_entry(__entry, a0, a3, true)
}

#[cfg(target_os = "linux")]
fn f32(a0: Ptr<i8>, a1: Ptr<Rpcent>, a2: Ptr<i8>, a3: usize, a4: Ptr<Ptr<Rpcent>>) -> i32 {
    let __entry = libcc2rs::c_getrpcbyname(a0);
    libcc2rs::copy_entry(__entry, a1, a4, false)
}

#[cfg(target_os = "linux")]
fn f33(a0: i32, a1: Ptr<Rpcent>, a2: Ptr<i8>, a3: usize, a4: Ptr<Ptr<Rpcent>>) -> i32 {
    let __entry = libcc2rs::c_getrpcbynumber(a0);
    libcc2rs::copy_entry(__entry, a1, a4, false)
}

#[cfg(target_os = "linux")]
fn f34(a0: Ptr<Rpcent>, a1: Ptr<i8>, a2: usize, a3: Ptr<Ptr<Rpcent>>) -> i32 {
    let __entry = libcc2rs::c_getrpcent();
    libcc2rs::copy_entry(__entry, a0, a3, true)
}
