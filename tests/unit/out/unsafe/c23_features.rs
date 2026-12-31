#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut size_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 4 });
pub type color = u8;
pub const color_red: color = 0;
pub const color_green: color = 200;
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct point {
    pub x: i32,
    pub y: i32,
}
const _: () = assert!(
    ((::std::mem::size_of::<color>()) == (1_usize)),
    "sizeof(enum color) == 1"
);
pub unsafe fn unnamed_1(mut _a0: i32, mut b: i32) -> i32 {
    return b;
}
pub unsafe fn quit_2() {
    libcc2rs::cpp2rust_exit((0));
}
pub unsafe fn variadic_3(__args: Box<[VaArg]>) -> i32 {
    return 3;
}
pub unsafe fn total_4(mut n: i32, __args: Box<[VaArg]>) -> i32 {
    let mut ap: *const VaArg = ::std::ptr::null();
    ap = __args.as_ptr();
    let mut s: i32 = 0;
    'loop_: while (n.postfix_dec() != 0) {
        s += ap.arg::<i32>();
    }
    return s;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut __literal0: i32 = 0_i32;
    let mut i: i32 = 1000000;
    let mut j: i32 = 10;
    let mut k: i32 = 3;
    k += j;
    let mut arr: [i32; 4] = [0_i32; 4];
    let mut t: bool = true;
    let mut p: *mut i32 = std::ptr::null_mut();
    let mut np: *mut ::libc::c_void = std::ptr::null_mut();
    libc::printf(
        (c"%d %d %d %d %d %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (i),
        (j),
        (k),
        (arr[(3) as usize]),
        (t as i32),
        (((p).is_null()) as i32),
        ((true) as i32),
    );
    let mut wide: i64 = ((((1) as i64) << 27) >> 27);
    match ({ 35 }, &mut (wide)) {
        (__tmp_0, __tmp_1) => {
            (*__tmp_1) = ((((*__tmp_1) << (__tmp_0 as i64)) << 27) >> 27);
        }
    };
    let mut small: u8 = (((31) as u8) & 0x1F);
    match ({}, &mut (small)) {
        (_, __tmp_2) => {
            (*__tmp_2) = (((*__tmp_2).wrapping_add(1)) & 0x1F);
        }
    };
    libc::printf(
        (c"%lld %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (wide as i64),
        (small as i32),
    );
    let mut r: i32 = 0_i32;
    libc::printf(
        (c"%d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (::libcc2rs::mul_overflow_unsafe((65536), (65536), (&mut r as *mut i32)) as i32),
    );
    libc::printf(
        (c" %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (r),
    );
    libc::printf(
        (c"%u %u %u %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (1_u32.leading_zeros() as u32),
        (7_u32.count_ones() as u32),
        (9_u32.checked_next_power_of_two().unwrap_or(0)),
        ((8_u32.is_power_of_two()) as i32),
    );
    let mut pt: point = point { x: 0_i32, y: 2 };
    libc::printf(
        (c"%d %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (pt.x),
        (color_green as i32),
        (unnamed_1(1, 2)),
    );
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (variadic_3(Box::new([(1).into(), (c"a".as_ptr().cast_mut()).into()]))),
        (total_4(3, Box::new([(1).into(), (2).into(), (3).into()]))),
    );
    let mut u: *const u8 = ([195 as u8, 169 as u8, 0 as u8].as_ptr().cast_mut()).cast_const();
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((*u.offset((0) as isize)) as i32),
    );
    let mut d: *mut libc::c_char = c_strdup(((c"dup".as_ptr().cast_mut()).cast_const()));
    let mut e: *mut libc::c_char =
        libc::strndup(((c"dupe".as_ptr().cast_mut()).cast_const()), (2_usize));
    libc::printf(
        (c"%s %s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (d),
        (e),
    );
    c_free((d as *mut ::libc::c_void));
    c_free((e as *mut ::libc::c_void));
    switch!(match i {
        __v if __v == 1 => {}
        _ => {}
    });
    let mut q: *mut i32 = (&mut (*{
        __literal0 = 5;
        (&mut __literal0 as *mut i32)
    }) as *mut i32);
    (*q).prefix_inc();
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (*q),
    );
    libc::puts(((c"c23".as_ptr().cast_mut()).cast_const()));
    libc::printf(
        (c"%b %#B\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (5_u32),
        (5_u32),
    );
    quit_2();
    0
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const size_0);
}
