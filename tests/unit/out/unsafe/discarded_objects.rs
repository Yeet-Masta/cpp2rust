#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn sum_0(mut p: *mut [i32; 0], mut n: i32) -> i32 {
    let mut s: i32 = 0;
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (n) {
            'for_body: {
                s += *(*p).as_mut_ptr().add((i) as usize);
            }
            i.postfix_inc();
        }
    }
    return s;
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct row {
    pub cells: *mut [i32; 0],
}
pub unsafe fn fill_1(mut p: *mut [i32; 0], mut n: i32) {
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (n) {
            'for_body: {
                (*(*p).as_mut_ptr().add((i) as usize)) = (i) * (i);
            }
            i.postfix_inc();
        }
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: [i32; 4] = [1, 2, 3, 4];
    let mut p: *mut [i32; 0] = (&mut a as *mut [i32; 4]) as *mut [i32; 0];
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        sum_0((&mut a as *mut [i32; 4]) as *mut [i32; 0], 4),
        *(*p).as_mut_ptr().add((2) as usize),
    );
    fill_1(p, 4);
    let mut r: row = row {
        cells: ((&mut a as *mut [i32; 4]) as *mut [i32; 0]),
    };
    let mut q: *mut i32 = (*r.cells).as_mut_ptr();
    libc::printf(
        (c"%d %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        *q.offset((3) as isize),
        *(*r.cells).as_mut_ptr().add((2) as usize),
        ((p) == ((&mut a as *mut [i32; 4]) as *mut [i32; 0])) as i32,
    );
    let mut e: *mut i32 = (*p).as_mut_ptr().add((1) as usize);
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        *e,
    );
    let mut back: *mut [i32; 4] = p as *mut [i32; 4];
    libc::printf(
        (c"%zu %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ::std::mem::size_of::<[i32; 4]>(),
        (*back)[(3) as usize],
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
