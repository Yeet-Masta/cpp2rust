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
pub struct page {
    pub v: i32,
    pub next: *mut page,
    pub prev: *mut page,
    pub a: [i32; 3],
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct cache {
    pub first: *mut page,
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut x: page = page {
        v: 1,
        next: std::ptr::null_mut(),
        prev: std::ptr::null_mut(),
        a: [0; 3],
    };
    let mut y: page = page {
        v: 2,
        next: std::ptr::null_mut(),
        prev: std::ptr::null_mut(),
        a: [0; 3],
    };
    let mut z: page = page {
        v: 3,
        next: std::ptr::null_mut(),
        prev: std::ptr::null_mut(),
        a: [0; 3],
    };
    let mut c: cache = cache {
        first: (&mut x as *mut page),
    };
    let mut pc: *mut cache = (&mut c as *mut cache);
    let mut pp: *mut *mut page = (&mut (*pc).first as *mut *mut page);
    let mut p: *mut page = (&mut y as *mut page);
    (*(*(match ({ (*pp) }, (&mut (*p).next as *mut *mut page)) {
        (__tmp_1, __tmp_0) => {
            __tmp_0.write(__tmp_1);
            __tmp_0
        }
    })))
    .prev = p;
    (*pp) = p;
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((*y.next).v),
        ((*x.prev).v),
    );
    (*(*(match ({ (&mut z as *mut page) }, (&mut p as *mut *mut page)) {
        (__tmp_3, __tmp_2) => {
            __tmp_2.write(__tmp_3);
            __tmp_2
        }
    })))
    .v = 5;
    (*(*(match (
        { (&mut x as *mut page) },
        (&mut (*p).next as *mut *mut page),
    ) {
        (__tmp_5, __tmp_4) => {
            __tmp_4.write(__tmp_5);
            __tmp_4
        }
    })))
    .a[(1) as usize] = 8;
    (*(*(match ({ p }, (&mut (*pc).first as *mut *mut page)) {
        (__tmp_7, __tmp_6) => {
            __tmp_6.write(__tmp_7);
            __tmp_6
        }
    })))
    .v += 2;
    libc::printf(
        (c"%d %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (z.v),
        (x.a[(1) as usize]),
        ((*c.first).v),
    );
    let mut i: i32 = (*({
        (*p).prev = (&mut y as *mut page);
        (*p).prev
    }))
    .v;
    (*(*(match (
        { (&mut y as *mut page) },
        (&mut (*p).prev as *mut *mut page),
    ) {
        (__tmp_9, __tmp_8) => {
            __tmp_8.write(__tmp_9);
            __tmp_8
        }
    })))
    .a[(2) as usize]
        .postfix_inc();
    let mut q: *mut i32 = (*(*(match ({ (&mut x as *mut page) }, (&mut p as *mut *mut page)) {
        (__tmp_11, __tmp_10) => {
            __tmp_10.write(__tmp_11);
            __tmp_10
        }
    })))
    .a
    .as_mut_ptr();
    (*q.offset((0) as isize)) = 4;
    (*(*(match ({ y.a.as_mut_ptr() }, (&mut q as *mut *mut i32)) {
        (__tmp_13, __tmp_12) => {
            __tmp_12.write(__tmp_13);
            __tmp_12
        }
    }))) = 6;
    (*(*(match ({ y.a.as_mut_ptr() }, (&mut q as *mut *mut i32)) {
        (__tmp_15, __tmp_14) => {
            __tmp_14.write(__tmp_15);
            __tmp_14
        }
    }))
    .offset((1) as isize)) = 7;
    libc::printf(
        (c"%d %d %d %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (i),
        (y.a[(2) as usize]),
        (x.a[(0) as usize]),
        (y.a[(0) as usize]),
        (y.a[(1) as usize]),
    );
    (*{
        p.prefix_dec();
        {
            p = (&mut y as *mut page);
            p
        }
    })
    .v = 11;
    (*(if (i != 0) {
        (&mut x as *mut page)
    } else {
        (&mut y as *mut page)
    }))
    .v = 12;
    (*(*(match ({ 0 }, (&mut p as *mut *mut page)) {
        (__tmp_17, __tmp_16) => {
            __tmp_16.write((*__tmp_16).offset((__tmp_17 as isize)));
            __tmp_16
        }
    })))
    .v
    .postfix_inc();
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (y.v),
        (x.v),
    );
    let mut tv: ::libc::timeval = std::mem::zeroed();
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::gettimeofday(
            (&mut tv as *mut ::libc::timeval),
            (std::ptr::null_mut()) as *mut _,
        )),
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
