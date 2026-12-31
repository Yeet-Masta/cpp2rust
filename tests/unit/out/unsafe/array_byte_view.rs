#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut x: [[i32; 3]; 2] = [[1, 2, 3], [4, 5, 6]];
    let mut b: *mut libc::c_char = (x.as_mut_ptr() as *mut libc::c_char);
    (*b.offset((16) as isize)) = (77 as libc::c_char);
    {
        let mut __tmp_0 =
            { ((&mut x[(0) as usize][(1) as usize] as *mut i32) as *mut ::libc::c_void) };
        let byte_0 = (__tmp_0) as *mut u8;
        for offset in 0..(8_usize) {
            *byte_0.offset(offset as isize) = (0) as u8;
        }
        (__tmp_0)
    };
    let mut u: *mut u32 = ((&mut x as *mut [[i32; 3]; 2]) as *mut u32);
    libc::printf(
        (c"%d %u\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (x[(1) as usize][(1) as usize]),
        (*u.offset((5) as isize)),
    );
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
