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
pub union a8_t_union {
    pub v: [u8; 88],
    pub a: i64,
}
pub unsafe fn one_0() {
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut dst_1))
            .v
            .as_mut_ptr()
            .offset((8) as isize)
            .offset((1) as isize) as *mut ::libc::c_void) as *mut u8;
        for offset in 0..(3_usize) {
            *byte_0.offset(offset as isize) = (0) as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut dst_1))
            .v
            .as_mut_ptr()
            .offset((8) as isize)
            .offset((1) as isize) as *mut ::libc::c_void)
    };
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (16) {
            'for_body: {
                libc::printf(
                    (c"%x ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut dst_1)).v[(i) as usize] as i32,
                );
            }
            i.postfix_inc();
        }
    }
    libc::puts((c"".as_ptr().cast_mut()).cast_const());
}
static mut dst_1: std::cell::LazyCell<a8_t_union> = std::cell::LazyCell::new(|| unsafe {
    a8_t_union {
        v: [
            170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8,
            170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8,
            170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8,
            170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8,
            170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8,
            170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8,
            170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8,
            170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8,
        ],
    }
});
pub unsafe fn foo_2(mut p1: i32, mut p2: i16) -> i32 {
    return (p1) / (p2 as i32);
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    one_0();
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        foo_2(7, {
            0;
            35536_i32
        } as i16),
    );
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (62004_i32 as libc::c_char) as i32,
        (-70000_i32 as i16) as i32,
    );
    let mut s: u16 = 4464_u16;
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        s as i32,
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
