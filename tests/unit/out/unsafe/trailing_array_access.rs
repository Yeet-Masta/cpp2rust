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
pub struct C {
    pub v: i32,
}
impl C {
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const C;
        return (*this).v;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct A {
    pub n: i32,
    pub a: [i32; 1],
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct B {
    pub n: i32,
    pub a: [C; 1],
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct D_C_ {
    pub n: i32,
    pub a: [C; 1],
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct D_int_ {
    pub n: i32,
    pub a: [i32; 1],
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut m: *mut ::libc::c_void = c_calloc(64_usize, 1_usize);
    let mut a: *mut A = m as *mut A;
    let mut b: *mut B = m as *mut B;
    let mut d: *mut D_C_ = m as *mut D_C_;
    let mut e: *mut D_int_ = m as *mut D_int_;
    (*(*a).a.as_mut_ptr().add((1) as usize)) = 3;
    let mut k: i32 = 1;
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        *(*a).a.as_mut_ptr().add((1) as usize),
    );
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (*(*b).a.as_mut_ptr().add((1) as usize)).v,
    );
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        C::get(LvalueRef::bind(
            &raw const (*(*b).a.as_mut_ptr().add((1) as usize)),
        )),
    );
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (*(*d).a.as_mut_ptr().add((1) as usize)).v,
    );
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        C::get(LvalueRef::bind(
            &raw const (*(*d).a.as_mut_ptr().add((1) as usize)),
        )),
    );
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        *(*e).a.as_mut_ptr().add((1) as usize),
    );
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        *(*e).a.as_mut_ptr().add((k) as usize),
    );
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        C::get(LvalueRef::bind(
            &raw const (*(*b).a.as_mut_ptr().add((k) as usize)),
        )),
    );
    let mut p: *mut i32 = (*e).a.as_mut_ptr().add((1) as usize);
    let mut q: *mut C = (*d).a.as_mut_ptr().add((1) as usize);
    let r: *const C = (*b).a.as_ptr().add((k) as usize);
    let mut s: C = *(*d).a.as_mut_ptr().add((k) as usize);
    libc::printf(
        c"%d %d %d %d\n".as_ptr() as *const libc::c_char,
        *p,
        (*q).v,
        (*r).v,
        s.v,
    );
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
