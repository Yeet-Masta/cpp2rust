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
pub unsafe fn mk_0(v: LvalueRef<Const<Vec<libc::c_char>>>) -> *mut Vec<libc::c_char> {
    let v = (v.as_ptr() as *const Vec<libc::c_char>);
    return (Box::leak(Box::new((*v).clone())) as *mut Vec<libc::c_char>);
}
pub unsafe fn mk_1(v: LvalueRef<Const<CxxVector<i32>>>) -> *mut CxxVector<i32> {
    let v = (v.as_ptr() as *const CxxVector<i32>);
    return {
        let __p: *mut CxxVector<i32> = Box::leak(Box::new(<CxxVector<i32>>::zero_init()));
        Constructor::construct((__p), ((v).bind_lvalue_const(),));
        __p
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut s: Vec<libc::c_char> = std::slice::from_raw_parts(
        (c"ab".as_ptr()),
        (0..).take_while(|&i| *(c"ab".as_ptr()).add(i) != 0).count() + 1,
    )
    .to_vec();
    let _dtor_s = DestroyGuard::new(&raw mut s);
    let mut p: *mut Vec<libc::c_char> = mk_0(LvalueRef::bind(&s));
    {
        let __s =
            ::std::slice::from_raw_parts((c"c".as_ptr()), libc::strlen((c"c".as_ptr()))).to_vec();
        (*p).append_chars(&__s);
    };
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v),
        (
            (&mut (CxxInitializerList::new((&mut ([1, 2,]) as *const i32), 2)))
                .bind_parameter_object(),
        )
    ));
    let mut q: *mut CxxVector<i32> = mk_1(LvalueRef::bind(&v));
    CxxVector::push_back((q).bind_lvalue(), (3));
    let mut r: *mut Vec<libc::c_char> =
        (Box::leak(Box::new((s).clone())) as *mut Vec<libc::c_char>);
    let mut e: *mut Vec<libc::c_char> =
        (Box::leak(Box::<Vec<libc::c_char>>::new(vec![0])) as *mut Vec<libc::c_char>);
    {
        let __s =
            ::std::slice::from_raw_parts((c"z".as_ptr()), libc::strlen((c"z".as_ptr()))).to_vec();
        (*e).append_chars(&__s);
    };
    libc::printf(
        c"%s %s %zu %s %s\n".as_ptr() as *const libc::c_char,
        ((s).as_ptr()),
        ((*(p).cast_const()).as_ptr()),
        ((*(q).cast_const()).size()),
        ((*(r).cast_const()).as_ptr()),
        ((*(e).cast_const()).as_ptr()),
    );
    {
        let __p = p;
        if !__p.is_null() {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
    {
        let __p = q;
        if !__p.is_null() {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
    {
        let __p = r;
        if !__p.is_null() {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
    {
        let __p = e;
        if !__p.is_null() {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
