extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn fun_0(mut t: FnPtr<fn(i32)>) {
    {
        t.call(60)
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        fun_0(
            lambda!(Generic, {}, |mut p: i32| {
                printf!(b"%d\n", p);
            })
            .spec::<fn(i32)>(0),
        )
    };
    {
        fun_0(
            lambda!(Generic, {}, |mut p: i32| {
                printf!(b"%d\n", p);
            })
            .spec::<fn(i32)>(0),
        )
    };
    let l: Value<FnPtr<Generic>> = Rc::new(RefCell::new(lambda!(
        Generic,
        {},
        |mut a: i32, mut b: i32| -> i32 {
            return a + b;
        },
        |mut a: f64, mut b: f64| -> f64 {
            return a + b;
        }
    )));
    let mut fp: FnPtr<fn(i32, i32) -> i32> = (*l.borrow()).clone().spec::<fn(i32, i32) -> i32>(0);
    let mut fd: FnPtr<fn(f64, f64) -> f64> = (*l.borrow()).clone().spec::<fn(f64, f64) -> f64>(1);
    printf!(
        b"%d %f %d\n",
        { fp.call(1, 2,) },
        { fd.call(1.5_f64, 2_f64,) },
        { (*l.borrow()).spec::<fn(i32, i32) -> i32>(0).call(3, 4,) }
    );
    let mut g: FnPtr<fn(i32) -> i32> = FnPtr::<fn(i32) -> i32>::new(|mut x: i32| -> i32 {
        {
            return x * 2;
        }
    });
    printf!(b"%d\n", { g.call(4,) });
    0
}
pub fn __cpp2rust_init_globals() {}
