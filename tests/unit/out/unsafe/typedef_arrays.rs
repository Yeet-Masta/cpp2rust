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
pub struct S {
    pub a: i32,
    pub b: i64,
}
pub static mut g_0: std::cell::LazyCell<[S; 2]> =
    std::cell::LazyCell::new(|| unsafe { [<S>::default(); 2] });
pub static mut gi_1: std::cell::LazyCell<[i32; 3]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 3] });
pub static mut gj_2: std::cell::LazyCell<[[i32; 3]; 2]> =
    std::cell::LazyCell::new(|| unsafe { [[0_i32; 3]; 2] });
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct H {
    pub t: [S; 2],
    pub i: [i32; 3],
    pub j: [[i32; 3]; 2],
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut l: [S; 2] = [S { a: 0, b: 0_i64 }, <S>::default()];
    let mut i: [i32; 3] = [0_i32; 3];
    let mut j: [[i32; 3]; 2] = [[0_i32; 3]; 2];
    j[(1) as usize][(2) as usize] = 4;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut g_0))[(1) as usize].a = 2;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut gi_1))[(2) as usize] = 3;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut gj_2))[(1) as usize][(1) as usize] = 5;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut h_3)).t[(1) as usize].b = 6_i64;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut h_3)).i[(2) as usize] = 7;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut h_3)).j[(1) as usize][(2) as usize] = 8;
    l[(1) as usize].a = 9;
    libc::printf(
        (c"%d %d %d %ld %d %d %d %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut g_0))[(1) as usize].a),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut gi_1))[(2) as usize]),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut gj_2))[(1) as usize][(1) as usize]),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut h_3)).t[(1) as usize].b),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut h_3)).i[(2) as usize]),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut h_3)).j[(1) as usize][(2) as usize]),
        (l[(1) as usize].a),
        (i[(2) as usize]),
        (j[(1) as usize][(2) as usize]),
    );
    0
}
static mut h_3: std::cell::LazyCell<H> = std::cell::LazyCell::new(|| unsafe { <H>::default() });
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const g_0);
    std::cell::LazyCell::force(&*&raw const gi_1);
    std::cell::LazyCell::force(&*&raw const gj_2);
}
