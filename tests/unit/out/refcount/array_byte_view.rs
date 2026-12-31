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
    let x: Value<Box<[Box<[i32]>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Box::<[_]>::from([1, 2, 3]),
        Box::<[_]>::from([4, 5, 6]),
    ])));
    let mut b: Ptr<i8> = x.decay().decay().reinterpret_cast::<i8>();
    elem!(b, 16).write(77_i8);
    {
        let mut __tmp_0 = { (x.decay().offset(0).decay().offset(1)).to_any() };
        (__tmp_0).memset((0) as u8, (8_usize));
        ((__tmp_0).clone())
    };
    let mut u: Ptr<u32> = (x.decay()).reinterpret_cast::<u32>();
    printf!(
        b"%d %u\n",
        (*x.borrow())[(1) as usize][(1) as usize],
        (elem!(u, 5).read())
    );
    0
}
pub fn __cpp2rust_init_globals() {}
