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
pub struct s {
    pub v: [i32; 3],
    pub w: i32,
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: [i32; 4] = [1, 2, 3, 4];
    let mut m: [[i32; 3]; 2] = [[1, 2, 3], [4, 5, 6]];
    let mut e: *mut i32 = (a.as_mut_ptr().offset((4) as isize) as *mut i32);
    let mut ce: *const i32 = (a.as_mut_ptr().offset((4) as isize) as *mut i32).cast_const();
    let mut v: *const ::libc::c_void =
        ((a.as_mut_ptr().offset((4) as isize) as *mut i32) as *const ::libc::c_void);
    let mut w: *mut ::libc::c_void =
        ((a.as_mut_ptr().offset((4) as isize) as *mut i32) as *mut ::libc::c_void);
    let mut c: *mut libc::c_char =
        ((a.as_mut_ptr().offset((4) as isize) as *mut i32) as *mut i32 as *mut libc::c_char);
    let mut s: s = s { v: [1, 2, 3], w: 4 };
    let mut t: [s; 2] = [<s>::default(); 2];
    let mut se: *mut i32 = (s.v.as_mut_ptr().offset((3) as isize) as *mut i32);
    let mut sv: *mut ::libc::c_void =
        ((s.v.as_mut_ptr().offset((3) as isize) as *mut i32) as *mut ::libc::c_void);
    let mut te: *mut s = (t.as_mut_ptr().offset((2) as isize) as *mut s);
    let mut tv: *mut ::libc::c_void =
        ((t.as_mut_ptr().offset((2) as isize) as *mut s) as *mut ::libc::c_void);
    let mut me: *mut i32 = (m[(0) as usize].as_mut_ptr().offset((3) as isize) as *mut i32);
    let mut mv: *mut ::libc::c_void =
        ((m[(1) as usize].as_mut_ptr().offset((3) as isize) as *mut i32) as *mut ::libc::c_void);
    let mut row: *mut [i32; 3] = (m.as_mut_ptr().offset((2) as isize) as *mut [i32; 3]);
    libc::printf(
        (c"%td %td %td %td\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((e as usize)
            .wrapping_sub(a.as_mut_ptr() as usize)
            .cast_signed()
            / ::std::mem::size_of::<i32>().cast_signed()) as i64),
        (((ce as usize)
            .wrapping_sub(a.as_mut_ptr() as usize)
            .cast_signed()
            / ::std::mem::size_of::<i32>().cast_signed()) as i64),
        ((((v as *mut i32) as usize)
            .wrapping_sub(a.as_mut_ptr() as usize)
            .cast_signed()
            / ::std::mem::size_of::<i32>().cast_signed()) as i64),
        ((((w as *mut i32) as usize)
            .wrapping_sub(a.as_mut_ptr() as usize)
            .cast_signed()
            / ::std::mem::size_of::<i32>().cast_signed()) as i64),
    );
    libc::printf(
        (c"%td %td %td\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((c as usize)
            .wrapping_sub((a.as_mut_ptr() as *mut libc::c_char) as usize)
            .cast_signed()
            / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64),
        (((se as usize)
            .wrapping_sub(s.v.as_mut_ptr() as usize)
            .cast_signed()
            / ::std::mem::size_of::<i32>().cast_signed()) as i64),
        ((((sv as *mut i32) as usize)
            .wrapping_sub(s.v.as_mut_ptr() as usize)
            .cast_signed()
            / ::std::mem::size_of::<i32>().cast_signed()) as i64),
    );
    libc::printf(
        (c"%td %td %td %td %td\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((te as usize)
            .wrapping_sub(t.as_mut_ptr() as usize)
            .cast_signed()
            / ::std::mem::size_of::<s>().cast_signed()) as i64),
        ((((tv as *mut s) as usize)
            .wrapping_sub(t.as_mut_ptr() as usize)
            .cast_signed()
            / ::std::mem::size_of::<s>().cast_signed()) as i64),
        (((me as usize)
            .wrapping_sub(m[(0) as usize].as_mut_ptr() as usize)
            .cast_signed()
            / ::std::mem::size_of::<i32>().cast_signed()) as i64),
        ((((mv as *mut i32) as usize)
            .wrapping_sub(m[(1) as usize].as_mut_ptr() as usize)
            .cast_signed()
            / ::std::mem::size_of::<i32>().cast_signed()) as i64),
        (((row as usize)
            .wrapping_sub(m.as_mut_ptr() as usize)
            .cast_signed()
            / ::std::mem::size_of::<[i32; 3]>().cast_signed()) as i64),
    );
    let mut sum: i32 = 0;
    {
        let mut p: *mut i32 = a.as_mut_ptr();
        'loop_: while ((p) != (a.as_mut_ptr().offset((4) as isize) as *mut i32)) {
            'for_body: {
                sum += (*p);
            }
            p.prefix_inc();
        }
    }
    {
        let mut p: *mut i32 = a.as_mut_ptr();
        'loop_: while ((p as *mut ::libc::c_void)
            < ((a.as_mut_ptr().offset((4) as isize) as *mut i32) as *mut i32
                as *mut ::libc::c_void))
        {
            'for_body: {
                sum += (*p);
            }
            p.prefix_inc();
        }
    }
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (sum),
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
