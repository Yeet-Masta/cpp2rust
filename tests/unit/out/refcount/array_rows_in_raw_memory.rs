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
    let a: Value<Box<[Box<[i32]>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Box::<[_]>::from([1, 2, 3]),
        Box::<[_]>::from([4, 5, 6]),
    ])));
    let mut p: Ptr<Box<[i32]>> = libcc2rs::c_malloc((::std::mem::size_of::<[[i32; 3]; 2]>()))
        .reinterpret_cast::<i32>()
        .to_array(3);
    {
        let mut __tmp_0 = { (p.decay()).to_any() };
        (__tmp_0).memcpy(
            &((a.decay().decay()).to_any()),
            (::std::mem::size_of::<[[i32; 3]; 2]>()),
        );
        ((__tmp_0).clone())
    };
    printf!(
        b"%d %d\n",
        (elem!(p.offset((1) as isize).decay(), 2).read()),
        ((p.offset((1) as isize)).read())[(0) as usize]
    );
    elem!(p.offset((0) as isize).decay(), 1).write(9);
    {
        let mut __tmp_1 = { (a.decay().decay()).to_any() };
        (__tmp_1).memcpy(
            &((p.decay()).to_any()),
            (::std::mem::size_of::<[[i32; 3]; 2]>()),
        );
        ((__tmp_1).clone())
    };
    printf!(
        b"%d %d\n",
        (*a.borrow())[(0) as usize][(1) as usize],
        (*a.borrow())[(1) as usize][(1) as usize]
    );
    libcc2rs::c_free(((p.decay()).to_any()));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
