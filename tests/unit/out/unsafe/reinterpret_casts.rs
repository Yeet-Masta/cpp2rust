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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct P {
    pub x: i32,
    pub y: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Q {
    pub v: [i32; 2],
}
pub unsafe fn inc_0(mut a: i32) -> i32 {
    return ((a) + (1));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut ps: [P; 2] = [P { x: 1, y: 2 }, P { x: 3, y: 4 }];
    let mut grid: [[i32; 3]; 2] = [[1, 2, 3], [4, 5, 6]];
    let mut i: *mut i32 = (ps.as_mut_ptr() as *mut i32);
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (*i.offset((3) as isize)),
    );
    let mut g: *mut i32 = ((&mut grid as *mut [[i32; 3]; 2]) as *mut i32);
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (*g.offset((1) as isize)),
    );
    let mut h: *mut i32 = (grid.as_mut_ptr() as *mut i32);
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (*h.offset((2) as isize)),
    );
    let mut row: *mut [i32; 3] =
        ((&mut grid[(1) as usize][(0) as usize] as *mut i32) as *mut i32 as *mut [i32; 3]);
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        ((*row)[(1) as usize]),
    );
    let mut q: *mut Q = ((&mut ps[(1) as usize] as *mut P) as *mut P as *mut Q);
    (*q).v[(1) as usize] = 9;
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (ps[(1) as usize].y),
    );
    let mut f: *mut ::libc::c_void = std::mem::transmute::<
        Option<unsafe fn(i32) -> i32>,
        *mut ::libc::c_void,
    >(Some(inc_0 as unsafe fn(i32) -> i32));
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        ((std::mem::transmute::<*mut ::libc::c_void, Option<unsafe fn(i32) -> i32>>(f)).unwrap()(
            4,
        )),
    );
    let mut n: *const ::libc::c_void = (std::ptr::null() as *const ::libc::c_void);
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (((n).is_null()) as i32),
    );
    let mut pp: *mut *mut ::libc::c_void = ((&mut i as *mut *mut i32) as *mut *mut ::libc::c_void);
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (((*pp) == (ps.as_mut_ptr() as *mut ::libc::c_void)) as i32),
    );
    let mut u: usize = (i as usize);
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (*((u).wrapping_add(4_usize) as *mut i32)),
    );
    let mut b: *const u8 = ((&mut ps[(0) as usize].y as *mut i32) as *const u8);
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        ((*b.offset((0) as isize)) as i32),
    );
    let mut self_: *mut ::libc::c_void = f;
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (((self_) == (f)) as i32),
    );
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
