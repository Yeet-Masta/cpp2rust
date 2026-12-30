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
    let mut x: f64 = 2.5_f64;
    let mut f: f32 = 1.5_f32;
    let e: Value<i32> = Rc::new(RefCell::new(0_i32));
    let ip: Value<f64> = Rc::new(RefCell::new(0_f64));
    printf!(
        b"%g %d\n",
        {
            let (__result, __out) = libcc2rs::math::frexp((x));
            (e.as_pointer()).write(__out);
            __result
        },
        (*e.borrow())
    );
    printf!(
        b"%g %g\n",
        {
            let __x = (x);
            let __out = __x.trunc();
            (ip.as_pointer()).write(__out);
            if __x.is_infinite() {
                0.0_f64.copysign(__x)
            } else {
                (__x - __out).copysign(__x)
            }
        },
        (*ip.borrow())
    );
    printf!(
        b"%g %g %g %ld\n",
        (((4_f64).sqrt()) as f64),
        ((libcc2rs::math::erff((f))) as f64),
        (x).mul_add((x), (1_f64)),
        (x).round_ties_even() as i64
    );
    printf!(
        b"%d %d %d %d\n",
        (((x).is_nan() as i32 != 0) as i32),
        ((libcc2rs::math::isinf_sign((x) as f64) != 0) as i32),
        (((x).is_finite() as i32 != 0) as i32),
        (((-x).is_sign_negative() as i32 != 0) as i32)
    );
    printf!(
        b"%d %d\n",
        (((x).is_normal() as i32 != 0) as i32),
        ((x) > (f as f64)) as i32
    );
    printf!(
        b"%d\n",
        ((match (0_f64).classify() {
            std::num::FpCategory::Nan => (0),
            std::num::FpCategory::Infinite => (1),
            std::num::FpCategory::Normal => (4),
            std::num::FpCategory::Subnormal => (3),
            std::num::FpCategory::Zero => (2),
        } == 2) as i32)
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
