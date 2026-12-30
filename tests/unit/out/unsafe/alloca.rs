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
pub struct P {
    pub a: i32,
    pub b: f64,
}
pub unsafe fn sum_0(mut n: i32) -> i32 {
    let __frame = ::libcc2rs::Frame::default();
    let mut a: *mut i32 = (__frame
        .alloca_unsafe((n as usize).wrapping_mul((::std::mem::size_of::<i32>() as usize)))
        as *mut i32);
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (n)) {
            'for_body: {
                (*a.offset((i) as isize)) = ((i) * (i));
            }
            i.postfix_inc();
        }
    }
    let mut s: i32 = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (n)) {
            'for_body: {
                s += (*a.offset((i) as isize));
            }
            i.postfix_inc();
        }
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
    let __frame = ::libcc2rs::Frame::default();
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (sum_0(10)),
    );
    let mut s: *mut libc::c_char = (__frame.alloca_unsafe(20_usize) as *mut libc::c_char);
    libc::strcpy((s), ((c"hello".as_ptr().cast_mut()).cast_const()));
    libc::printf(
        (c"%s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (s),
    );
    let mut p: *mut P = (__frame
        .alloca_unsafe((2_usize).wrapping_mul((::std::mem::size_of::<P>() as usize)))
        as *mut P);
    (*p.offset((1) as isize)).b = 2.5_f64;
    (*p.offset((1) as isize)).a = 3;
    libc::printf(
        (c"%d %g\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((*p.offset((1) as isize)).a),
        ((*p.offset((1) as isize)).b),
    );
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (3)) {
            'for_body: {
                let mut l: *mut i64 =
                    (__frame.alloca_unsafe(::std::mem::size_of::<i64>()) as *mut i64);
                (*l) = (i as i64);
                libc::printf(
                    (c"%ld ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                    (*l),
                );
            }
            i.postfix_inc();
        }
    }
    libc::puts(((c"".as_ptr().cast_mut()).cast_const()));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
