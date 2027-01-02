extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(160)]
pub struct A {
    #[offset(0)]
    #[byte_size(160)]
    #[array_len(40)]
    pub a: Box<[i32]>,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(12)]
pub struct P {
    #[offset(0)]
    #[byte_size(6)]
    #[array_len(6)]
    pub b: Box<[u8]>,
    #[offset(8)]
    pub n: i32,
}
pub fn sum_0(mut a: A) -> i32 {
    let mut s: i32 = 0;
    {
        let mut i: i32 = 0;
        'loop_: while i < 40 {
            'for_body: {
                s += a.a[(i) as usize];
            }
            i.prefix_inc();
        }
    }
    return s;
}
thread_local!(
    pub static raw_1: Value<Box<[u8]>> = Rc::new(RefCell::new(Box::from([
        47 as u8, 47 as u8, 32 as u8, 67 as u8, 111 as u8, 112 as u8, 121 as u8, 114 as u8,
        105 as u8, 103 as u8, 104 as u8, 116 as u8,
    ])));
);
thread_local!(
    pub static ints_2: Value<Box<[i32]>> =
        Rc::new(RefCell::new(Box::<[_]>::from([7, 47, 47, 32, 9])));
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    printf!(b"%d\n", {
        sum_0(A {
            a: Box::<[_]>::from([
                47, 47, 32, 67, 111, 112, 121, 114, 105, 103, 104, 116, 32, 40, 99, 41, 32, 50, 48,
                50, 0_i32, 0_i32, 0_i32, 0_i32, 0_i32, 0_i32, 0_i32, 0_i32, 0_i32, 0_i32, 0_i32,
                0_i32, 0_i32, 0_i32, 0_i32, 0_i32, 0_i32, 0_i32, 0_i32, 0_i32,
            ]),
        })
    });
    let mut p: P = P {
        b: Box::<[_]>::from([47_u8, 47_u8, 32_u8, 67_u8, 0_u8, 0_u8]),
        n: 5,
    };
    {
        let __begin1: Value<Ptr<u8>> = Rc::new(RefCell::new(raw_1.with(|v| v.decay())));
        let __end1: Value<Ptr<u8>> = Rc::new(RefCell::new(
            raw_1.with(|v| v.decay()).offset((12_i64) as isize),
        ));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut x: u8 = (*__begin1.borrow()).read();
            printf!(b"%d ", x as i32);
        }
    }
    {
        let __begin1: Value<Ptr<i32>> = Rc::new(RefCell::new(ints_2.with(|v| v.decay())));
        let __end1: Value<Ptr<i32>> = Rc::new(RefCell::new(
            ints_2.with(|v| v.decay()).offset((5_i64) as isize),
        ));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut x: i32 = (*__begin1.borrow()).read();
            printf!(b"%d ", x);
        }
    }
    printf!(
        b"%zu %d %d %d\n",
        (::std::mem::size_of::<[i32; 5]>() as usize)
            .wrapping_div(::std::mem::size_of::<i32>() as usize),
        p.b[(3) as usize] as i32,
        p.b[(4) as usize] as i32,
        p.n
    );
    let mut a: A = A {
        a: Box::<[_]>::from([
            47, 47, 32, 67, 111, 112, 121, 114, 105, 103, 104, 116, 32, 40, 99, 41, 32, 50, 48, 50,
            50, 45, 112, 114, 101, 115, 101, 110, 116, 32, 73, 78, 69, 83, 67, 45, 73, 68, 46, 10,
        ]),
    };
    printf!(b"%d\n", { sum_0((a).clone(),) });
    0
}
pub fn __cpp2rust_init_globals() {
    let _ = raw_1.with(|_| ());
    let _ = ints_2.with(|_| ());
}
