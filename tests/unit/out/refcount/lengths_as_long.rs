extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn a_0(mut s: Ptr<i8>) -> u64 {
    return ((s).to_c_string_iterator().count()) as u64;
}
pub fn b_1(mut fd: i32) -> i64 {
    let c: Value<i8> = Rc::new(RefCell::new(0_i8));
    return (libcc2rs::c_read(fd, (c.as_pointer()).to_any(), 1_usize)) as i64;
}
pub fn c_2(mut p: Ptr<i8>, mut q: Ptr<i8>) -> i64 {
    return (p - q) as i64;
}
pub fn d_3(mut f: Ptr<CFile>, mut l: Ptr<Ptr<i8>>, mut n: Ptr<usize>) -> isize {
    return libcc2rs::c_getdelim((l).clone(), (n).clone(), 10, (f).clone());
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let x: Value<Box<[i8]>> = Rc::new(RefCell::new((0..4).map(|_| 0_i8).collect::<Box<[i8]>>()));
    printf!(
        b"%lu %ld %ld\n",
        { a_0(Ptr::<i8>::from_string_literal(b"abc"),) },
        { b_1(-1_i32,) },
        { c_2(x.decay().offset((3) as isize), x.decay(),) }
    );
    let l: Value<Ptr<i8>> = Rc::new(RefCell::new(Ptr::<i8>::null()));
    let n: Value<usize> = Rc::new(RefCell::new(0_usize));
    let mut k: i64 =
        (libcc2rs::c_getdelim(l.as_pointer(), n.as_pointer(), 10, libcc2rs::c_stdin())) as i64;
    printf!(b"%ld %td\n", k, {
        d_3(libcc2rs::c_stdin(), l.as_pointer(), n.as_pointer())
    });
    return 0;
}
pub fn __cpp2rust_init_globals() {}
