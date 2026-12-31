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
pub struct itimerspec {
    pub it_interval: ::libc::timespec,
    pub it_value: ::libc::timespec,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union sigval {
    pub sival_int: i32,
    pub sival_ptr: *mut ::libc::c_void,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union anon_0 {
    pub d: f64,
    pub s: *mut Vec<libc::c_char>,
    pub p: *mut i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct U {
    pub anon_0: anon_0,
}
impl U {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).anon_0).write(anon_0 { d: 0_f64 });
    }
    pub unsafe fn swap(this: LvalueRef<Self>, j: LvalueRef<U>) {
        let this = (this.as_ptr() as *mut U);
        let j = (j.as_ptr() as *mut U);
        let mut t: [libc::c_char; 8] = [(0 as libc::c_char); 8];
        ({
            let _n: u64 = (::std::mem::size_of::<[libc::c_char; 8]>() as u64);
            let _out: *mut libc::c_char = t.as_mut_ptr();
            copy_n_1(
                ((&mut (*this).anon_0.d as *mut f64) as *mut libc::c_char),
                _n,
                _out,
            )
        });
        (*this).anon_0.d = (*j).anon_0.d;
        ({
            let _first: *mut libc::c_char = t.as_mut_ptr();
            let _n: u64 = (::std::mem::size_of::<[libc::c_char; 8]>() as u64);
            copy_n_1(
                _first,
                _n,
                ((&mut (*j).anon_0.d as *mut f64) as *mut libc::c_char),
            )
        });
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(a, U::constructor_1());
    object!(b, U::constructor_1());
    a.anon_0.s = (Box::leak(Box::new(
        std::slice::from_raw_parts(
            (c"hey".as_ptr()),
            (0..)
                .take_while(|&i| *(c"hey".as_ptr()).add(i) != 0)
                .count()
                + 1,
        )
        .to_vec(),
    )) as *mut Vec<libc::c_char>);
    b.anon_0.d = 2.5_f64;
    U::swap(LvalueRef::bind(&raw mut a), LvalueRef::bind(&mut b));
    {
        {
            {
                (*libcc2rs::cout_unsafe()).put_str(&string_bytes((&(*b.anon_0.s))));
            };
            {
                (*libcc2rs::cout_unsafe()).put((a.anon_0.d));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    {
        let __p = b.anon_0.s;
        if !__p.is_null() {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
    0
}
pub unsafe fn copy_n_1(
    mut first: *mut libc::c_char,
    mut n: u64,
    mut out: *mut libc::c_char,
) -> *mut libc::c_char {
    {
        let mut i: u64 = 0_u64;
        'loop_: while ((i) < (n)) {
            'for_body: {
                (*out) = (*first);
                out.prefix_inc();
                first.prefix_inc();
            }
            i.prefix_inc();
        }
    }
    return out;
}
pub unsafe fn __cpp2rust_init_globals() {}
