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
pub struct p {
    pub x: i32,
    pub y: i32,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct grid {
    pub id: i32,
    pub m: [[i32; 4]; 3],
    pub q: [[p; 2]; 2],
    pub after: i32,
}
pub unsafe fn sum_0(mut p: *const i32, mut n: i32) -> i32 {
    let mut s: i32 = 0;
    'loop_: while (n.postfix_dec() != 0) {
        s += (*p.postfix_inc());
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
    let mut x: [[i32; 3]; 2] = [[1, 2, 3], [4, 5, 6]];
    let mut flat: *mut i32 = (x.as_mut_ptr() as *mut i32);
    let mut end: *mut i32 = flat.offset((6) as isize);
    {
        let mut i: *mut i32 = flat;
        'loop_: while ((i) < (end)) {
            'for_body: {
                (*i) *= 2;
            }
            i.prefix_inc();
        }
    }
    libc::printf(
        (c"%d %d %td\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (sum_0((flat).cast_const(), 6)),
        (*flat.offset((4) as isize)),
        (((end as usize).wrapping_sub(flat as usize).cast_signed()
            / ::std::mem::size_of::<i32>().cast_signed()) as i64),
    );
    let mut back: *mut i32 = ((x.as_mut_ptr().offset((1) as isize)) as *mut i32);
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (*back.offset((-1_i32) as isize)),
        (*(back.offset(-((2) as isize)))),
    );
    let mut c: [[[i32; 4]; 3]; 2] = [[[0_i32; 4]; 3]; 2];
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (24)) {
            'for_body: {
                (*(c.as_mut_ptr() as *mut i32).offset((i) as isize)) = i;
            }
            i.prefix_inc();
        }
    }
    let mut row: *mut [i32; 4] = c[(0) as usize].as_mut_ptr();
    libc::printf(
        (c"%d %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (c[(1) as usize][(2) as usize][(3) as usize]),
        ((*row.offset((2) as isize))[(1) as usize]),
        ((*(row.offset((1) as isize)))[(2) as usize]),
    );
    let mut g: grid = grid {
        id: 1,
        m: std::array::from_fn::<_, 3, _>(|_| Default::default()),
        q: std::array::from_fn::<_, 2, _>(|_| Default::default()),
        after: 0_i32,
    };
    let mut m: *mut i32 = (g.m.as_mut_ptr() as *mut i32);
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (12)) {
            'for_body: {
                (*m.offset((i) as isize)) = ((i) * (i));
            }
            i.prefix_inc();
        }
    }
    let mut q: *mut p = (g.q.as_mut_ptr() as *mut p);
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (4)) {
            'for_body: {
                {
                    (*q.offset((i) as isize)).x = i;
                    (*(q.offset((i) as isize))).y = -i
                };
            }
            i.prefix_inc();
        }
    }
    let mut y: *mut i32 = (&mut (*q.offset((3) as isize)).y as *mut i32);
    libc::printf(
        (c"%d %d %d %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (g.m[(2) as usize][(3) as usize]),
        (g.q[(1) as usize][(1) as usize].x),
        (g.q[(1) as usize][(0) as usize].y),
        (*y),
        (g.after),
    );
    let mut copy: [i32; 6] = [0_i32; 6];
    {
        let mut __tmp_0 = { (copy.as_mut_ptr() as *mut ::libc::c_void) };
        let mut __tmp_1 = { (x.as_mut_ptr() as *const ::libc::c_void) };
        if (::std::mem::size_of::<[i32; 6]>()) != 0 {
            ::std::ptr::copy_nonoverlapping(
                (__tmp_1),
                (__tmp_0),
                (::std::mem::size_of::<[i32; 6]>()),
            )
        }
        (__tmp_0)
    };
    {
        let mut __tmp_2 =
            { ((x.as_mut_ptr() as *mut i32).offset((2) as isize) as *mut ::libc::c_void) };
        let mut __tmp_3 = { (copy.as_mut_ptr() as *const ::libc::c_void) };
        if ((2_usize).wrapping_mul((::std::mem::size_of::<i32>() as usize))) != 0 {
            ::std::ptr::copy_nonoverlapping(
                (__tmp_3),
                (__tmp_2),
                ((2_usize).wrapping_mul((::std::mem::size_of::<i32>() as usize))),
            )
        }
        (__tmp_2)
    };
    libc::printf(
        (c"%d %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (x[(0) as usize][(2) as usize]),
        (x[(1) as usize][(0) as usize]),
        (copy[(5) as usize]),
    );
    let mut names: [[libc::c_char; 4]; 2] = [
        std::mem::transmute(*b"abc\0"),
        std::mem::transmute(*b"de\0\0"),
    ];
    let mut s: *mut libc::c_char = (names.as_mut_ptr() as *mut libc::c_char);
    libc::printf(
        (c"%s %c\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (s.offset((4) as isize)),
        ((*s.offset((5) as isize)) as i32),
    );
    (*s.offset((3) as isize)) = (('-' as i32) as libc::c_char);
    libc::printf(
        (c"%s %zu\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (s),
        (libc::strlen(((s).cast_const()))),
    );
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
