extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(56)]
pub struct msghdr {
    #[offset(0)]
    #[byte_size(8)]
    pub msg_name: AnyPtr,
    #[offset(8)]
    pub msg_namelen: libc::socklen_t,
    #[offset(16)]
    #[byte_size(8)]
    pub msg_iov: Ptr<libcc2rs::Iovec>,
    #[offset(24)]
    pub msg_iovlen: usize,
    #[offset(32)]
    #[byte_size(8)]
    pub msg_control: AnyPtr,
    #[offset(40)]
    pub msg_controllen: usize,
    #[offset(48)]
    pub msg_flags: i32,
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct cmsghdr {
    #[offset(0)]
    pub cmsg_len: usize,
    #[offset(8)]
    pub cmsg_level: i32,
    #[offset(12)]
    pub cmsg_type: i32,
    #[offset(16)]
    #[byte_size(0)]
    #[array_len(0)]
    pub __cmsg_data: Box<[u8]>,
}
pub fn check_name_0(mut addr: Ptr<libcc2rs::Sockaddr>, mut expected: libc::socklen_t) {
    let mut receiver: i32 = libcc2rs::c_socket(
        (addr.with(|__s| __s.sa_family) as i32),
        (libc::SOCK_DGRAM),
        (0),
    );
    let mut sender: i32 = libcc2rs::c_socket(
        (addr.with(|__s| __s.sa_family) as i32),
        (libc::SOCK_DGRAM),
        (0),
    );
    assert!((receiver >= 0));
    assert!((sender >= 0));
    let local: Value<libcc2rs::SockaddrStorage> = Rc::new(RefCell::new(Default::default()));
    let len: Value<libc::socklen_t> = Rc::new(RefCell::new((128usize as libc::socklen_t)));
    assert!(
        (libcc2rs::c_getsockname(
            (receiver),
            ((local.as_pointer()).reinterpret_cast::<libcc2rs::Sockaddr>()),
            (len.as_pointer())
        ) == 0)
    );
    assert!(({ ((*len.borrow()) == expected) }));
    (*len.borrow_mut()) = (0 as libc::socklen_t);
    assert!(
        (libcc2rs::c_getsockname(
            (receiver),
            ((local.as_pointer()).reinterpret_cast::<libcc2rs::Sockaddr>()),
            (len.as_pointer())
        ) == 0)
    );
    assert!(({ ((*len.borrow()) == expected) }));
    assert!((libcc2rs::c_bind((receiver), ((addr).clone()), (expected)) == 0));
    (*len.borrow_mut()) = (128usize as libc::socklen_t);
    assert!(
        (libcc2rs::c_getsockname(
            (receiver),
            ((local.as_pointer()).reinterpret_cast::<libcc2rs::Sockaddr>()),
            (len.as_pointer())
        ) == 0)
    );
    assert!(({ ((*len.borrow()) == expected) }));
    assert!(
        (libcc2rs::c_connect(
            (sender),
            ((local.as_pointer()).reinterpret_cast::<libcc2rs::Sockaddr>()),
            ({ (*len.borrow()) })
        ) == 0)
    );
    let peer: Value<libcc2rs::SockaddrStorage> = Rc::new(RefCell::new(Default::default()));
    (*len.borrow_mut()) = (128usize as libc::socklen_t);
    assert!(
        (libcc2rs::c_getpeername(
            (sender),
            ((peer.as_pointer()).reinterpret_cast::<libcc2rs::Sockaddr>()),
            (len.as_pointer())
        ) == 0)
    );
    assert!(({ ((*len.borrow()) == expected) }));
    assert!(
        (((local.as_pointer()).to_any())
            .memcmp(&((peer.as_pointer()).to_any()), (expected as usize))
            == 0)
    );
    let sent: Value<i8> = Rc::new(RefCell::new((('x' as i32) as i8)));
    let received: Value<i8> = Rc::new(RefCell::new(0_i8));
    assert!(
        (libcc2rs::c_send((sender), ((sent.as_pointer()).to_any()), (1_usize), (0)) == 1_isize)
    );
    let from: Value<libcc2rs::SockaddrStorage> = Rc::new(RefCell::new(Default::default()));
    (*len.borrow_mut()) = (128usize as libc::socklen_t);
    assert!(
        (libcc2rs::c_recvfrom(
            (receiver),
            ((received.as_pointer()).to_any()),
            (1_usize),
            (0),
            ((from.as_pointer()).reinterpret_cast::<libcc2rs::Sockaddr>()),
            (len.as_pointer())
        ) == 1_isize)
    );
    assert!(({ ((*len.borrow()) == expected) }));
    assert!(({ (((*received.borrow()) as i32) == ((*sent.borrow()) as i32)) }));
    (*len.borrow_mut()) = (128usize as libc::socklen_t);
    assert!(
        (libcc2rs::c_getsockname(
            (sender),
            ((local.as_pointer()).reinterpret_cast::<libcc2rs::Sockaddr>()),
            (len.as_pointer())
        ) == 0)
    );
    assert!(({ ((*len.borrow()) == expected) }));
    assert!(
        (((local.as_pointer()).to_any())
            .memcmp(&((from.as_pointer()).to_any()), (expected as usize))
            == 0)
    );
    (*received.borrow_mut()) = 0_i8;
    assert!(
        (libcc2rs::c_send((sender), ((sent.as_pointer()).to_any()), (1_usize), (0)) == 1_isize)
    );
    assert!(
        (libcc2rs::c_recvfrom(
            (receiver),
            ((received.as_pointer()).to_any()),
            (1_usize),
            (0),
            (Ptr::<libcc2rs::Sockaddr>::null()),
            (Ptr::<libc::socklen_t>::null())
        ) == 1_isize)
    );
    assert!(({ (((*received.borrow()) as i32) == ((*sent.borrow()) as i32)) }));
    (*received.borrow_mut()) = 0_i8;
    (*len.borrow_mut()) = (77 as libc::socklen_t);
    assert!(
        (libcc2rs::c_send((sender), ((sent.as_pointer()).to_any()), (1_usize), (0)) == 1_isize)
    );
    assert!(
        (libcc2rs::c_recvfrom(
            (receiver),
            ((received.as_pointer()).to_any()),
            (1_usize),
            (0),
            (Ptr::<libcc2rs::Sockaddr>::null()),
            (len.as_pointer())
        ) == 1_isize)
    );
    assert!(({ ((*len.borrow()) == (77 as libc::socklen_t)) }));
    assert!(({ (((*received.borrow()) as i32) == ((*sent.borrow()) as i32)) }));
    assert!((FdRegistry::close((sender)) == 0));
    assert!((FdRegistry::close((receiver)) == 0));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let in_: Value<libcc2rs::SockaddrIn> = Rc::new(RefCell::new(Default::default()));
    {
        let mut __tmp_0 = { (in_.as_pointer()).to_any() };
        (__tmp_0).memset((0) as u8, (16usize));
        ((__tmp_0).clone())
    };
    (*in_.borrow_mut()).sin_family = 2_u16;
    (*in_.borrow_mut()).sin_addr.s_addr = ((u32::to_be((2130706433_u32))) as ::libc::in_addr_t);
    ({
        check_name_0(
            (in_.as_pointer()).reinterpret_cast::<libcc2rs::Sockaddr>(),
            (16usize as libc::socklen_t),
        )
    });
    let in6: Value<libcc2rs::SockaddrIn6> = Rc::new(RefCell::new(Default::default()));
    let mut fd: i32 = libcc2rs::c_socket((libc::AF_INET6), (libc::SOCK_DGRAM), (0));
    assert!((fd >= 0));
    let len: Value<libc::socklen_t> = Rc::new(RefCell::new((28usize as libc::socklen_t)));
    assert!(
        (libcc2rs::c_getsockname(
            (fd),
            ((in6.as_pointer()).reinterpret_cast::<libcc2rs::Sockaddr>()),
            (len.as_pointer())
        ) == 0)
    );
    assert!(({ (((*len.borrow()) as usize) == 28usize) }));
    assert!((FdRegistry::close((fd)) == 0));
    return 0;
}
libcc2rs::foreign_struct!(cmsghdr);
pub fn __cpp2rust_init_globals() {}
