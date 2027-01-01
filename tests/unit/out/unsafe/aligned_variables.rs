#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut buffer_0: std::cell::LazyCell<
    libcc2rs::Aligned<[libc::c_char; 3], libcc2rs::Align64>,
> = std::cell::LazyCell::new(|| unsafe { libcc2rs::Aligned::new([0 as libc::c_char; 3]) });
pub static mut global_1: std::cell::LazyCell<libcc2rs::Aligned<i32, libcc2rs::Align32>> =
    std::cell::LazyCell::new(|| unsafe { libcc2rs::Aligned::new(7) });
pub unsafe fn sum_2(mut p: *const i32, mut n: i32) -> i32 {
    let mut s: i32 = 0;
    'loop_: while n.postfix_dec() != 0 {
        s += *p.postfix_inc();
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
    let mut values: libcc2rs::Aligned<[i32; 5], libcc2rs::Align32> =
        libcc2rs::Aligned::new([1, 2, 3, 4, 5]);
    let mut d: libcc2rs::Aligned<f64, libcc2rs::Align128> = libcc2rs::Aligned::new(1.5_f64);
    values.value[(2) as usize] +=
        (*&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut global_1)).value).postfix_inc();
    (*&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut calls_3)).value).postfix_inc();
    (*&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut buffer_0)).value)[(1) as usize] =
        'x' as libc::c_char;
    d.value *= 2_f64;
    let mut p: *mut f64 = &mut d.value as *mut f64;
    (*p) += 1_f64;
    {
        let mut __begin1: *mut i32 = values.value.as_mut_ptr();
        let mut __end1: *mut i32 = values.value.as_mut_ptr().offset((5_i64) as isize);
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let v: *mut i32 = &mut (*__begin1);
            (*v).postfix_inc();
        }
    }
    libc::printf(
        c"%d %d %d %c %g\n".as_ptr() as *const libc::c_char,
        sum_2((values.value.as_mut_ptr()).cast_const(), 5),
        *&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut global_1)).value,
        *&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut calls_3)).value,
        (*&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut buffer_0)).value)[(1) as usize]
            as i32,
        d.value,
    );
    libc::printf(
        c"%zu %zu\n".as_ptr() as *const libc::c_char,
        ::std::mem::align_of::<i32>(),
        ::std::mem::size_of::<[i32; 5]>(),
    );
    return 0;
}
static mut calls_3: std::cell::LazyCell<libcc2rs::Aligned<i32, libcc2rs::Align64>> =
    std::cell::LazyCell::new(|| unsafe { libcc2rs::Aligned::new(2) });
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const buffer_0);
    std::cell::LazyCell::force(&*&raw const global_1);
}
