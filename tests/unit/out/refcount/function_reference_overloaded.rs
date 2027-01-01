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
    let mut f: FnPtr<fn(i32) -> i32> = FnPtr::<fn(i32) -> i32>::new(abs_pointer_0);
    let mut g: FnPtr<fn(i32) -> i32> = FnPtr::<fn(i32) -> i32>::new(abs_pointer_0);
    let mut h: FnPtr<fn(f64) -> f64> = FnPtr::<fn(f64) -> f64>::new(abs_pointer_1);
    printf!(b"%d %d %g\n", { f.call(-3_i32,) }, { g.call(-4_i32,) }, {
        h.call(-1.5_f64)
    });
    0
}
pub fn abs_pointer_0(mut arg0: i32) -> i32 {
    return (arg0).abs();
}
pub fn abs_pointer_1(mut arg0: f64) -> f64 {
    return (arg0).abs();
}
pub fn __cpp2rust_init_globals() {}
