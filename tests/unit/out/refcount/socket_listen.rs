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
    assert!((libcc2rs::c_listen((s), (5)) == 0));
    assert!((FdRegistry::close((s)) == 0));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
