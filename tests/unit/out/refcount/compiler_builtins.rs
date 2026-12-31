extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn f_0(mut x: i32) -> i32 {
    switch!(match x {
        __v if __v == 1 => {
            return 2;
        }
        _ => {
            unreachable!();
        }
    });
    panic!("ub: non-void function does not return a value")
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let __frame = ::libcc2rs::Frame::default();
    printf!(
        b"%d %d %d ",
        (8_u32).trailing_zeros() as i32,
        (16_u64).trailing_zeros() as i32,
        (32_u64).trailing_zeros() as i32
    );
    printf!(
        b"%d %d %d ",
        (8_u32).leading_zeros() as i32,
        (16_u64).leading_zeros() as i32,
        (32_u64).leading_zeros() as i32
    );
    printf!(
        b"%d %d %d ",
        (7_u32).count_ones() as i32,
        (255_u64).count_ones() as i32,
        (!0_u64).count_ones() as i32
    );
    printf!(
        b"%d %d %d ",
        ((7_u32).count_ones() % 2) as i32,
        ((3_u64).count_ones() % 2) as i32,
        ((1_u64).count_ones() % 2) as i32
    );
    printf!(
        b"%d %d %d ",
        {
            let __x: i32 = (0);
            if __x == 0 {
                0
            } else {
                __x.trailing_zeros() as i32 + 1
            }
        },
        {
            let __x: i64 = (4_i64);
            if __x == 0 {
                0
            } else {
                __x.trailing_zeros() as i32 + 1
            }
        },
        {
            let __x: i64 = (8_i64);
            if __x == 0 {
                0
            } else {
                __x.trailing_zeros() as i32 + 1
            }
        }
    );
    printf!(
        b"%x %x %llx ",
        (((4660_u16).swap_bytes()) as i32),
        (305419896_u32).swap_bytes(),
        (((1_u64).swap_bytes()) as u64)
    );
    printf!(
        b"%d ",
        ((-1_i32) ^ ((-1_i32) >> (i32::BITS - 1))).leading_zeros() as i32 - 1
    );
    printf!(
        b"%zu %d %d ",
        (Ptr::<i8>::from_string_literal(b"abc"))
            .to_c_string_iterator()
            .count(),
        (({
            let mut __it1 = (Ptr::<i8>::from_string_literal(b"a")).to_c_string_iterator();
            let mut __it2 = (Ptr::<i8>::from_string_literal(b"b")).to_c_string_iterator();
            loop {
                let __c1 = __it1.next();
                let __c2 = __it2.next();
                if __c1 != __c2 {
                    break (__c1.unwrap_or(0) as u8 as i32) - (__c2.unwrap_or(0) as u8 as i32);
                }
                if __c1.is_none() {
                    break 0;
                }
            }
        } < 0) as i32),
        ((Ptr::<i8>::from_string_literal(b"a")).to_any()).memcmp(
            &((Ptr::<i8>::from_string_literal(b"a")).to_any()),
            (1_usize)
        )
    );
    let b: Value<Box<[i8]>> = Rc::new(RefCell::new((0..8).map(|_| 0_i8).collect::<Box<[i8]>>()));
    {
        let mut __tmp_0 = { (b.decay()).to_any() };
        (__tmp_0).memset(('x' as i32) as u8, (7_usize));
        ((__tmp_0).clone())
    };
    (*b.borrow_mut())[(7) as usize] = 0_i8;
    printf!(b"%s ", b.decay());
    {
        let mut __tmp_1 = { (b.decay().offset((1) as isize)).to_any() };
        (__tmp_1).memcpy(&((b.decay()).to_any()), (3_usize));
        ((__tmp_1).clone())
    };
    {
        let mut __tmp_2 = { b.decay() };
        let mut __s = (Ptr::<i8>::from_string_literal(b"hey")).to_c_u8_bytes();
        __s.push(0);
        (__tmp_2).write_c_bytes(&__s);
        ((__tmp_2).clone())
    };
    printf!(b"%s ", b.decay());
    printf!(b"%d ", ({ f_0(1,) }));
    printf!(
        b"%d %d %d ",
        (0_f64).is_nan() as i32,
        (1_f64).is_infinite() as i32,
        (-4_i32).wrapping_abs()
    );
    printf!(
        b"%g %g %g ",
        (-1.5_f64).abs(),
        f64::INFINITY,
        (4_f64).sqrt()
    );
    printf!(b"%d ", 1);
    printf!(b"%d ", 1);
    printf!(b"%d ", 5);
    let mut e: i32 = ((1_i64 as usize) as i32);
    if ((((!(!(e == 1)) as i32) as i64) as usize) != 0) {
        printf!(b"y ");
    }
    {
        let _ = (b.decay()).to_any();
    };
    printf!(b"%d ", (((-1_f64).is_sign_negative() as i32 != 0) as i32));
    printf!(b"%g ", (2_f64).copysign((-1_f64)));
    let mut q: Ptr<i32> = __frame.alloca(8_usize).reinterpret_cast::<i32>();
    elem!(q, 1).write(3);
    printf!(b"%d ", (elem!(q, 1).read()));
    printf!(
        b"%d %d ",
        (1_u32).rotate_left((4_u32)),
        (((1_u8).rotate_right((1_u8) as u32)) as i32)
    );
    printf!(b"%x\n", (((1_u8).reverse_bits()) as i32));
    printf!(b"%d\n", 3);
    let mut z: Ptr<i32> = (q).clone().reinterpret_cast::<i32>();
    printf!(b"%d\n", (elem!(z, 1).read()));
    ();
    printf!(
        b"%d\n",
        ((1_f64).is_finite() as i32 + ((2_f64) > (1_f64)) as i32)
    );
    if !(e != 0) {
        std::process::abort();
    }
    0
}
pub fn __cpp2rust_init_globals() {}
