#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct packed {
    pub a: u16,
    pub b: i8,
    __bits0: [u8; 1],
}
pub unsafe fn step_0(mut x: u16) -> u16 {
    return (((((x as u32).wrapping_mul((5_u32 as u32))).wrapping_add(1_u32)) as u16) & 0xFFF);
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: u16 = (((4095) as u16) & 0xFFF);
    match ({}, &mut (a)) {
        (_, __tmp_0) => {
            (*__tmp_0) = (((*__tmp_0).wrapping_add(1)) & 0xFFF);
        }
    };
    libc::printf(
        (c"%u ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (a as u32),
    );
    match ({}, &mut (a)) {
        (_, __tmp_1) => {
            (*__tmp_1) = (((*__tmp_1).wrapping_sub(1)) & 0xFFF);
        }
    };
    libc::printf(
        (c"%u ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (a as u32),
    );
    match ({ 10 }, &mut (a)) {
        (__tmp_2, __tmp_3) => {
            (*__tmp_3) = (((((*__tmp_3) as i32) + __tmp_2) as u16) & 0xFFF);
        }
    };
    libc::printf(
        (c"%u ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (a as u32),
    );
    a = (((a).wrapping_neg()) & 0xFFF);
    libc::printf(
        (c"%u ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (a as u32),
    );
    a = ((!a) & 0xFFF);
    libc::printf(
        (c"%u ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (a as u32),
    );
    match ({ 3 }, &mut (a)) {
        (__tmp_4, __tmp_5) => {
            (*__tmp_5) = (((*__tmp_5) << (__tmp_4 as u16)) & 0xFFF);
        }
    };
    libc::printf(
        (c"%u ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (a as u32),
    );
    a = (((((a).wrapping_mul(a)) & 0xFFF).wrapping_sub(((((1) as u16) & 0xFFF) as u16))) & 0xFFF);
    libc::printf(
        (c"%u\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (a as u32),
    );
    let mut b: i8 = ((((100) as i8) << 1) >> 1);
    libc::printf(
        (c"%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (b as i32),
    );
    b = ((((-65_i32) as i8) << 1) >> 1);
    libc::printf(
        (c"%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (b as i32),
    );
    match ({ 2 }, &mut (b)) {
        (__tmp_6, __tmp_7) => {
            (*__tmp_7) = ((((*__tmp_7) >> (__tmp_6 as i8)) << 1) >> 1);
        }
    };
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (b as i32),
    );
    let mut big: u128 = (((1) as u128) & 0xFFFFFFFFFFFFFFFFFFFFFFFFF);
    match ({ 99 }, &mut (big)) {
        (__tmp_8, __tmp_9) => {
            (*__tmp_9) = (((*__tmp_9) << (__tmp_8 as u128)) & 0xFFFFFFFFFFFFFFFFFFFFFFFFF);
        }
    };
    match (
        {
            (((big).wrapping_sub((((1) as u128) & 0xFFFFFFFFFFFFFFFFFFFFFFFFF)))
                & 0xFFFFFFFFFFFFFFFFFFFFFFFFF)
        },
        &mut (big),
    ) {
        (__tmp_10, __tmp_11) => {
            (*__tmp_11) = (((*__tmp_11).wrapping_add(__tmp_10)) & 0xFFFFFFFFFFFFFFFFFFFFFFFFF);
        }
    };
    libc::printf(
        (c"%llx %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((big) >> (64)) as u64),
        (big as u64),
    );
    match (
        { (((1) as u128) & 0xFFFFFFFFFFFFFFFFFFFFFFFFF) },
        &mut (big),
    ) {
        (__tmp_12, __tmp_13) => {
            (*__tmp_13) = (((*__tmp_13).wrapping_add(__tmp_12)) & 0xFFFFFFFFFFFFFFFFFFFFFFFFF);
        }
    };
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((big) == (((0) as u128) & 0xFFFFFFFFFFFFFFFFFFFFFFFFF)) as i32),
    );
    let mut s: packed = packed {
        a: (((4000) as u16) & 0xFFF),
        b: ((((-3_i32) as i8) << 1) >> 1),
        __bits0: [0u8; 1].with_bits::<u8>(0, 2, (((3) as u8) & 0x7)),
    };
    match ({ 200 }, &mut (s.a)) {
        (__tmp_14, __tmp_15) => {
            (*__tmp_15) = (((((*__tmp_15) as i32) + __tmp_14) as u16) & 0xFFF);
        }
    };
    match ({ 1 }, &mut (s.b)) {
        (__tmp_16, __tmp_17) => {
            (*__tmp_17) = ((((((*__tmp_17) as i32) - __tmp_16) as i8) << 1) >> 1);
        }
    };
    libc::printf(
        (c"%u %d %u\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (s.a as u32),
        (s.b as i32),
        (s.__bits0.bits::<u8>(0, 2) as u32),
    );
    let mut list: [u16; 3] = [
        (((1) as u16) & 0xFFF),
        (((2) as u16) & 0xFFF),
        (((4095) as u16) & 0xFFF),
    ];
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (3)) {
            'for_body: {
                list[(i) as usize] = step_0(list[(i) as usize]);
            }
            i.prefix_inc();
        }
    }
    let mut p: *mut u16 = (&mut list[(2) as usize] as *mut u16);
    match ({ 1 }, &mut (*p)) {
        (__tmp_18, __tmp_19) => {
            (*__tmp_19) = (((((*__tmp_19) as i32) - __tmp_18) as u16) & 0xFFF);
        }
    };
    libc::printf(
        (c"%u %u %u\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (list[(0) as usize] as u32),
        (list[(1) as usize] as u32),
        ((*p) as u32),
    );
    let mut lit: i8 = 5_i8;
    let mut ulit: u8 = 13_u8;
    libc::printf(
        (c"%zu %zu %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (::std::mem::size_of::<u16>()),
        (::std::mem::size_of::<i128>()),
        (((lit) + ((((1_i8) as i8) << 4) >> 4)) as i32),
        ((((ulit).wrapping_mul((((2_u8) as u8) & 0xF))) & 0xF) as i32),
    );
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((a as i32) > (5)) as i32),
        ((((((5) as u16) & 0xFFF) as i32) == (5)) as i32),
    );
    switch!(match list[(0) as usize] {
        __v if __v == (((6) as u16) & 0xFFF) => {
            libc::puts(((c"six".as_ptr().cast_mut()).cast_const()));
            break;
        }
        _ => {
            libc::puts(((c"other".as_ptr().cast_mut()).cast_const()));
        }
    });
    let mut d: f64 = (a as f64);
    let mut from: u16 = (99.5_f64 as u16);
    libc::printf(
        (c"%g %u %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (d),
        (from as u32),
        (((8388608) >= (128)) as i32),
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
