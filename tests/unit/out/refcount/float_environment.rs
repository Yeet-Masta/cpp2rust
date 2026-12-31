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
    libcc2rs::feclearexcept(((((32 | 4) | 16) | 8) | 1));
    let mut z: f64 = 0_f64;
    let mut o: f64 = 1_f64;
    let mut three: f64 = 3_f64;
    let mut r: f64 =
        ::std::hint::black_box((::std::hint::black_box(o) / ::std::hint::black_box(z)));
    printf!(
        b"%d %d\n",
        ((libcc2rs::fetestexcept((4)) != 0) as i32),
        ((libcc2rs::fegetround() == 0) as i32)
    );
    libcc2rs::feraiseexcept((1 | 8));
    printf!(
        b"%d\n",
        ((libcc2rs::fetestexcept((1 | 8)) == (1 | 8)) as i32)
    );
    printf!(b"%d\n", libcc2rs::fesetround((2048)));
    let mut up: f64 =
        ::std::hint::black_box((::std::hint::black_box(o) / ::std::hint::black_box(three)));
    libcc2rs::fesetround((1024));
    let mut down: f64 =
        ::std::hint::black_box((::std::hint::black_box(o) / ::std::hint::black_box(three)));
    printf!(
        b"%d %d %g\n",
        ((::std::hint::black_box(up) > ::std::hint::black_box(down)) as i32),
        ((libcc2rs::math::isinf_sign((::std::hint::black_box(r)) as f64) != 0) as i32),
        (2.5_f64).round_ties_even()
    );
    libcc2rs::fesetround((0));
    printf!(b"%g\n", (2.5_f64).round_ties_even());
    return 0;
}
pub fn __cpp2rust_init_globals() {}
