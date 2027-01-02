#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut in_place_index_0: std::cell::LazyCell<std_in_place_index_t_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_0_>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union anon_1 {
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
    pub anon_1: anon_1,
}
impl U {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).anon_1).write(anon_1 { d: 0_f64 });
    }
    pub unsafe fn swap(this: LvalueRef<Self>, j: LvalueRef<U>) {
        let this = this.as_ptr() as *mut U;
        let j = j.as_ptr() as *mut U;
        let mut t: [libc::c_char; 8] = [0 as libc::c_char; 8];
        {
            let _n: u64 = ::std::mem::size_of::<[libc::c_char; 8]>() as u64;
            let _out: *mut libc::c_char = t.as_mut_ptr();
            copy_n_2(
                (&mut (*this).anon_1.d as *mut f64) as *mut libc::c_char,
                _n,
                _out,
            )
        };
        (*this).anon_1.d = (*j).anon_1.d;
        {
            let _first: *mut libc::c_char = t.as_mut_ptr();
            let _n: u64 = ::std::mem::size_of::<[libc::c_char; 8]>() as u64;
            copy_n_2(
                _first,
                _n,
                (&mut (*j).anon_1.d as *mut f64) as *mut libc::c_char,
            )
        };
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
    a.anon_1.s = Box::leak(Box::new(
        std::slice::from_raw_parts(
            c"hey".as_ptr(),
            (0..)
                .take_while(|&i| *(c"hey".as_ptr()).add(i) != 0)
                .count()
                + 1,
        )
        .to_vec(),
    )) as *mut Vec<libc::c_char>;
    b.anon_1.d = 2.5_f64;
    U::swap(LvalueRef::bind(&raw mut a), LvalueRef::bind(&mut b));
    {
        {
            {
                (*libcc2rs::cout_unsafe()).put_str(&string_bytes(&(*b.anon_1.s)));
            };
            {
                (*libcc2rs::cout_unsafe()).put(a.anon_1.d);
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    {
        let __p = b.anon_1.s;
        if !__p.is_null() {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
    0
}
pub static mut value_3: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { false });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct cpp2rust_library_is_streambuf_iterator_char_ptr_ {
    __empty: EmptyObject,
}
pub unsafe fn copy_n_2(
    mut first: *mut libc::c_char,
    mut n: u64,
    mut out: *mut libc::c_char,
) -> *mut libc::c_char {
    let mut count: i64 = n as i64;
    if (count) <= (0_i64) {
        return out;
    }
    'loop_: while true {
        (*out) = *first;
        out.prefix_inc();
        if (*count.prefix_dec()) == (0_i64) {
            {}
            return out;
        }
        first.prefix_inc();
    }
    panic!("ub: non-void function does not return a value")
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_index_0);
    std::cell::LazyCell::force(&*&raw const value_3);
}
