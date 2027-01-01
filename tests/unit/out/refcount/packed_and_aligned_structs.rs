extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct PA {
    #[offset(0)]
    pub a: i8,
    #[offset(1)]
    pub b: i16,
    #[offset(3)]
    pub c: i8,
    #[offset(4)]
    pub d: i8,
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(32)]
pub struct Hold {
    #[offset(0)]
    pub x: i8,
    #[offset(4)]
    #[byte_size(8)]
    pub p: PA,
    #[offset(12)]
    pub y: i8,
    #[offset(16)]
    #[byte_size(16)]
    #[array_len(2)]
    pub q: Box<[PA]>,
}
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(13)]
pub struct In {
    #[offset(0)]
    pub c: i8,
    #[offset(1)]
    #[byte_size(8)]
    pub p: PA,
    #[offset(9)]
    pub i: i32,
}
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(14)]
pub struct Pr {
    #[offset(0)]
    pub c: i8,
    #[offset(2)]
    pub i: i32,
    #[offset(6)]
    pub d: f64,
}
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct HP {
    #[offset(0)]
    pub c: i8,
    #[offset(2)]
    #[byte_size(14)]
    pub p: Pr,
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let h: Value<Hold> = Rc::new(RefCell::new(Hold {
        x: 1_i8,
        p: PA {
            a: 2_i8,
            b: 3_i16,
            c: 4_i8,
            d: 5_i8,
        },
        y: 6_i8,
        q: Box::<[_]>::from([
            PA {
                a: 7_i8,
                b: 8_i16,
                c: 9_i8,
                d: 10_i8,
            },
            PA {
                a: 11_i8,
                b: 12_i16,
                c: 13_i8,
                d: 14_i8,
            },
        ]),
    }));
    printf!(b"%zu %zu %zu %zu\n", 8usize, 32usize, 4usize, 4usize);
    printf!(b"%zu %zu %zu\n", 4_usize, 12_usize, 16_usize);
    printf!(
        b"%d %d\n",
        (field!(array_elem!(h.as_pointer(), q, 1), b).read() as i32),
        ({ (*h.borrow()).p.d } as i32)
    );
    printf!(b"%zu %zu %zu %zu\n", 13usize, 9_usize, 14usize, 16usize);
    let mut z: PA = array_elem!(h.as_pointer(), q, 0).read();
    z.b = 77_i16;
    printf!(
        b"%d %d %d\n",
        (z.b as i32),
        (z.c as i32),
        ((elem!(
            ((h.as_pointer()).reinterpret_cast::<i8>()),
            ((16_usize as usize).wrapping_add(5_usize) as usize).wrapping_add(3_usize)
        )
        .read()) as i32)
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
