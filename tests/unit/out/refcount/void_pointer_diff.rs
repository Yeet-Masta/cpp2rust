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
    let a: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([0_i32; 4])));
    let mut p: AnyPtr = (a.decay().offset(1)).to_any();
    let mut q: AnyPtr = (a.decay().offset(3)).to_any();
    let mut r: AnyPtr = (q).clone();
    assert!((((p).clone() - (q).clone()) as i64 == (-8_i32 as i64)));
    assert!((((r).clone() - (p).clone()) as i64 == 8_i64));
    assert!((((p).clone() - (p).clone()) as i64 == 0_i64));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
