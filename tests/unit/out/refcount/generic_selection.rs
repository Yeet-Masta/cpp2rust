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
    let mut i: i32 = 3;
    let mut d: f64 = 4_f64;
    printf!(
        b"%s %s %s %s\n",
        Ptr::<i8>::from_string_literal(b"int"),
        Ptr::<i8>::from_string_literal(b"double"),
        Ptr::<i8>::from_string_literal(b"str"),
        Ptr::<i8>::from_string_literal(b"other")
    );
    printf!(b"%g %g\n", (d).sqrt(), (((9_f32).sqrt()) as f64));
    let mut a: i32 = 1;
    let mut b: i32 = 2;
    a = 7;
    b = 9;
    printf!(b"%d %d\n", a, b);
    printf!(
        b"%d %d %d\n",
        (f64::NAN).is_nan() as i32,
        (f32::NAN).is_nan() as i32,
        (f64::NAN).is_nan() as i32
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
