extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn show_0() {
    printf!(
        b"%.17g %.17g %.17g %.17g %.17g %.17g\n",
        f64::MIN_POSITIVE,
        <f64>::MAX,
        (-1.7976931348623157e+308_f64 as f64),
        (2.220446049250313e-16_f64 as f64),
        (f64::INFINITY),
        (5e-324_f64 as f64)
    );
    printf!(
        b"%d %d %d %d %d %d %d\n",
        (53 as i32),
        (15 as i32),
        (17 as i32),
        (true as i32),
        (false as i32),
        (true as i32),
        (1024 as i32)
    );
}
pub fn show_1() {
    printf!(
        b"%.17g %.17g %.17g %.17g %.17g %.17g\n",
        ((f32::MIN_POSITIVE) as f64),
        ((<f32>::MAX) as f64),
        ((-3.4028235e+38_f32 as f32) as f64),
        ((1.1920929e-07_f32 as f32) as f64),
        ((f32::INFINITY) as f64),
        ((1e-45_f32 as f32) as f64)
    );
    printf!(
        b"%d %d %d %d %d %d %d\n",
        (24 as i32),
        (6 as i32),
        (9 as i32),
        (true as i32),
        (false as i32),
        (true as i32),
        (128 as i32)
    );
}
pub fn show_2() {
    printf!(
        b"%.17g %.17g %.17g %.17g %.17g %.17g\n",
        ((<i32>::MIN) as f64),
        ((<i32>::MAX) as f64),
        ((-2147483648 as i32) as f64),
        ((0 as i32) as f64),
        ((0 as i32) as f64),
        ((0 as i32) as f64)
    );
    printf!(
        b"%d %d %d %d %d %d %d\n",
        (31 as i32),
        (9 as i32),
        (0 as i32),
        (true as i32),
        (true as i32),
        (false as i32),
        (0 as i32)
    );
}
pub fn show_3() {
    printf!(
        b"%.17g %.17g %.17g %.17g %.17g %.17g\n",
        ((<u8>::MIN) as f64),
        ((<u8>::MAX) as f64),
        ((0 as u8) as f64),
        ((0 as u8) as f64),
        ((0 as u8) as f64),
        ((0 as u8) as f64)
    );
    printf!(
        b"%d %d %d %d %d %d %d\n",
        (8 as i32),
        (2 as i32),
        (0 as i32),
        (false as i32),
        (true as i32),
        (false as i32),
        (0 as i32)
    );
}
pub fn show_4() {
    printf!(
        b"%.17g %.17g %.17g %.17g %.17g %.17g\n",
        ((<i64>::MIN) as f64),
        ((<i64>::MAX) as f64),
        ((-9223372036854775808 as i64) as f64),
        ((0 as i64) as f64),
        ((0 as i64) as f64),
        ((0 as i64) as f64)
    );
    printf!(
        b"%d %d %d %d %d %d %d\n",
        (63 as i32),
        (18 as i32),
        (0 as i32),
        (true as i32),
        (true as i32),
        (false as i32),
        (0 as i32)
    );
}
pub fn show_5() {
    printf!(
        b"%.17g %.17g %.17g %.17g %.17g %.17g\n",
        ((<i8>::MIN) as f64),
        ((<i8>::MAX) as f64),
        ((-128 as i8) as f64),
        ((0 as i8) as f64),
        ((0 as i8) as f64),
        ((0 as i8) as f64)
    );
    printf!(
        b"%d %d %d %d %d %d %d\n",
        (7 as i32),
        (2 as i32),
        (0 as i32),
        (true as i32),
        (true as i32),
        (false as i32),
        (0 as i32)
    );
}
pub fn show_6() {
    printf!(
        b"%.17g %.17g %.17g %.17g %.17g %.17g\n",
        ((false) as u8 as f64),
        ((true) as u8 as f64),
        (false as u8 as f64),
        (false as u8 as f64),
        (false as u8 as f64),
        (false as u8 as f64)
    );
    printf!(
        b"%d %d %d %d %d %d %d\n",
        (1 as i32),
        (0 as i32),
        (0 as i32),
        (false as i32),
        (true as i32),
        (false as i32),
        (0 as i32)
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ show_0() });
    ({ show_1() });
    ({ show_2() });
    ({ show_3() });
    ({ show_4() });
    ({ show_5() });
    ({ show_6() });
    let mut q: f64 = (f64::NAN);
    printf!(
        b"%d %g %g %d\n",
        ((q != q) as i32),
        2.220446049250313e-16_f64,
        (3.4028235e+38_f32 as f64),
        (-2147483647_i32 - 1)
    );
    let mut b: bool = true;
    printf!(b"%d\n", (b as i32));
    0
}
pub fn __cpp2rust_init_globals() {}
