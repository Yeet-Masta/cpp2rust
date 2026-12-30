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
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct B {
    x: i32,
}
impl B {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).x).write(v);
    }
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const B);
        return (*this).x;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct D {
    pub __base: B,
    y: i32,
}
impl Upcast<B> for D {
    unsafe fn upcast(__p: *mut D) -> *mut B {
        (base_ptr!(__p, __base) as *mut B)
    }
}
impl Downcast<D> for B {
    unsafe fn downcast(__p: *mut B) -> *mut D {
        (derived_ptr!(__p, D, __base) as *mut D)
    }
}
impl D {
    pub unsafe fn constructor_1(this: *mut Self, mut a: i32, mut b: i32) {
        B::constructor_1(&raw mut (*this).__base, a);
        (&raw mut (*this).y).write(b);
        (*this).__base.x += 1;
    }
    pub unsafe fn get2(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const D);
        return (((B::get(LvalueRef::bind(&raw const (*this).__base))) * (10)) + ((*this).y));
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(d, D::constructor_1(3, 4));
    let mut e: D = d;
    e = {
        let mut __v: D = ZeroInitialization::zero_init();
        D::constructor_1(&raw mut __v, 5, 6);
        __v
    };
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        (D::get2(LvalueRef::bind(&raw const d))),
        (D::get2(LvalueRef::bind(&raw const e))),
        (B::get(LvalueRef::bind(&raw const d.__base))),
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
