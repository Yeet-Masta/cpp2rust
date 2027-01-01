#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn count11_0() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut calls_1)).postfix_inc();
}
static mut calls_1: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 11 });
pub unsafe fn count12_2() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut calls_3)).postfix_inc();
}
static mut calls_3: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 12 });
pub unsafe fn count13_4() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut calls_5)).postfix_inc();
}
static mut calls_5: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 13 });
pub unsafe fn count21_6() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut calls_7)).postfix_inc();
}
static mut calls_7: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 21 });
pub unsafe fn count22_8() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut calls_9)).postfix_inc();
}
static mut calls_9: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 22 });
pub unsafe fn count23_10() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut calls_11)).postfix_inc();
}
static mut calls_11: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 23 });
#[repr(C, align(8))]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union U {
    pub all: i32,
    pub low: [u8; 1],
    pub mid: [u8; 2],
    pub big: [u8; 5],
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union V {
    __empty: u8,
}
#[repr(C, align(4))]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union W {
    pub a: [u8; 2],
}
pub static mut w_12: std::cell::LazyCell<W> = std::cell::LazyCell::new(|| unsafe {
    W {
        a: [0_u8; 2].with_bits::<u32>(0, 9, 511_u32),
    }
});
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct A8_struct {
    pub c: [libc::c_char; 8],
}
pub static mut pad0_13: std::cell::LazyCell<libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { 0 as libc::c_char });
pub static mut a8_14: std::cell::LazyCell<libcc2rs::Aligned<A8_struct, libcc2rs::Align8>> =
    std::cell::LazyCell::new(|| unsafe { libcc2rs::Aligned::new(<A8_struct>::default()) });
pub static mut buf_15: std::cell::LazyCell<
    libcc2rs::Aligned<[libc::c_char; 3], libcc2rs::Align64>,
> = std::cell::LazyCell::new(|| unsafe { libcc2rs::Aligned::new([0 as libc::c_char; 3]) });
pub unsafe fn sum_16(mut n: i32, __args: Box<[VaArg]>) -> i32 {
    let mut lists: [*const VaArg; 2] = [::std::ptr::null(); 2];
    let mut p: *mut *const VaArg = lists.as_mut_ptr();
    lists[(0) as usize] = __args.as_ptr();
    let mut s: i32 = 0;
    'loop_: while n.postfix_dec() != 0 {
        s += (*p).arg::<i32>();
    }
    let _ = p.postfix_inc();
    return ((s) * (10))
        + ((((p as usize)
            .wrapping_sub(lists.as_mut_ptr() as usize)
            .cast_signed()
            / ::std::mem::size_of::<*const VaArg>().cast_signed()) as i64) as i32);
}
pub unsafe fn vla_17(mut a: i32, mut b: *mut i32, mut c: i32, mut d: *mut i32) -> i32 {
    let _ = a.postfix_inc();
    let _ = c.postfix_inc();
    return ((a) * (10)) + (c);
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    count11_0();
    count11_0();
    count12_2();
    libc::printf(
        (c"%d %d %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        count11_0(),
        count12_2(),
        count13_4(),
        count21_6(),
    );
    let mut u: U = U { all: 74565 };
    libc::printf(
        (c"%d %u\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        u.low.bits::<i32>(0, 3),
        u.mid.bits::<u32>(0, 12) as i32,
    );
    match ({ 2 }, &mut (u.low)) {
        (__tmp_0, __tmp_1) => {
            (*__tmp_1).set_bits::<i32>(0, 3, __tmp_0);
        }
    };
    match ({ 1 }, &mut (u.mid)) {
        (__tmp_2, __tmp_3) => {
            (*__tmp_3).set_bits::<u32>(
                0,
                12,
                (((*__tmp_3).bits::<u32>(0, 12) as i32) + __tmp_2) as u32,
            );
        }
    };
    libc::printf(
        (c"%x %d %u %zu\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        u.all,
        u.low.bits::<i32>(0, 3),
        u.mid.bits::<u32>(0, 12) as i32,
        ::std::mem::size_of::<U>(),
    );
    let mut t: U = U {
        low: [0_u8; 1].with_bits::<i32>(0, 3, -1_i32),
    };
    libc::printf(
        (c"%d %zu %u %zu\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        t.low.bits::<i32>(0, 3),
        ::std::mem::size_of::<V>(),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut w_12))
            .a
            .bits::<u32>(0, 9) as i32,
        ::std::mem::size_of::<W>(),
    );
    let mut x: i32 = 5;
    if (libc::strlen(
        (c"hello".as_ptr().cast_mut().offset(
            ({
                x.postfix_inc();
                1_i32
            }) as isize,
        ))
        .cast_const(),
    )) != (4_usize)
    {
        libc::puts((c"bad".as_ptr().cast_mut()).cast_const());
    }
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        x,
    );
    let mut l8: libcc2rs::Aligned<A8_struct, libcc2rs::Align8> =
        libcc2rs::Aligned::new(<A8_struct>::default());
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((&raw mut (*&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut a8_14)).value)
            as *mut A8_struct) as usize)
            .wrapping_rem(8_usize)) as i32,
        (((&mut l8.value as *mut A8_struct) as usize).wrapping_rem(8_usize)) as i32,
    );
    (*&mut (*libcc2rs::get_lazy(&raw mut buf_15)).value)[(1) as usize] =
        ('b' as i32) as libc::c_char;
    libc::printf(
        (c"%c\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (*&mut (*libcc2rs::get_lazy(&raw mut buf_15)).value)[(1) as usize] as i32,
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        sum_16(3, Box::new([(1).into(), (2).into(), (3).into()])),
    );
    let mut e: [i32; 10] = [0_i32; 10];
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        {
            let _b: *mut i32 = e.as_mut_ptr();
            let _d: *mut i32 = e.as_mut_ptr();
            vla_17(1, _b, 1, _d)
        },
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const w_12);
    std::cell::LazyCell::force(&*&raw const pad0_13);
    std::cell::LazyCell::force(&*&raw const a8_14);
    std::cell::LazyCell::force(&*&raw const buf_15);
}
