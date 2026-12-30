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
    let x: Value<i32> = Rc::new(RefCell::new(1));
    ::libcc2rs::atomic_store((x.as_pointer()), 5);
    let mut y: i32 = ::libcc2rs::atomic_load((x.as_pointer()));
    {
        let __p = (x.as_pointer());
        let __a = 3;
        ::libcc2rs::atomic_update(__p, |__v: i32| __v.wrapping_add(__a));
    };
    let mut z: i32 = {
        let __p = (x.as_pointer());
        let __a = 1;
        ::libcc2rs::atomic_update(__p, |__v: i32| __v.wrapping_add(__a)).1
    };
    let mut old: i32 = {
        let __p = (x.as_pointer());
        let __a = 10;
        ::libcc2rs::atomic_update(__p, |__v: i32| __v.wrapping_add(__a)).0
    };
    let e: Value<i32> = Rc::new(RefCell::new(19));
    let mut ok: i32 =
        (::libcc2rs::atomic_compare_exchange((x.as_pointer()), (e.as_pointer()), 100, |__a, __b| {
            __a == __b
        }) as i32);
    let mut ok2: i32 = ({
        let __e = Rc::new(RefCell::new(100));
        ::libcc2rs::atomic_compare_exchange((x.as_pointer()), __e.as_pointer(), 7, |__a, __b| {
            __a == __b
        })
    } as i32);
    ::libcc2rs::atomic_fence();
    ::libcc2rs::atomic_fence();
    let mut v: i32 = {
        let __e = Rc::new(RefCell::new(7));
        ::libcc2rs::atomic_compare_exchange((x.as_pointer()), __e.as_pointer(), 8, |__a, __b| {
            __a == __b
        });
        __e.as_pointer().read()
    };
    let mut w: i32 = ::libcc2rs::atomic_exchange((x.as_pointer()), 2);
    let q: Value<u32> = Rc::new(RefCell::new(240_u32));
    {
        let __p = (q.as_pointer());
        let __a = 60_u32;
        ::libcc2rs::atomic_update(__p, |__v: u32| __v & __a);
    };
    {
        let __p = (q.as_pointer());
        let __a = 1_u32;
        ::libcc2rs::atomic_update(__p, |__v: u32| __v | __a);
    };
    {
        let __p = (q.as_pointer());
        let __a = 3_u32;
        ::libcc2rs::atomic_update(__p, |__v: u32| !(__v & __a));
    };
    {
        let __p = (q.as_pointer());
        let __a = 5_u32;
        ::libcc2rs::atomic_update(__p, |__v: u32| __v ^ __a);
    };
    let l: Value<i32> = Rc::new(RefCell::new(3));
    let r: Value<i32> = Rc::new(RefCell::new(0_i32));
    (r.as_pointer()).write(::libcc2rs::atomic_load((l.as_pointer())));
    ::libcc2rs::atomic_store((l.as_pointer()), (x.as_pointer()).read());
    ::libcc2rs::atomic_exchange((l.as_pointer()), 9);
    ::libcc2rs::atomic_store((r.as_pointer()), 0_i32);
    printf!(
        b"%d %d %d %d %d %d %d %u %d %d %d\n",
        (*x.borrow()),
        y,
        z,
        old,
        ok,
        ok2,
        (v + w),
        (*q.borrow()),
        (*l.borrow()),
        (*r.borrow()),
        (*e.borrow())
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
