#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn copy_0(mut dst: *mut libc::c_char, mut src: *const ::libc::c_void, mut n: usize) {
    {
        let mut __tmp_0 = { (dst as *mut ::libc::c_void) };
        if (n) != 0 {
            ::std::ptr::copy((src), (__tmp_0), (n))
        }
        (__tmp_0)
    };
}
pub unsafe fn from_int_1(mut base: u64, mut delta: isize, mut to: *mut libc::c_char) {
    copy_0(
        to,
        ((base).wrapping_add((delta as u64)) as *const ::libc::c_void),
        3_usize,
    );
}
pub unsafe fn pick_2(mut b: bool, mut p: u64) -> *const ::libc::c_void {
    return if b {
        (p as *const ::libc::c_void)
    } else {
        std::ptr::null()
    };
}
pub unsafe fn put_3(mut op: usize, mut q: *const ::libc::c_void) {
    {
        let mut __tmp_1 = { (op as *mut ::libc::c_void) };
        if (2_usize) != 0 {
            ::std::ptr::copy_nonoverlapping((q), (__tmp_1), (2_usize))
        }
        (__tmp_1)
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: [libc::c_char; 8] = std::mem::transmute(*b"abcdefg\0");
    let mut b: [libc::c_char; 8] = [(0 as libc::c_char); 8];
    from_int_1((a.as_mut_ptr() as u64), 2_isize, b.as_mut_ptr());
    libc::puts(((b.as_mut_ptr()).cast_const()));
    libc::puts((pick_2(true, (a.as_mut_ptr() as u64)) as *const libc::c_char));
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (((pick_2(false, 1_u64)).is_null()) as i32),
    );
    put_3(
        ((b.as_mut_ptr().offset((1) as isize)) as usize),
        (a.as_mut_ptr() as *const ::libc::c_void),
    );
    libc::puts(((b.as_mut_ptr()).cast_const()));
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
