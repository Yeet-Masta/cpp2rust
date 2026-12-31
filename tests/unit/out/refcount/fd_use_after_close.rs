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
    let mut fd: i32 = libcc2rs::c_openat(
        ::libc::AT_FDCWD,
        (Ptr::<i8>::from_string_literal(b"/dev/null")),
        (::libc::O_RDONLY),
        &Box::<[VaArg]>::from([]),
    );
    FdRegistry::close((fd));
    let buf: Value<Box<[i8]>> = Rc::new(RefCell::new((0..4).map(|_| 0_i8).collect::<Box<[i8]>>()));
    let mut n: isize = libcc2rs::c_read(
        (fd),
        ((buf.decay()).to_any()),
        (::std::mem::size_of::<[i8; 4]>()),
    );
    return if (n == (-1_i32 as isize)) { 0 } else { 1 };
}
pub fn __cpp2rust_init_globals() {}
