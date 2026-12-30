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
pub struct B {
    pub x: i32,
}
impl B {
    pub unsafe fn getx(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const B);
        return (*this).x;
    }
    pub unsafe fn setx(this: LvalueRef<Self>, mut v: i32) {
        let this = (this.as_ptr() as *mut B);
        (*this).x = v;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct D {
    pub __base: B,
    pub y: i32,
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
    pub unsafe fn sum(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const D);
        return (((*this).__base.x) + ((*this).y));
    }
}
pub unsafe fn use_0(b: LvalueRef<Const<B>>) -> i32 {
    let b = (b.as_ptr() as *const B);
    return (*b).x;
}
pub unsafe fn inc_1(mut b: *mut B) {
    (*b).x.postfix_inc();
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut d: D = <D>::default();
    d.__base.x = 1;
    d.y = 2;
    B::setx(LvalueRef::bind(&raw mut d.__base), 5);
    inc_1((&mut d.__base as *mut B));
    let mut b: *mut B = (&mut d.__base as *mut B);
    ({
        let _v: i32 = ((B::getx(LvalueRef::bind(&raw const (*(b).cast_const())))) + (1));
        B::setx(LvalueRef::bind(&raw mut (*b)), _v)
    });
    let mut c: B = d.__base;
    libc::printf(
        c"%d %d %d %d\n".as_ptr() as *const libc::c_char,
        (D::sum(LvalueRef::bind(&raw const d))),
        (use_0(LvalueRef::bind(&d.__base))),
        (c.x),
        ((*(derived_ptr!(b, D, __base) as *mut D)).y),
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
