extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static do_bind_0: Value<FnPtr<fn(i32, Ptr<libcc2rs::Sockaddr>, libc::socklen_t) -> i32>> =
        Rc::new(RefCell::new(FnPtr::<
            fn(i32, Ptr<libcc2rs::Sockaddr>, libc::socklen_t) -> i32,
        >::new(bind_pointer_1)));
);
thread_local!(
    pub static do_connect_2: Value<
        FnPtr<fn(i32, Ptr<libcc2rs::Sockaddr>, libc::socklen_t) -> i32>,
    > = Rc::new(RefCell::new(FnPtr::<
        fn(i32, Ptr<libcc2rs::Sockaddr>, libc::socklen_t) -> i32,
    >::new(connect_pointer_3)));
);
thread_local!(
    pub static do_name_4: Value<
        FnPtr<fn(i32, Ptr<libcc2rs::Sockaddr>, Ptr<libc::socklen_t>) -> i32>,
    > = Rc::new(RefCell::new(FnPtr::<
        fn(i32, Ptr<libcc2rs::Sockaddr>, Ptr<libc::socklen_t>) -> i32,
    >::new(getsockname_pointer_5)));
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<libcc2rs::SockaddrUn> = Rc::new(RefCell::new(Default::default()));
    {
        let mut __tmp_0 = { (a.as_pointer()).to_any() };
        (__tmp_0).memset((0) as u8, (110usize));
        ((__tmp_0).clone())
    };
    (*a.borrow_mut()).sun_family = 1_u16;
    {
        let mut __tmp_1 = { array_field_ptr!(a.as_pointer(), sun_path) };
        let mut __s =
            (Ptr::<i8>::from_string_literal(b"/tmp/cpp2rust-pointers.sock")).to_c_u8_bytes();
        __s.push(0);
        (__tmp_1).write_c_bytes(&__s);
        ((__tmp_1).clone())
    };
    match (array_field_ptr!(a.as_pointer(), sun_path))
        .with_c_bytes(|__path| nix::unistd::unlink(__path))
    {
        Ok(()) => 0,
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e as i32);
            -1
        }
    };
    let mut s: i32 = {
        let __family = match (1) {
            ::libc::AF_INET => nix::sys::socket::AddressFamily::Inet,
            ::libc::AF_INET6 => nix::sys::socket::AddressFamily::Inet6,
            ::libc::AF_UNIX => nix::sys::socket::AddressFamily::Unix,
            __d => panic!("socket: unsupported domain {__d}"),
        };
        let __flags = nix::sys::socket::SockFlag::from_bits_truncate((libc::SOCK_STREAM));
        let __ty = match (libc::SOCK_STREAM) & !nix::sys::socket::SockFlag::all().bits() {
            ::libc::SOCK_STREAM => nix::sys::socket::SockType::Stream,
            ::libc::SOCK_DGRAM => nix::sys::socket::SockType::Datagram,
            __t => panic!("socket: unsupported type {__t}"),
        };
        let __proto = match (0) {
            0 => None,
            ::libc::IPPROTO_TCP => Some(nix::sys::socket::SockProtocol::Tcp),
            ::libc::IPPROTO_UDP => Some(nix::sys::socket::SockProtocol::Udp),
            __p => panic!("socket: unsupported protocol {__p}"),
        };
        match nix::sys::socket::socket(__family, __ty, __flags, __proto) {
            Ok(__ofd) => FdRegistry::register(__ofd),
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e as i32);
                -1
            }
        }
    };
    printf!(
        b"%d\n",
        ({
            (*do_bind_0.with(Value::clone).borrow()).call(
                s,
                (a.as_pointer()).reinterpret_cast::<libcc2rs::Sockaddr>(),
                (110usize as libc::socklen_t),
            )
        })
    );
    printf!(
        b"%d\n",
        match nix::sys::socket::Backlog::new((1)) {
            Ok(__b) =>
                match FdRegistry::with_fd((s), |__fd| nix::sys::socket::listen(&__fd, __b)) {
                    Ok(()) => 0,
                    Err(__e) => {
                        libcc2rs::cpp2rust_errno().write(__e as i32);
                        -1
                    }
                },
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e as i32);
                -1
            }
        }
    );
    let mut c: i32 = {
        let __family = match (1) {
            ::libc::AF_INET => nix::sys::socket::AddressFamily::Inet,
            ::libc::AF_INET6 => nix::sys::socket::AddressFamily::Inet6,
            ::libc::AF_UNIX => nix::sys::socket::AddressFamily::Unix,
            __d => panic!("socket: unsupported domain {__d}"),
        };
        let __flags = nix::sys::socket::SockFlag::from_bits_truncate((libc::SOCK_STREAM));
        let __ty = match (libc::SOCK_STREAM) & !nix::sys::socket::SockFlag::all().bits() {
            ::libc::SOCK_STREAM => nix::sys::socket::SockType::Stream,
            ::libc::SOCK_DGRAM => nix::sys::socket::SockType::Datagram,
            __t => panic!("socket: unsupported type {__t}"),
        };
        let __proto = match (0) {
            0 => None,
            ::libc::IPPROTO_TCP => Some(nix::sys::socket::SockProtocol::Tcp),
            ::libc::IPPROTO_UDP => Some(nix::sys::socket::SockProtocol::Udp),
            __p => panic!("socket: unsupported protocol {__p}"),
        };
        match nix::sys::socket::socket(__family, __ty, __flags, __proto) {
            Ok(__ofd) => FdRegistry::register(__ofd),
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e as i32);
                -1
            }
        }
    };
    printf!(
        b"%d\n",
        ({
            (*do_connect_2.with(Value::clone).borrow()).call(
                c,
                (a.as_pointer()).reinterpret_cast::<libcc2rs::Sockaddr>(),
                (110usize as libc::socklen_t),
            )
        })
    );
    let b: Value<libcc2rs::SockaddrUn> = Rc::new(RefCell::new(Default::default()));
    let n: Value<libc::socklen_t> = Rc::new(RefCell::new((110usize as libc::socklen_t)));
    printf!(
        b"%d\n",
        ({
            (*do_name_4.with(Value::clone).borrow()).call(
                s,
                (b.as_pointer()).reinterpret_cast::<libcc2rs::Sockaddr>(),
                (n.as_pointer()),
            )
        })
    );
    printf!(b"%s\n", array_field_ptr!(b.as_pointer(), sun_path));
    FdRegistry::close((c));
    FdRegistry::close((s));
    match (array_field_ptr!(a.as_pointer(), sun_path))
        .with_c_bytes(|__path| nix::unistd::unlink(__path))
    {
        Ok(()) => 0,
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e as i32);
            -1
        }
    };
    return 0;
}
pub fn bind_pointer_1(
    mut arg0: i32,
    mut arg1: Ptr<libcc2rs::Sockaddr>,
    mut arg2: libc::socklen_t,
) -> i32 {
    return match Sockaddr::decode(&((arg1).clone()), (arg2)) {
        Some(__addr) => match nix::sys::socket::bind((arg0), &*__addr) {
            Ok(()) => 0,
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e as i32);
                -1
            }
        },
        None => {
            libcc2rs::cpp2rust_errno().write(::libc::EAFNOSUPPORT);
            -1
        }
    };
}
pub fn connect_pointer_3(
    mut arg0: i32,
    mut arg1: Ptr<libcc2rs::Sockaddr>,
    mut arg2: libc::socklen_t,
) -> i32 {
    return match Sockaddr::decode(&((arg1).clone()), (arg2)) {
        Some(__addr) => match nix::sys::socket::connect((arg0), &*__addr) {
            Ok(()) => 0,
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e as i32);
                -1
            }
        },
        None => {
            libcc2rs::cpp2rust_errno().write(::libc::EAFNOSUPPORT);
            -1
        }
    };
}
pub fn getsockname_pointer_5(
    mut arg0: i32,
    mut arg1: Ptr<libcc2rs::Sockaddr>,
    mut arg2: Ptr<libc::socklen_t>,
) -> i32 {
    return {
        let mut __tmp_2 = { (arg1).clone() };
        match nix::sys::socket::getsockname::<nix::sys::socket::SockaddrStorage>((arg0)) {
            Ok(__ss) => {
                Sockaddr::encode(&__ss, &(__tmp_2), &(arg2));
                0
            }
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e as i32);
                -1
            }
        }
    };
}
pub fn __cpp2rust_init_globals() {
    let _ = do_bind_0.with(|_| ());
    let _ = do_connect_2.with(|_| ());
    let _ = do_name_4.with(|_| ());
}
