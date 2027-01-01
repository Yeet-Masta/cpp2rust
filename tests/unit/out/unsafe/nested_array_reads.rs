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
pub struct anon_0 {
    pub x: i32,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct s {
    pub a: [[i32; 4]; 3],
    pub p: [[*mut i32; 2]; 2],
    pub q: [[anon_0; 3]; 2],
    pub k: i32,
}
pub unsafe fn f_1(mut s: *mut s, mut i: i32) -> i32 {
    return ((((((*s).a[(1) as usize][(i) as usize]) + (*(*s).p[(1) as usize][(1) as usize]))
        + ((*s).q[(1) as usize][(2) as usize].x))
        + ((*s).a[(i) as usize][(0) as usize].postfix_inc()))
        + ({
            (*s).a[(0) as usize][(1) as usize] += 2;
            (*s).a[(0) as usize][(1) as usize]
        }));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut v: s = s {
        a: [[1, 2, 3, 4], [5, 6, 7, 8], [0; 4]],
        p: std::array::from_fn::<_, 2, _>(|_| Default::default()),
        q: std::array::from_fn::<_, 2, _>(|_| Default::default()),
        k: 0_i32,
    };
    v.k = 9;
    v.p[(1) as usize][(1) as usize] = (&mut v.k as *mut i32);
    v.q[(1) as usize][(2) as usize].x = 3;
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (f_1((&mut v as *mut s), 2)),
    );
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
