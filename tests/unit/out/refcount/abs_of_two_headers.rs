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
    let mut x: i32 = -3_i32;
    printf!(
        b"%d %d %ld %g\n",
        (x).abs(),
        (x).abs(),
        (-4_i64).abs(),
        (-2.5_f64).abs()
    );
    0
}
pub fn __cpp2rust_init_globals() {}
