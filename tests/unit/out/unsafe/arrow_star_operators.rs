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
    pub v: i32,
}
impl A {
    pub unsafe fn get(this: LvalueRef<Const<Self>>, mut x: i32) -> i32 {
        let this = this.as_ptr() as *const A;
        return ((*this).v) + (x);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for A {
    fn default() -> Self {
        unsafe { A { v: 42 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Handle_ {
    pub a: A,
}
impl Handle_ {
    pub unsafe fn operator_arrow(this: LvalueRef<Self>) -> *mut A {
        let this = this.as_ptr() as *mut Handle_;
        return &mut (*this).a as *mut A;
    }
    pub unsafe fn operator_arrow_star(
        this: LvalueRef<Self>,
        mut p: DataMemberPointer,
    ) -> LvalueRef<i32> {
        let this = this.as_ptr() as *mut Handle_;
        return LvalueRef::bind(
            &mut (*(&mut (*this).a as *mut A)
                .wrapping_byte_offset((p).offset())
                .cast::<i32>()),
        );
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Handle_ {
    fn default() -> Self {
        unsafe { Handle_ { a: <A>::default() } }
    }
}
pub unsafe fn operator_arrow_star_0(f: LvalueRef<Const<Flag>>, mut n: i32) -> i32 {
    let f = f.as_ptr() as *const Flag;
    return ((*f).bits) << (n);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Flag {
    pub bits: i32,
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut h: Handle_ = <Handle_>::default();
    let mut p: DataMemberPointer =
        DataMemberPointer::from_offset(::std::mem::offset_of!(A, v) as isize);
    (*((Handle_::operator_arrow_star(LvalueRef::bind(&raw mut h), p)).as_ptr() as *mut i32)) = 7;
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        *((Handle_::operator_arrow_star(LvalueRef::bind(&raw mut h), p)).as_ptr() as *mut i32),
        A::get(
            LvalueRef::bind(
                &raw const (*(Handle_::operator_arrow(LvalueRef::bind(&raw mut h))).cast_const()),
            ),
            1,
        ),
    );
    let mut f: Flag = Flag { bits: 3 };
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, {
        let _f: *const Flag = &f;
        operator_arrow_star_0(LvalueRef::bind(_f), 2)
    });
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, f.bits);
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
