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
pub union A {
    pub v: [u8; 8],
    pub a: i64,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union B {
    pub m: [[i16; 3]; 2],
    pub k: i32,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct anon_0 {
    pub x: i32,
    pub y: i32,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union C {
    pub p: [anon_0; 2],
    pub c: libc::c_char,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union D {
    pub v: [u8; 8],
    pub a: i64,
}
pub static mut gd_1: std::cell::LazyCell<D> = std::cell::LazyCell::new(|| unsafe {
    D {
        v: [1_u8, 2_u8, 3_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8],
    }
});
pub static mut gb_2: std::cell::LazyCell<B> = std::cell::LazyCell::new(|| unsafe {
    B {
        m: [[1_i16, 2_i16, 3_i16], [4_i16, 5_i16, 6_i16]],
    }
});
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: A = A {
        v: [1_u8, 2_u8, 3_u8, 0_u8, 0_u8, 9_u8, 0_u8, 0_u8],
    };
    let mut b: B = B {
        m: [[1_i16, 2_i16, 3_i16], [4_i16, 5_i16, 6_i16]],
    };
    let mut c: C = C {
        p: [anon_0 { x: 1, y: 2 }, anon_0 { x: 3, y: 4 }],
    };
    let mut s: anon_3 = anon_3 {
        s: std::mem::transmute(*b"hello\0"),
    };
    libc::printf(
        (c"%lx %d %d %s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        a.a,
        b.m[(1) as usize][(2) as usize] as i32,
        c.p[(1) as usize].y,
        s.s.as_mut_ptr(),
    );
    libc::printf(
        (c"%lx %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (*std::cell::LazyCell::force_mut(&mut *&raw mut gd_1)).a,
        (*std::cell::LazyCell::force_mut(&mut *&raw mut gb_2)).m[(1) as usize][(1) as usize] as i32,
    );
    a = A {
        v: [7_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8],
    };
    libc::printf(
        (c"%lx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        a.a,
    );
    return 0;
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union anon_3 {
    pub s: [libc::c_char; 6],
    pub i: i32,
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const gd_1);
    std::cell::LazyCell::force(&*&raw const gb_2);
}
