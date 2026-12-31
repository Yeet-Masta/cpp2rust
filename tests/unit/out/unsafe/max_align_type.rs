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
pub union Al {
    pub a: [u128; 2],
    pub c: [libc::c_char; 32],
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct R {
    pub n: i32,
    pub m: [u128; 2],
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut u: Al = <Al>::default();
    u.c[(0) as usize] = (3 as libc::c_char);
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (u.c[(0) as usize] as i32),
        (((::std::mem::size_of::<Al>()) >= (32_usize)) as i32),
    );
    let mut r: R = R { n: 4, m: [0; 2] };
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (r.n),
    );
    let mut p: *mut [u128; 2] = (c_malloc((::std::mem::size_of::<[u128; 2]>())) as *mut [u128; 2]);
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((((p as usize).wrapping_rem(8_usize)) == (0_usize)) as i32),
    );
    c_free((p as *mut ::libc::c_void));
    let mut a: *mut ::libc::c_void = ((&mut r as *mut R) as *mut ::libc::c_void);
    let mut b: *mut ::libc::c_void = ((&mut r.n as *mut i32) as *mut ::libc::c_void);
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((a) == (b)) as i32),
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
