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
pub struct List_int__Iter {
    list_: *const List_int_,
    n_: i32,
}
impl List_int__Iter {
    pub unsafe fn constructor_1(this: *mut Self, mut l: *const List_int_) {
        (&raw mut (*this).list_).write(l);
        (&raw mut (*this).n_).write(3);
    }
    pub unsafe fn n(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const List_int__Iter);
        return (*this).n_;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct List_int_ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Simple_int__Iter {
    pub n_: i32,
}
impl Simple_int__Iter {
    pub unsafe fn constructor_1(this: *mut Self, mut l: i32) {
        (&raw mut (*this).n_).write(l);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Simple_int_ {
    pub a: i32,
}
impl Simple_int_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Simple_int_ {
    fn default() -> Self {
        unsafe { Simple_int_ { a: 2 } }
    }
}
impl Box_int_ {
    pub unsafe fn constructor_2_1(this: *mut Self, mut u: f64, mut n: i32) {
        (&raw mut (*this).k).write(((u as i32) + (n)));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Box_int_ {
    pub k: i32,
}
impl Box_int_ {
    pub unsafe fn constructor_1(this: *mut Self, mut k: i32) {
        (&raw mut (*this).k).write(k);
    }
}
impl Destructible for Box_int_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Box_int_);
        libc::printf(c"~%d\n".as_ptr() as *const libc::c_char, ((*this).k));
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(b, Box_int_::constructor_1(1));
    object!(c, Box_int_::constructor_2_1(2.5_f64, 3));
    let mut l: List_int_ = <List_int_>::default();
    object!(
        it,
        List_int__Iter::constructor_1((&mut l as *mut List_int_).cast_const())
    );
    let mut s: Simple_int_ = <Simple_int_>::default();
    object!(i, Simple_int__Iter::constructor_1(4));
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        (List_int__Iter::n(LvalueRef::bind(&raw const it))),
        (s.a),
        (i.n_),
    );
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
