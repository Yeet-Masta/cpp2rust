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
    let mut a: [[i32; 3]; 2] = [[1, 2, 3], [4, 5, 6]];
    let mut p: *mut [i32; 3] =
        (c_malloc((::std::mem::size_of::<[[i32; 3]; 2]>())) as *mut [i32; 3]);
    {
        let mut __tmp_0 = { (p as *mut ::libc::c_void) };
        let mut __tmp_1 = { (a.as_mut_ptr() as *const ::libc::c_void) };
        if (::std::mem::size_of::<[[i32; 3]; 2]>()) != 0 {
            ::std::ptr::copy_nonoverlapping(
                (__tmp_1),
                (__tmp_0),
                (::std::mem::size_of::<[[i32; 3]; 2]>()),
            )
        }
        (__tmp_0)
    };
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((*p.offset((1) as isize))[(2) as usize]),
        ((*(p.offset((1) as isize)))[(0) as usize]),
    );
    (*p.offset((0) as isize))[(1) as usize] = 9;
    {
        let mut __tmp_2 = { (a.as_mut_ptr() as *mut ::libc::c_void) };
        let mut __tmp_3 = { (p as *const ::libc::c_void) };
        if (::std::mem::size_of::<[[i32; 3]; 2]>()) != 0 {
            ::std::ptr::copy_nonoverlapping(
                (__tmp_3),
                (__tmp_2),
                (::std::mem::size_of::<[[i32; 3]; 2]>()),
            )
        }
        (__tmp_2)
    };
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (a[(0) as usize][(1) as usize]),
        (a[(1) as usize][(1) as usize]),
    );
    c_free((p as *mut ::libc::c_void));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
