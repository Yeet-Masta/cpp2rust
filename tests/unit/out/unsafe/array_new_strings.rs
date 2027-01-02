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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Aggr {
    pub a: i32,
    pub b: i32,
    pub c: i32,
}
pub static mut c0_0: std::cell::LazyCell<*mut libc::c_char> = std::cell::LazyCell::new(|| unsafe {
    Box::leak(Box::new([
        103 as libc::c_char,
        108 as libc::c_char,
        111 as libc::c_char,
        98 as libc::c_char,
        97 as libc::c_char,
        108 as libc::c_char,
        0 as libc::c_char,
    ]))
    .as_mut_ptr()
});
pub static mut w0_1: std::cell::LazyCell<*const i32> = std::cell::LazyCell::new(|| unsafe {
    Box::leak(Box::new([119_i32, 105_i32, 100_i32, 101_i32, 0_i32])).as_mut_ptr()
});
pub static mut g1_2: std::cell::LazyCell<*mut Aggr> = std::cell::LazyCell::new(|| unsafe {
    Box::leak(Box::new([
        Aggr { a: 1, b: 2, c: 3 },
        Aggr {
            a: 4,
            b: 0_i32,
            c: 0_i32,
        },
    ]))
    .as_mut_ptr()
});
pub static mut g2_3: std::cell::LazyCell<*mut i32> =
    std::cell::LazyCell::new(|| unsafe { Box::leak(Box::new([1, 2, 3])).as_mut_ptr() });
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    libc::puts((*std::cell::LazyCell::force_mut(&mut *&raw mut c0_0)).cast_const());
    libc::printf(
        c"%ls %d %d\n".as_ptr() as *const libc::c_char,
        *std::cell::LazyCell::force_mut(&mut *&raw mut w0_1),
        (*(*std::cell::LazyCell::force_mut(&mut *&raw mut g1_2)).offset((1) as isize)).a,
        (*(*std::cell::LazyCell::force_mut(&mut *&raw mut g1_2)).offset((1) as isize)).c,
    );
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        *(*std::cell::LazyCell::force_mut(&mut *&raw mut g2_3)).offset((2) as isize),
    );
    let mut d1: *mut libc::c_char = Box::leak(Box::new([
        102 as libc::c_char,
        111 as libc::c_char,
        111 as libc::c_char,
        0 as libc::c_char,
    ]))
    .as_mut_ptr();
    let mut d2: *mut libc::c_char = Box::leak(Box::new([
        102 as libc::c_char,
        111 as libc::c_char,
        111 as libc::c_char,
        0 as libc::c_char,
        0 as libc::c_char,
        0 as libc::c_char,
        0 as libc::c_char,
        0 as libc::c_char,
    ]))
    .as_mut_ptr();
    let mut d3: *mut libc::c_char = Box::leak(Box::new([
        97 as libc::c_char,
        98 as libc::c_char,
        0 as libc::c_char,
        0 as libc::c_char,
        0 as libc::c_char,
        0 as libc::c_char,
    ]))
    .as_mut_ptr();
    let mut n: i32 = 5;
    let mut d4: *mut libc::c_char = {
        let __n = (n as usize) as usize;
        let __first = Box::leak(
            (0..__n)
                .map(|_| <libc::c_char as ZeroInitialization>::zero_init())
                .collect::<Box<[libc::c_char]>>(),
        )
        .as_mut_ptr();
        assert!(__n >= 4);
        {
            let __p = __first.clone().offset(0 as isize);
            (__p).write(120 as libc::c_char);
        }
        {
            let __p = __first.clone().offset(1 as isize);
            (__p).write(121 as libc::c_char);
        }
        {
            let __p = __first.clone().offset(2 as isize);
            (__p).write(122 as libc::c_char);
        }
        for __i in 3..__n {
            let __p = __first.clone().offset(__i as isize);
            (__p).write(0 as libc::c_char);
        }
        __first
    };
    libc::puts((d1).cast_const());
    libc::puts((d2).cast_const());
    libc::puts((d3).cast_const());
    libc::puts((d4).cast_const());
    (*d2.offset((3) as isize)) = 'x' as libc::c_char;
    libc::puts((d2).cast_const());
    let mut m: *mut [libc::c_char; 4] = Box::leak(Box::new([
        std::mem::transmute(*b"abc\0"),
        std::mem::transmute(*b"de\0\0"),
    ]))
    .as_mut_ptr();
    libc::puts(((*m.offset((0) as isize)).as_mut_ptr()).cast_const());
    libc::puts(((*m.offset((1) as isize)).as_mut_ptr()).cast_const());
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (*d4.offset((4) as isize)) as i32,
    );
    {
        let __p = *std::cell::LazyCell::force_mut(&mut *&raw mut c0_0);
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                __p,
                libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                    / ::std::mem::size_of::<libc::c_char>(),
            )))
        }
    };
    {
        let __p = *std::cell::LazyCell::force_mut(&mut *&raw mut w0_1);
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts(
                __p,
                libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                    / ::std::mem::size_of::<i32>(),
            ) as *const [i32] as *mut [i32]))
        }
    };
    {
        let __p = *std::cell::LazyCell::force_mut(&mut *&raw mut g1_2);
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                __p,
                libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                    / ::std::mem::size_of::<Aggr>(),
            )))
        }
    };
    {
        let __p = *std::cell::LazyCell::force_mut(&mut *&raw mut g2_3);
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                __p,
                libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                    / ::std::mem::size_of::<i32>(),
            )))
        }
    };
    {
        let __p = d1;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                __p,
                libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                    / ::std::mem::size_of::<libc::c_char>(),
            )))
        }
    };
    {
        let __p = d2;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                __p,
                libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                    / ::std::mem::size_of::<libc::c_char>(),
            )))
        }
    };
    {
        let __p = d3;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                __p,
                libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                    / ::std::mem::size_of::<libc::c_char>(),
            )))
        }
    };
    {
        let __p = d4;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                __p,
                libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                    / ::std::mem::size_of::<libc::c_char>(),
            )))
        }
    };
    {
        let __p = m;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                __p,
                libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                    / ::std::mem::size_of::<[libc::c_char; 4]>(),
            )))
        }
    };
    0
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const c0_0);
    std::cell::LazyCell::force(&*&raw const w0_1);
    std::cell::LazyCell::force(&*&raw const g1_2);
    std::cell::LazyCell::force(&*&raw const g2_3);
}
