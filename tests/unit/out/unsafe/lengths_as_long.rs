#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn a_0(mut s: *const libc::c_char) -> u64 {
    return (libc::strlen(s)) as u64;
}
pub unsafe fn b_1(mut fd: i32) -> i64 {
    let mut c: libc::c_char = 0 as libc::c_char;
    return (libc::read(
        fd,
        (&mut c as *mut libc::c_char) as *mut ::libc::c_void,
        1_usize,
    )) as i64;
}
pub unsafe fn c_2(mut p: *mut libc::c_char, mut q: *mut libc::c_char) -> i64 {
    return ((p as usize).wrapping_sub(q as usize).cast_signed()
        / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64;
}
pub unsafe fn d_3(
    mut f: *mut ::libc::FILE,
    mut l: *mut *mut libc::c_char,
    mut n: *mut usize,
) -> isize {
    return libc::getline(l, n, f);
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut x: [libc::c_char; 4] = [0 as libc::c_char; 4];
    libc::printf(
        (c"%lu %ld %ld\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        a_0((c"abc".as_ptr().cast_mut()).cast_const()),
        b_1(-1_i32),
        {
            let _p: *mut libc::c_char = x.as_mut_ptr().offset((3) as isize);
            let _q: *mut libc::c_char = x.as_mut_ptr();
            c_2(_p, _q)
        },
    );
    let mut l: *mut libc::c_char = std::ptr::null_mut();
    let mut n: usize = 0_usize;
    let mut k: i64 = (libc::getline(
        &mut l as *mut *mut libc::c_char,
        &mut n as *mut usize,
        c_stdin(),
    )) as i64;
    libc::printf(
        (c"%ld %td\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        k,
        d_3(
            c_stdin(),
            &mut l as *mut *mut libc::c_char,
            &mut n as *mut usize,
        ),
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
