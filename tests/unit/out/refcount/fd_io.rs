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
    let mut path: Ptr<i8> = Ptr::<i8>::from_string_literal(b"cpp2rust_fd_io_test.tmp");
    let mut fd: i32 = libcc2rs::c_openat(
        ::libc::AT_FDCWD,
        ((path).clone()),
        ((::libc::O_WRONLY | ::libc::O_CREAT) | ::libc::O_TRUNC),
        &Box::<[VaArg]>::from([(420).into()]),
    );
    assert!((fd >= 0));
    assert!(
        (libcc2rs::c_write(
            (fd),
            ((Ptr::<i8>::from_string_literal(b"hello world")).to_any()),
            (11_usize)
        ) == 11_isize)
    );
    assert!((FdRegistry::close((fd)) == 0));
    fd = libcc2rs::c_openat(
        ::libc::AT_FDCWD,
        ((path).clone()),
        (::libc::O_RDONLY),
        &Box::<[VaArg]>::from([]),
    );
    assert!((fd >= 0));
    let buf: Value<Box<[i8]>> = Rc::new(RefCell::new((0..16).map(|_| 0_i8).collect::<Box<[i8]>>()));
    {
        let mut __tmp_0 = { (buf.decay()).to_any() };
        (__tmp_0).memset((0) as u8, (::std::mem::size_of::<[i8; 16]>()));
        ((__tmp_0).clone())
    };
    assert!(
        (libcc2rs::c_read(
            (fd),
            ((buf.decay()).to_any()),
            (::std::mem::size_of::<[i8; 16]>())
        ) == 11_isize)
    );
    assert!(
        ({
            let mut __it1 = (buf.decay()).to_c_string_iterator();
            let mut __it2 = (Ptr::<i8>::from_string_literal(b"hello world")).to_c_string_iterator();
            loop {
                let __c1 = __it1.next();
                let __c2 = __it2.next();
                if __c1 != __c2 {
                    break (__c1.unwrap_or(0) as u8 as i32) - (__c2.unwrap_or(0) as u8 as i32);
                }
                if __c1.is_none() {
                    break 0;
                }
            }
        } == 0)
    );
    assert!(
        (libcc2rs::c_read(
            (fd),
            ((buf.decay()).to_any()),
            (::std::mem::size_of::<[i8; 16]>())
        ) == 0_isize)
    );
    assert!((FdRegistry::close((fd)) == 0));
    assert!(
        (match (path).with_c_bytes(|__path| nix::unistd::unlink(__path)) {
            Ok(()) => 0,
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e as i32);
                -1
            }
        } == 0)
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
