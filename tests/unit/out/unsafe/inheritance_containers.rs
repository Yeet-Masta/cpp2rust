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
pub struct A {
    pub a: i32,
}
impl A {
    pub unsafe fn fa(this: LvalueRef<Self>) -> i32 {
        let this = (this.as_ptr() as *mut A);
        return (*this).a;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for A {
    fn default() -> Self {
        unsafe { A { a: 1 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct B {
    pub b: i32,
}
impl B {
    pub unsafe fn fb(this: LvalueRef<Self>) -> i32 {
        let this = (this.as_ptr() as *mut B);
        return (*this).b;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for B {
    fn default() -> Self {
        unsafe { B { b: 2 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct C {
    pub __base: A,
    pub __base_1: B,
    pub c: i32,
}
impl Upcast<A> for C {
    unsafe fn upcast(__p: *mut C) -> *mut A {
        (base_ptr!(__p, __base) as *mut A)
    }
}
impl Downcast<C> for A {
    unsafe fn downcast(__p: *mut A) -> *mut C {
        (derived_ptr!(__p, C, __base) as *mut C)
    }
}
impl Upcast<B> for C {
    unsafe fn upcast(__p: *mut C) -> *mut B {
        (base_ptr!(__p, __base_1) as *mut B)
    }
}
impl Downcast<C> for B {
    unsafe fn downcast(__p: *mut B) -> *mut C {
        (derived_ptr!(__p, C, __base_1) as *mut C)
    }
}
impl C {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for C {
    fn default() -> Self {
        unsafe {
            C {
                __base: <A>::default(),
                __base_1: <B>::default(),
                c: 3,
            }
        }
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut c: C = <C>::default();
    let mut b: *mut B = (&mut c.__base_1 as *mut B);
    (*b).b = 9;
    let a: *mut A = &mut c.__base;
    (*a).a = 4;
    libc::printf(
        c"%d %d %d %d\n".as_ptr() as *const libc::c_char,
        (c.__base.a),
        (c.__base_1.b),
        (A::fa(LvalueRef::bind(&raw mut c.__base))),
        (B::fb(LvalueRef::bind(&raw mut (*b)))),
    );
    let mut d: *mut C = (derived_ptr!(b, C, __base_1) as *mut C);
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        ((*d).c),
        (((b as *mut ::libc::c_void) == ((&mut c as *mut C) as *mut ::libc::c_void)) as i32),
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
