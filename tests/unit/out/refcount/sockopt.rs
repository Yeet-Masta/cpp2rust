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
pub fn __cpp2rust_init_globals() {}
