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
    let mut n: i32 = libc::atoi(c"5".as_ptr());
    let mut a: *mut i32 = {
        let __n = (n as usize) as usize;
        let __first = Box::leak(
            (0..__n)
                .map(|_| <i32 as ZeroInitialization>::zero_init())
                .collect::<Box<[i32]>>(),
        )
        .as_mut_ptr();
        assert!(__n >= 2);
        {
            let __p = __first.clone().offset(0 as isize);
            (__p).write(1);
        }
        {
            let __p = __first.clone().offset(1 as isize);
            (__p).write(2);
        }
        for __i in 2..__n {
            let __p = __first.clone().offset(__i as isize);
            (__p).write(0_i32);
        }
        __first
    };
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        *a.offset((1) as isize),
        *a.offset((2) as isize),
        *a.offset((4) as isize),
    );
    let mut b: *mut [i32; 2] = {
        let __n = (n as usize) as usize;
        let __first = Box::leak(
            (0..__n)
                .map(|_| <[i32; 2] as ZeroInitialization>::zero_init())
                .collect::<Box<[[i32; 2]]>>(),
        )
        .as_mut_ptr();
        assert!(__n >= 2);
        {
            let __p = __first.clone().offset(0 as isize);
            (__p).write([1, 2]);
        }
        {
            let __p = __first.clone().offset(1 as isize);
            (__p).write([3, 0_i32]);
        }
        for __i in 2..__n {
            let __p = __first.clone().offset(__i as isize);
            (__p).write([0; 2]);
        }
        __first
    };
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        (*b.offset((1) as isize))[(0) as usize],
        (*b.offset((1) as isize))[(1) as usize],
        (*b.offset((4) as isize))[(1) as usize],
    );
    let mut p: *mut P_0 = {
        let __n = (n as usize) as usize;
        let __first = Box::leak(
            (0..__n)
                .map(|_| <P_0 as ZeroInitialization>::zero_init())
                .collect::<Box<[P_0]>>(),
        )
        .as_mut_ptr();
        assert!(__n >= 2);
        {
            let __p = __first.clone().offset(0 as isize);
            (__p).write(P_0 { x: 1, y: 2 });
        }
        {
            let __p = __first.clone().offset(1 as isize);
            (__p).write(P_0 { x: 3, y: 4 });
        }
        for __i in 2..__n {
            let __p = __first.clone().offset(__i as isize);
            (__p).write(P_0 { x: 7, y: 0_i32 });
        }
        __first
    };
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        (*p.offset((1) as isize)).y,
        (*p.offset((4) as isize)).x,
        (*p.offset((4) as isize)).y,
    );
    let mut d: *mut f64 =
        Box::leak((0..(n as usize)).map(|_| 0_f64).collect::<Box<[f64]>>()).as_mut_ptr();
    libc::printf(
        c"%g\n".as_ptr() as *const libc::c_char,
        *d.offset((4) as isize),
    );
    {
        let __p = a;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                __p,
                libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                    / ::std::mem::size_of::<i32>(),
            )))
        }
    };
    {
        let __p = b;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                __p,
                libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                    / ::std::mem::size_of::<[i32; 2]>(),
            )))
        }
    };
    {
        let __p = p;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                __p,
                libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                    / ::std::mem::size_of::<P_0>(),
            )))
        }
    };
    {
        let __p = d;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                __p,
                libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                    / ::std::mem::size_of::<f64>(),
            )))
        }
    };
    0
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct P_0 {
    pub x: i32,
    pub y: i32,
}
impl P_0 {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for P_0 {
    fn default() -> Self {
        unsafe { P_0 { x: 7, y: 0_i32 } }
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
