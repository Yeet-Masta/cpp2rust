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
pub struct H {
    pub t: u8,
    pub len: u32,
    pub c: u16,
}
#[repr(C, packed(1))]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct P {
    pub a: libc::c_char,
    pub d: f64,
    pub s: [i16; 2],
}
#[repr(C, align(16))]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Al {
    pub c: libc::c_char,
    __pad0: [u8; 15],
    pub v: i32,
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut h: H = H {
        t: 1_u8,
        len: 16909060_u32,
        c: 5_u16,
    };
    let mut b: [u8; 7] = [0_u8; 7];
    {
        let mut __tmp_0 = { (b.as_mut_ptr() as *mut ::libc::c_void) };
        let mut __tmp_1 = { ((&mut h as *mut H) as *const ::libc::c_void) };
        if (::std::mem::size_of::<H>()) != 0 {
            ::std::ptr::copy_nonoverlapping((__tmp_1), (__tmp_0), (::std::mem::size_of::<H>()))
        }
        (__tmp_0)
    };
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize) < (::std::mem::size_of::<[u8; 7]>())) {
            'for_body: {
                libc::printf(
                    (c"%02x".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                    (b[(i) as usize] as i32),
                );
            }
            i.postfix_inc();
        }
    }
    libc::printf(
        (c" %zu %zu %zu\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (::std::mem::size_of::<H>()),
        (::std::mem::size_of::<P>()),
        (::std::mem::size_of::<Al>()),
    );
    let mut p: P = P {
        a: (('x' as i32) as libc::c_char),
        d: 2.5_f64,
        s: [3_i16, 4_i16],
    };
    p.d += 1_f64;
    match (&raw mut (p.s[(1) as usize])) {
        __tmp_2 => {
            let mut __tmp_3 = __tmp_2.read_unaligned();
            let __result = __tmp_3.postfix_inc();
            __tmp_2.write_unaligned(__tmp_3);
            __result
        }
    };
    libc::printf(
        (c"%c %.1f %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (p.a as i32),
        (p.d),
        (p.s[(1) as usize] as i32),
    );
    let mut q: *mut H = (&mut h as *mut H);
    match (&raw mut ((*q).len)) {
        __tmp_4 => {
            let mut __tmp_5 = __tmp_4.read_unaligned();
            let __result = __tmp_5.postfix_inc();
            __tmp_4.write_unaligned(__tmp_5);
            __result
        }
    };
    let mut lp: *mut u32 = (&raw mut (*q).len as *mut u32);
    libc::printf(
        (c"%u %u\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((*q).len),
        (*lp),
    );
    let mut al: Al = Al {
        c: (('c' as i32) as libc::c_char),
        __pad0: [0u8; 15],
        v: 7,
    };
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (al.v),
        ((((&mut al as *mut Al) as usize).wrapping_rem(16_usize)) as i32),
    );
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
