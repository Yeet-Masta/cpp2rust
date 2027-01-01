extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn show_0(mut dirname: Ptr<i8>, mut __xpg_basename: Ptr<i8>) {
    printf!(b"%s %s\n", (dirname).clone(), (__xpg_basename).clone());
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<Box<[i8]>> = Rc::new(RefCell::new(i8::array_from_literal(b"/usr/lib/x\0")));
    let b: Value<Box<[i8]>> = Rc::new(RefCell::new(i8::array_from_literal(b"/usr/lib/x\0")));
    ({
        show_0(
            libcc2rs::c_dirname((a.decay())),
            libcc2rs::c_basename((b.decay())),
        )
    });
    return 0;
}
pub fn __cpp2rust_init_globals() {}
