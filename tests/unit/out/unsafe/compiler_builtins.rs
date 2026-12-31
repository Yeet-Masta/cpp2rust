#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn f_0(mut x: i32) -> i32 {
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
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let __frame = ::libcc2rs::Frame::default();
    libc::printf(
        (c"%d %d %d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((8_u32).trailing_zeros() as i32),
        ((16_u64).trailing_zeros() as i32),
        ((32_u64).trailing_zeros() as i32),
    );
    libc::printf(
        (c"%d %d %d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((8_u32).leading_zeros() as i32),
        ((16_u64).leading_zeros() as i32),
        ((32_u64).leading_zeros() as i32),
    );
    libc::printf(
        (c"%d %d %d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((7_u32).count_ones() as i32),
        ((255_u64).count_ones() as i32),
        ((!0_u64).count_ones() as i32),
    );
    libc::printf(
        (c"%d %d %d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((7_u32).count_ones() % 2) as i32),
        (((3_u64).count_ones() % 2) as i32),
        (((1_u64).count_ones() % 2) as i32),
    );
    libc::printf(
        (c"%d %d %d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ({
            let __x: i32 = (0);
            if __x == 0 {
                0
            } else {
                __x.trailing_zeros() as i32 + 1
            }
        }),
        ({
            let __x: i64 = (4_i64);
            if __x == 0 {
                0
            } else {
                __x.trailing_zeros() as i32 + 1
            }
        }),
        ({
            let __x: i64 = (8_i64);
            if __x == 0 {
                0
            } else {
                __x.trailing_zeros() as i32 + 1
            }
        }),
    );
    libc::printf(
        (c"%x %x %llx ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((4660_u16).swap_bytes()) as i32),
        ((305419896_u32).swap_bytes()),
        (((1_u64).swap_bytes()) as u64),
    );
    libc::printf(
        (c"%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((-1_i32) ^ ((-1_i32) >> (i32::BITS - 1))).leading_zeros() as i32 - 1),
    );
    libc::printf(
        (c"%zu %d %d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::strlen(((c"abc".as_ptr().cast_mut()).cast_const()))),
        (((libc::strcmp(
            ((c"a".as_ptr().cast_mut()).cast_const()),
            ((c"b".as_ptr().cast_mut()).cast_const()),
        )) < (0)) as i32),
        ({
            let sa = core::slice::from_raw_parts(
                (c"a".as_ptr().cast_mut() as *const ::libc::c_void) as *const u8,
                (1_usize),
            );
            let sb = core::slice::from_raw_parts(
                (c"a".as_ptr().cast_mut() as *const ::libc::c_void) as *const u8,
                (1_usize),
            );
            let mut diff = 0_i32;
            for (x, y) in sa.iter().zip(sb.iter()) {
                if x != y {
                    diff = (*x as i32) - (*y as i32);
                    break;
                }
            }
            diff
        }),
    );
    let mut b: [libc::c_char; 8] = [(0 as libc::c_char); 8];
    {
        let mut __tmp_0 = { (b.as_mut_ptr() as *mut ::libc::c_void) };
        let byte_0 = (__tmp_0) as *mut u8;
        for offset in 0..(7_usize) {
            *byte_0.offset(offset as isize) = ('x' as i32) as u8;
        }
        (__tmp_0)
    };
    b[(7) as usize] = (0 as libc::c_char);
    libc::printf(
        (c"%s ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (b.as_mut_ptr()),
    );
    {
        let mut __tmp_1 = { (b.as_mut_ptr().offset((1) as isize) as *mut ::libc::c_void) };
        let mut __tmp_2 = { (b.as_mut_ptr() as *const ::libc::c_void) };
        if (3_usize) != 0 {
            ::std::ptr::copy((__tmp_2), (__tmp_1), (3_usize))
        }
        (__tmp_1)
    };
    libc::strcpy(
        (b.as_mut_ptr()),
        ((c"hey".as_ptr().cast_mut()).cast_const()),
    );
    libc::printf(
        (c"%s ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (b.as_mut_ptr()),
    );
    libc::printf(
        (c"%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (f_0(1)),
    );
    libc::printf(
        (c"%d %d %d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((0_f64).is_nan() as i32),
        ((1_f64).is_infinite() as i32),
        ((-4_i32).wrapping_abs()),
    );
    libc::printf(
        (c"%g %g %g ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((-1.5_f64).abs()),
        (f64::INFINITY),
        ((4_f64).sqrt()),
    );
    libc::printf(
        (c"%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (1),
    );
    libc::printf(
        (c"%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (1),
    );
    libc::printf(
        (c"%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (5),
    );
    let mut e: i32 = ((1_i64 as usize) as i32);
    if ((((!(!((e) == (1))) as i32) as i64) as usize) != 0) {
        libc::printf((c"y ".as_ptr().cast_mut()).cast_const() as *const libc::c_char);
    }
    {
        let _ = (b.as_mut_ptr() as *const ::libc::c_void);
    };
    libc::printf(
        (c"%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((((-1_f64).is_sign_negative() as i32) != (0)) as i32),
    );
    libc::printf(
        (c"%g ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((2_f64).copysign((-1_f64))),
    );
    let mut q: *mut i32 = (__frame.alloca_unsafe(8_usize) as *mut i32);
    (*q.offset((1) as isize)) = 3;
    libc::printf(
        (c"%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (*q.offset((1) as isize)),
    );
    libc::printf(
        (c"%d %d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((1_u32).rotate_left((4_u32))),
        (((1_u8).rotate_right((1_u8) as u32)) as i32),
    );
    libc::printf(
        (c"%x\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((1_u8).reverse_bits()) as i32),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (3),
    );
    let mut z: *mut i32 = (q as *mut i32);
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (*z.offset((1) as isize)),
    );
    ();
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((1_f64).is_finite() as i32) + (((2_f64) > (1_f64)) as i32)),
    );
    if !(e != 0) {
        std::process::abort();
    }
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
