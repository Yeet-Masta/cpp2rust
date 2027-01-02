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
    let mut n: i32 =
        libcc2rs::c_strtol(Ptr::<i8>::from_string_literal(b"5"), Ptr::null(), 10) as i32;
    let mut a: Ptr<i32> = {
        let __n = (n as usize) as usize;
        let __first = Ptr::alloc_array(
            (0..__n)
                .map(|_| <i32 as ZeroInitialization>::zero_init())
                .collect::<Box<[i32]>>(),
        );
        assert!(__n >= 2);
        {
            let __p = __first.clone().offset(0 as isize);
            (__p.clone()).write(1);
        }
        {
            let __p = __first.clone().offset(1 as isize);
            (__p.clone()).write(2);
        }
        for __i in 2..__n {
            let __p = __first.clone().offset(__i as isize);
            (__p.clone()).write(0_i32);
        }
        __first
    };
    printf!(
        b"%d %d %d\n",
        elem!(a, 1).read(),
        elem!(a, 2).read(),
        elem!(a, 4).read()
    );
    let mut b: Ptr<Box<[i32]>> = {
        let __n = (n as usize) as usize;
        let __first = Ptr::alloc_array(
            (0..__n)
                .map(|_| {
                    (0..2_usize)
                        .map(|_| <i32 as ZeroInitialization>::zero_init())
                        .collect::<Box<[_]>>()
                })
                .collect::<Box<[Box<[i32]>]>>(),
        );
        assert!(__n >= 2);
        {
            let __p = __first.clone().offset(0 as isize);
            (__p.clone()).write(Box::<[_]>::from([1, 2]));
        }
        {
            let __p = __first.clone().offset(1 as isize);
            (__p.clone()).write(Box::<[_]>::from([3, 0_i32]));
        }
        for __i in 2..__n {
            let __p = __first.clone().offset(__i as isize);
            (__p.clone()).write(Box::<[_]>::from([0; 2]));
        }
        __first
    };
    printf!(
        b"%d %d %d\n",
        elem!(b.offset((1) as isize).decay(), 0).read(),
        elem!(b.offset((1) as isize).decay(), 1).read(),
        elem!(b.offset((4) as isize).decay(), 1).read()
    );
    let mut p: Ptr<P_0> = {
        let __n = (n as usize) as usize;
        let __first = Ptr::alloc_array(
            (0..__n)
                .map(|_| <P_0 as ZeroInitialization>::zero_init())
                .collect::<Box<[P_0]>>(),
        );
        assert!(__n >= 2);
        {
            let __p = __first.clone().offset(0 as isize);
            (__p.clone()).write(P_0 { x: 1, y: 2 });
        }
        {
            let __p = __first.clone().offset(1 as isize);
            (__p.clone()).write(P_0 { x: 3, y: 4 });
        }
        for __i in 2..__n {
            let __p = __first.clone().offset(__i as isize);
            (__p.clone()).write(P_0 { x: 7, y: 0_i32 });
        }
        __first
    };
    printf!(
        b"%d %d %d\n",
        field!(elem!(p, 1), y).read(),
        field!(elem!(p, 4), x).read(),
        field!(elem!(p, 4), y).read()
    );
    let mut d: Ptr<f64> =
        Ptr::alloc_array((0..(n as usize)).map(|_| 0_f64).collect::<Box<[f64]>>());
    printf!(b"%g\n", elem!(d, 4).read());
    a.delete();
    b.delete();
    p.delete();
    d.delete();
    0
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct P_0 {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
}
impl P_0 {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for P_0 {
    fn default() -> Self {
        { P_0 { x: 7, y: 0_i32 } }
    }
}
pub fn __cpp2rust_init_globals() {}
