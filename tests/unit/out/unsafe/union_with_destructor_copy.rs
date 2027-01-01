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
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct T {
    pub v: i32,
}
impl T {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
    }
}
impl Destructible for T {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut T;
        libc::printf(c"~T %d\n".as_ptr() as *const libc::c_char, (*this).v);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub union U {
    pub i: i32,
    pub t: ::std::mem::ManuallyDrop<T>,
}
impl Clone for U {
    fn clone(&self) -> Self {
        unsafe { std::ptr::read(self) }
    }
}
impl U {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(U { i: 0 });
    }
}
impl Destructible for U {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut U;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct anon_1 {
    pub lo: i16,
    pub hi: i16,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union anon_0 {
    pub a: i32,
    pub anon_1: anon_1,
    pub f: f32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct N {
    pub anon_0: anon_0,
    pub k: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct anon_2 {
    pub tag: i32,
    pub x: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct anon_3 {
    pub tag: i32,
    pub d: f64,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union W {
    pub a: anon_2,
    pub b: anon_3,
    pub tag: i32,
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(u, U::constructor_1());
    {
        let __p: *mut T = ((&mut (*(&raw const u.t).cast_mut().cast::<T>()) as *mut T)
            as *mut ::libc::c_void)
            .cast();
        T::constructor_1(__p, 5);
        __p
    };
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (*(&raw const u.t).cast_mut().cast::<T>()).v,
    );
    <T as Destructible>::destroy(LvalueRef::bind(
        &raw mut (*(&raw const u.t).cast_mut().cast::<T>()),
    ));
    u.i = 7;
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, u.i);
    let mut n: N = <N>::default();
    n.anon_0.a = 131073;
    n.k = 1;
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        n.anon_0.anon_1.lo as i32,
        n.anon_0.anon_1.hi as i32,
    );
    let mut m: N = n;
    m.anon_0.anon_1.hi = 9_i16;
    libc::printf(
        c"%x %x\n".as_ptr() as *const libc::c_char,
        m.anon_0.a,
        n.anon_0.a,
    );
    let mut w: W = <W>::default();
    w.b = anon_3 { tag: 2, d: 1.5_f64 };
    libc::printf(c"%d %g\n".as_ptr() as *const libc::c_char, w.tag, w.b.d);
    w.a = anon_2 { tag: 1, x: 4 };
    libc::printf(c"%d %d\n".as_ptr() as *const libc::c_char, w.b.tag, w.a.x);
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
