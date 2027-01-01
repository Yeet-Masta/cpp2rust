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
pub struct G {
    pub a: [i32; 3],
    pub b: [[i32; 3]; 2],
}
pub unsafe fn sum_0(mut p: *const i32, mut e: *const i32) -> i32 {
    let mut s: i32 = 0;
    'loop_: while ((p) != (e)) {
        s += (*p.postfix_inc());
    }
    return s;
}
pub fn main() {
    let mut args: Vec<Vec<u8>> = std::env::args()
        .map(|arg| arg.as_bytes().to_vec())
        .collect();
    args.iter_mut().for_each(|v| v.push(0));
    let mut argv: Vec<*mut libc::c_char> = args
        .iter()
        .map(|arg| arg.as_ptr() as *mut libc::c_char)
        .collect();
    argv.push(::std::ptr::null_mut());
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0((argv.len() - 1) as i32, argv.as_mut_ptr()) as i32)
    }
}
unsafe fn main_0(mut argc: i32, mut _a1: *mut *mut libc::c_char) -> i32 {
    let mut a: [i32; 3] = [1, 2, 3];
    let mut n: i32 = ((argc) + (2));
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        ({
            let _p: *const i32 = (a.as_mut_ptr()).cast_const();
            let _e: *const i32 = (a.as_mut_ptr().offset((3) as isize) as *mut i32).cast_const();
            sum_0(_p, _e)
        }),
        ({
            let _p: *const i32 = (a.as_mut_ptr()).cast_const();
            let _e: *const i32 = (a.as_mut_ptr().offset((n) as isize) as *mut i32).cast_const();
            sum_0(_p, _e)
        }),
    );
    let mut m: [[i32; 3]; 2] = [[1, 2, 3], [4, 5, 6]];
    let mut k: i32 = ((argc) + (1));
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        ({
            let _p: *const i32 = (m[(1) as usize].as_mut_ptr()).cast_const();
            let _e: *const i32 = (m.as_mut_ptr().offset((k) as isize) as *mut i32).cast_const();
            sum_0(_p, _e)
        }),
        ({
            let _p: *const i32 = (&mut m[(1) as usize][(0) as usize] as *mut i32).cast_const();
            let _e: *const i32 = ((m.as_mut_ptr().offset((k) as isize) as *mut i32)
                .offset((0) as isize) as *mut i32)
                .cast_const();
            sum_0(_p, _e)
        }),
        ({
            let _p: *const i32 = (m[(1) as usize].as_mut_ptr()).cast_const();
            let _e: *const i32 =
                (m[(1) as usize].as_mut_ptr().offset((n) as isize) as *mut i32).cast_const();
            sum_0(_p, _e)
        }),
    );
    let mut g: G = G {
        a: [1, 2, 3],
        b: [[4, 5, 6], [7, 8, 9]],
    };
    let mut q: *mut G = (&mut g as *mut G);
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        ({
            let _p: *const i32 = (g.a.as_mut_ptr()).cast_const();
            let _e: *const i32 = (g.a.as_mut_ptr().offset((n) as isize) as *mut i32).cast_const();
            sum_0(_p, _e)
        }),
        ({
            let _p: *const i32 = ((*q).b[(1) as usize].as_mut_ptr()).cast_const();
            let _e: *const i32 =
                ((*q).b.as_mut_ptr().offset((k) as isize) as *mut i32).cast_const();
            sum_0(_p, _e)
        }),
        ({
            let _p: *const i32 = (&mut (*q).b[(1) as usize][(0) as usize] as *mut i32).cast_const();
            let _e: *const i32 = (((*q).b.as_mut_ptr().offset((k) as isize) as *mut i32)
                .offset((0) as isize) as *mut i32)
                .cast_const();
            sum_0(_p, _e)
        }),
    );
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
