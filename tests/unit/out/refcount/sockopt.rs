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
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut s: i32 = libcc2rs::c_socket((libc::AF_INET), (libc::SOCK_STREAM), (0));
    assert!((s >= 0));
    let on: Value<i32> = Rc::new(RefCell::new(1));
    assert!(
        (libcc2rs::c_setsockopt(
            (s),
            (libc::SOL_SOCKET),
            (libc::SO_KEEPALIVE),
            ((on.as_pointer()).to_any()),
            (::std::mem::size_of::<i32>() as libc::socklen_t)
        ) == 0)
    );
    assert!(
        (libcc2rs::c_setsockopt(
            (s),
            (libc::IPPROTO_TCP),
            (libc::TCP_NODELAY),
            ((on.as_pointer()).to_any()),
            (::std::mem::size_of::<i32>() as libc::socklen_t)
        ) == 0)
    );
    let err: Value<i32> = Rc::new(RefCell::new(-1_i32));
    let len: Value<libc::socklen_t> = Rc::new(RefCell::new(
        (::std::mem::size_of::<i32>() as libc::socklen_t),
    ));
    assert!(
        (libcc2rs::c_getsockopt(
            (s),
            (libc::SOL_SOCKET),
            (libc::SO_ERROR),
            ((err.as_pointer()).to_any()),
            (len.as_pointer())
        ) == 0)
    );
    assert!(({ ((*err.borrow()) == 0) }));
    assert!((FdRegistry::close((s)) == 0));
    return 0;
}
libcc2rs::foreign_struct!(cmsghdr);
pub fn __cpp2rust_init_globals() {}
