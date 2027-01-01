#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn overlap_0(
    mut a: *const libc::c_char,
    mut b: *const libc::c_char,
    mut n: usize,
) -> i32 {
    let mut d: isize = (((a as usize).wrapping_sub(b as usize).cast_signed()
        / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64
        as isize);
    return ((((d) > (-(n as isize))) && ((d) < (n as isize))) as i32);
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct S {
    pub k: i32,
    pub buf: [libc::c_char; 32],
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: *mut libc::c_char = (c_malloc((64_usize)) as *mut libc::c_char);
    let mut b: *mut libc::c_char = (c_malloc((64_usize)) as *mut libc::c_char);
    let mut c: [libc::c_char; 64] = [(0 as libc::c_char); 64];
    let mut s: S = <S>::default();
    libc::printf(
        (c"%d %d %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (overlap_0((a).cast_const(), (b).cast_const(), 64_usize)),
        ({
            let _a: *const libc::c_char = (a).cast_const();
            let _b: *const libc::c_char = (a.offset((8) as isize)).cast_const();
            overlap_0(_a, _b, 64_usize)
        }),
        (overlap_0((c.as_mut_ptr()).cast_const(), (a).cast_const(), 64_usize)),
        (overlap_0(
            (s.buf.as_mut_ptr()).cast_const(),
            (c.as_mut_ptr()).cast_const(),
            32_usize,
        )),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((((((a as usize).wrapping_sub(b as usize).cast_signed()
            / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64) as isize)
            == (((a as i64) - (b as i64)) as isize)) as i32),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((((((a as usize).wrapping_sub(b as usize).cast_signed()
            / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64)
            + (((b as usize).wrapping_sub(a as usize).cast_signed()
                / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64))
            == (0_i64)) as i32),
    );
    let mut end: *mut libc::c_char = a.offset((64) as isize);
    libc::printf(
        (c"%td\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((end as usize).wrapping_sub(a as usize).cast_signed()
            / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((((((a as usize)
            .wrapping_sub((0 as *mut libc::c_char) as usize)
            .cast_signed()
            / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64) as usize)
            == ((a as usize) as usize)) as i32),
    );
    c_free((a as *mut ::libc::c_void));
    c_free((b as *mut ::libc::c_void));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
