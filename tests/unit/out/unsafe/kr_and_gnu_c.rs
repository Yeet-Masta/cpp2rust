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
pub struct trait_struct {
    pub fn_: i32,
    pub impl_: i32,
    pub match_: i32,
}
pub static mut cut_0: std::cell::LazyCell<[libc::c_char; 3]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::transmute(*b"abc") });
pub static mut calls_1: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub unsafe fn count_2() -> i32 {
    return *(*std::cell::LazyCell::force_mut(&mut *&raw mut calls_1)).prefix_inc();
}
pub unsafe fn find_3(mut values: *const i32, mut n: i32, mut wanted: i32) -> i32 {
    return {
        let mut __value = 0_i32;
        let mut i: i32 = 0_i32;
        let mut found: i32 = 0_i32;
        goto_block!({
            '__entry: {
                i = 0;
                found = -1_i32;
            }
            'again: {
                if (i) < (n) {
                    if (*values.offset((i) as isize)) == (wanted) {
                        found = i;
                        goto!('done);
                    }
                    i.postfix_inc();
                    goto!('again);
                }
            }
            'done: {
                __value = found;
            }
        });
        __value
    };
}
pub unsafe fn multiply_4(
    mut a: ::libcc2rs::Complex<i32>,
    mut b: ::libcc2rs::Complex<i32>,
) -> ::libcc2rs::Complex<i32> {
    return (a) * (b);
}
pub unsafe fn old_5(mut a: i32, mut b: libc::c_char) -> i32 {
    return (a) + (b as i32);
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut self_: trait_struct = trait_struct {
        fn_: 1,
        impl_: 2,
        match_: 3,
    };
    let mut type_: i32 = (self_.fn_) + (self_.impl_);
    let mut mod_: i32 = self_.match_;
    libc::printf(
        (c"%d %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        type_,
        mod_,
        ((type_) * (10)) + (mod_),
    );
    libc::printf(
        (c"%.3s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (*std::cell::LazyCell::force_mut(&mut *&raw mut cut_0)).as_mut_ptr(),
    );
    let mut values: [i32; 4] = [4, 8, 15, 16];
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        find_3((values.as_mut_ptr()).cast_const(), 4, 15),
        find_3((values.as_mut_ptr()).cast_const(), 4, 5),
    );
    let mut z: ::libcc2rs::Complex<i32> = multiply_4(
        (<::libcc2rs::Complex<i32> as ::libcc2rs::CastFrom<i32>>::cast_from(1))
            + (::libcc2rs::Complex::new(0 as i32, 2)),
        (<::libcc2rs::Complex<i32> as ::libcc2rs::CastFrom<i32>>::cast_from(3))
            - (::libcc2rs::Complex::new(0 as i32, 1)),
    );
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (z).re,
        (z).im,
    );
    if (count_2() != 0) || (true) {
        count_2();
    }
    if {
        count_2();
        0_i32
    } != 0
    {
        libc::puts((c"never".as_ptr().cast_mut()).cast_const());
    }
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        *std::cell::LazyCell::force_mut(&mut *&raw mut calls_1),
    );
    let mut unused: i32 = 3;
    ::libcc2rs::atomic_fence();
    ::libcc2rs::atomic_fence();
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        unused,
        old_5(1, ('a' as i32) as libc::c_char),
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const cut_0);
    std::cell::LazyCell::force(&*&raw const calls_1);
}
