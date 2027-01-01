#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C, packed(1))]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct PA {
    pub a: libc::c_char,
    pub b: i16,
    pub c: libc::c_char,
    pub d: libc::c_char,
    __pad0: [u8; 3],
}
#[repr(C, align(4))]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Hold {
    pub x: libc::c_char,
    __pad0: [u8; 3],
    pub p: PA,
    pub y: libc::c_char,
    __pad1: [u8; 3],
    pub q: [PA; 2],
}
#[repr(C, packed(1))]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct In {
    pub c: libc::c_char,
    pub p: PA,
    pub i: i32,
}
#[repr(C, packed(2))]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Pr {
    pub c: libc::c_char,
    pub i: i32,
    pub d: f64,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct HP {
    pub c: libc::c_char,
    pub p: Pr,
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut h: Hold = Hold {
        x: (1 as libc::c_char),
        __pad0: [0u8; 3],
        p: PA {
            a: (2 as libc::c_char),
            b: 3_i16,
            c: (4 as libc::c_char),
            d: (5 as libc::c_char),
            __pad0: [0u8; 3],
        },
        y: (6 as libc::c_char),
        __pad1: [0u8; 3],
        q: [
            PA {
                a: (7 as libc::c_char),
                b: 8_i16,
                c: (9 as libc::c_char),
                d: (10 as libc::c_char),
                __pad0: [0u8; 3],
            },
            PA {
                a: (11 as libc::c_char),
                b: 12_i16,
                c: (13 as libc::c_char),
                d: (14 as libc::c_char),
                __pad0: [0u8; 3],
            },
        ],
    };
    libc::printf(
        (c"%zu %zu %zu %zu\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ::std::mem::size_of::<PA>(),
        ::std::mem::size_of::<Hold>(),
        4_usize,
        ::std::mem::align_of::<Hold>(),
    );
    libc::printf(
        (c"%zu %zu %zu\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ::std::mem::offset_of!(Hold, p),
        ::std::mem::offset_of!(Hold, y),
        ::std::mem::offset_of!(Hold, q),
    );
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        h.q[(1) as usize].b as i32,
        h.p.d as i32,
    );
    libc::printf(
        (c"%zu %zu %zu %zu\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ::std::mem::size_of::<In>(),
        ::std::mem::offset_of!(In, i),
        ::std::mem::size_of::<Pr>(),
        ::std::mem::size_of::<HP>(),
    );
    let mut z: libcc2rs::Aligned<PA, libcc2rs::Align4> = libcc2rs::Aligned::new(h.q[(0) as usize]);
    z.value.b = 77_i16;
    libc::printf(
        (c"%d %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        z.value.b as i32,
        z.value.c as i32,
        (*((&mut h as *mut Hold) as *mut libc::c_char).offset(
            ((((::std::mem::offset_of!(Hold, q)) as usize).wrapping_add(5_usize) as usize)
                .wrapping_add(3_usize)) as isize,
        )) as i32,
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
