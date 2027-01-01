extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut names: [Ptr<i8>; 8] = [
        Ptr::<i8>::from_string_literal(b"::"),
        Ptr::<i8>::from_string_literal(b"::1"),
        Ptr::<i8>::from_string_literal(b"fe80::1"),
        Ptr::<i8>::from_string_literal(b"fec0::1"),
        Ptr::<i8>::from_string_literal(b"::ffff:1.2.3.4"),
        Ptr::<i8>::from_string_literal(b"::1.2.3.4"),
        Ptr::<i8>::from_string_literal(b"ff02::1"),
        Ptr::<i8>::from_string_literal(b"2001:db8::5"),
    ];
    {
        let mut i: i32 = 0;
        'loop_: while i < 8 {
            'for_body: {
                let a: Value<libcc2rs::In6Addr> = Rc::new(RefCell::new(Default::default()));
                {
                    let mut __tmp_0 = { (names[(i) as usize]).clone() };
                    let mut __tmp_1 = { (a.as_pointer()).to_any() };
                    if (libc::AF_INET6) == libc::AF_INET {
                        match (__tmp_0).with_c_bytes(|__s| {
                            str::from_utf8(__s).ok()?.parse::<std::net::Ipv4Addr>().ok()
                        }) {
                            Some(__ip) => {
                                (__tmp_1)
                                    .reinterpret_cast::<u8>()
                                    .with_slice_mut(4, |__s| __s.copy_from_slice(&__ip.octets()));
                                1
                            }
                            None => 0,
                        }
                    } else if (libc::AF_INET6) == libc::AF_INET6 {
                        match (__tmp_0).with_c_bytes(|__s| {
                            str::from_utf8(__s).ok()?.parse::<std::net::Ipv6Addr>().ok()
                        }) {
                            Some(__ip) => {
                                (__tmp_1)
                                    .reinterpret_cast::<u8>()
                                    .with_slice_mut(16, |__s| __s.copy_from_slice(&__ip.octets()));
                                1
                            }
                            None => 0,
                        }
                    } else {
                        libcc2rs::cpp2rust_errno().write(::libc::EAFNOSUPPORT);
                        -1
                    }
                };
                printf!(
                    b"%d%d%d%d%d%d%d%d ",
                    {
                        let mut __a: Ptr<libcc2rs::In6Addr> =
                            (a.as_pointer()).reinterpret_cast::<libcc2rs::In6Addr>();
                        (((elem!((__a).reinterpret_cast::<u32>(), 0).read()) == 0_u32)
                            && ((elem!((__a).reinterpret_cast::<u32>(), 1).read()) == 0_u32)
                            && ((elem!((__a).reinterpret_cast::<u32>(), 2).read()) == 0_u32)
                            && ((elem!((__a).reinterpret_cast::<u32>(), 3).read()) == 0_u32))
                            as i32
                    },
                    {
                        let mut __a: Ptr<libcc2rs::In6Addr> =
                            (a.as_pointer()).reinterpret_cast::<libcc2rs::In6Addr>();
                        (((elem!((__a).reinterpret_cast::<u32>(), 0).read()) == 0_u32)
                            && ((elem!((__a).reinterpret_cast::<u32>(), 1).read()) == 0_u32)
                            && ((elem!((__a).reinterpret_cast::<u32>(), 2).read()) == 0_u32)
                            && ({ elem!((__a).reinterpret_cast::<u32>(), 3).read() } == {
                                u32::to_be(1_u32)
                            })) as i32
                    },
                    {
                        let mut __a: Ptr<libcc2rs::In6Addr> =
                            (a.as_pointer()).reinterpret_cast::<libcc2rs::In6Addr>();
                        ({
                            ({ elem!((__a).reinterpret_cast::<u32>(), 0).read() } & {
                                u32::to_be(4290772992_u32)
                            })
                        } == { u32::to_be(4269801472_u32) }) as i32
                    },
                    {
                        let mut __a: Ptr<libcc2rs::In6Addr> =
                            (a.as_pointer()).reinterpret_cast::<libcc2rs::In6Addr>();
                        ({
                            ({ elem!((__a).reinterpret_cast::<u32>(), 0).read() } & {
                                u32::to_be(4290772992_u32)
                            })
                        } == { u32::to_be(4273995776_u32) }) as i32
                    },
                    {
                        let mut __a: Ptr<libcc2rs::In6Addr> =
                            (a.as_pointer()).reinterpret_cast::<libcc2rs::In6Addr>();
                        (((elem!((__a).reinterpret_cast::<u32>(), 0).read()) == 0_u32)
                            && ((elem!((__a).reinterpret_cast::<u32>(), 1).read()) == 0_u32)
                            && ({ elem!((__a).reinterpret_cast::<u32>(), 2).read() } == {
                                u32::to_be(65535_u32)
                            })) as i32
                    },
                    {
                        let mut __a: Ptr<libcc2rs::In6Addr> =
                            (a.as_pointer()).reinterpret_cast::<libcc2rs::In6Addr>();
                        (((elem!((__a).reinterpret_cast::<u32>(), 0).read()) == 0_u32)
                            && ((elem!((__a).reinterpret_cast::<u32>(), 1).read()) == 0_u32)
                            && ((elem!((__a).reinterpret_cast::<u32>(), 2).read()) == 0_u32)
                            && (u32::from_be(elem!((__a).reinterpret_cast::<u32>(), 3).read())
                                > 1_u32)) as i32
                    },
                    (((elem!((a.as_pointer()).reinterpret_cast::<u8>(), 0).read()) as i32) == 255)
                        as i32,
                    ((((elem!((a.as_pointer()).reinterpret_cast::<u8>(), 0).read()) as i32) == 255)
                        && ((((elem!((a.as_pointer()).reinterpret_cast::<u8>(), 1).read())
                            as i32)
                            & 15)
                            == 2)) as i32
                );
                printf!(
                    b"%x %x %x %d\n",
                    (u16::from_be(elem!((a.as_pointer()).reinterpret_cast::<u16>(), 0).read()))
                        as i32,
                    u32::from_be(elem!((a.as_pointer()).reinterpret_cast::<u32>(), 3).read()),
                    (elem!(In6Addr::s6_addr(a.as_pointer()), 15).read()) as i32,
                    {
                        let mut __a: Ptr<libcc2rs::In6Addr> =
                            (a.as_pointer()).reinterpret_cast::<libcc2rs::In6Addr>();
                        let mut __b: Ptr<libcc2rs::In6Addr> =
                            (libcc2rs::c_in6addr(true)).reinterpret_cast::<libcc2rs::In6Addr>();
                        (({ elem!((__a).reinterpret_cast::<u32>(), 0).read() } == {
                            elem!((__b).reinterpret_cast::<u32>(), 0).read()
                        }) && ({ elem!((__a).reinterpret_cast::<u32>(), 1).read() } == {
                            elem!((__b).reinterpret_cast::<u32>(), 1).read()
                        }) && ({ elem!((__a).reinterpret_cast::<u32>(), 2).read() } == {
                            elem!((__b).reinterpret_cast::<u32>(), 2).read()
                        }) && ({ elem!((__a).reinterpret_cast::<u32>(), 3).read() } == {
                            elem!((__b).reinterpret_cast::<u32>(), 3).read()
                        })) as i32
                    }
                );
            }
            i.prefix_inc();
        }
    }
    let a: Value<libcc2rs::In6Addr> = Rc::new(RefCell::new(libcc2rs::in6addr_of([
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1,
    ])));
    let b: Value<libcc2rs::In6Addr> = Rc::new(RefCell::new(
        (*libcc2rs::c_in6addr(false).upgrade().deref()).clone(),
    ));
    let __rhs = u32::to_be(536939960_u32);
    elem!((a.as_pointer()).reinterpret_cast::<u32>(), 0).write(__rhs);
    let __rhs = u16::to_be(7_u16);
    elem!((a.as_pointer()).reinterpret_cast::<u16>(), 2).write(__rhs);
    let text: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..46).map(|_| 0_i8).collect::<Box<[i8]>>()));
    {
        let mut __bytes = ({
            let mut __tmp_2 = { (a.as_pointer()).to_any() };
            let mut __tmp_3 = { text.decay() };
            let __text = if (libc::AF_INET6) == libc::AF_INET {
                let __b: [u8; 4] = (__tmp_2)
                    .reinterpret_cast::<u8>()
                    .with_slice(4, |__s| __s.try_into().unwrap());
                Some(std::net::Ipv4Addr::from(__b).to_string())
            } else if (libc::AF_INET6) == libc::AF_INET6 {
                let __b: [u8; 16] = (__tmp_2)
                    .reinterpret_cast::<u8>()
                    .with_slice(16, |__s| __s.try_into().unwrap());
                Some(std::net::Ipv6Addr::from(__b).to_string())
            } else {
                None
            };
            match __text {
                Some(__s)
                    if (__s.len() as u32)
                        < (::std::mem::size_of::<[i8; 46]>() as libc::socklen_t) =>
                {
                    let __n = __s.len();
                    (__tmp_3).write_c_bytes(__s.as_bytes());
                    elem!(__tmp_3, __n).write(0);
                    (__tmp_3).clone()
                }
                Some(_) => {
                    libcc2rs::cpp2rust_errno().write(::libc::ENOSPC);
                    Ptr::null()
                }
                None => {
                    libcc2rs::cpp2rust_errno().write(::libc::EAFNOSUPPORT);
                    Ptr::null()
                }
            }
        })
        .to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
    {
        let mut __bytes = ({
            let mut __tmp_4 = { (b.as_pointer()).to_any() };
            let mut __tmp_5 = { text.decay() };
            let __text = if (libc::AF_INET6) == libc::AF_INET {
                let __b: [u8; 4] = (__tmp_4)
                    .reinterpret_cast::<u8>()
                    .with_slice(4, |__s| __s.try_into().unwrap());
                Some(std::net::Ipv4Addr::from(__b).to_string())
            } else if (libc::AF_INET6) == libc::AF_INET6 {
                let __b: [u8; 16] = (__tmp_4)
                    .reinterpret_cast::<u8>()
                    .with_slice(16, |__s| __s.try_into().unwrap());
                Some(std::net::Ipv6Addr::from(__b).to_string())
            } else {
                None
            };
            match __text {
                Some(__s)
                    if (__s.len() as u32)
                        < (::std::mem::size_of::<[i8; 46]>() as libc::socklen_t) =>
                {
                    let __n = __s.len();
                    (__tmp_5).write_c_bytes(__s.as_bytes());
                    elem!(__tmp_5, __n).write(0);
                    (__tmp_5).clone()
                }
                Some(_) => {
                    libcc2rs::cpp2rust_errno().write(::libc::ENOSPC);
                    Ptr::null()
                }
                None => {
                    libcc2rs::cpp2rust_errno().write(::libc::EAFNOSUPPORT);
                    Ptr::null()
                }
            }
        })
        .to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
    let s: Value<libcc2rs::SockaddrIn6> = Rc::new(RefCell::new(Default::default()));
    (*s.borrow_mut()).sin6_addr = { (*libcc2rs::c_in6addr(false).upgrade().deref()).clone() };
    printf!(
        b"%d\n",
        ((field_ptr!(s.as_pointer(), sin6_addr)).to_any())
            .memcmp(&((libcc2rs::c_in6addr(false)).to_any()), 16_usize)
    );
    0
}
pub fn __cpp2rust_init_globals() {}
