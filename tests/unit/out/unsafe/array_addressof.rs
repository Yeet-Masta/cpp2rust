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
pub unsafe fn begin_0(arr_: *mut [i32; 3]) -> *mut i32 {
    return (*arr_).as_mut_ptr();
}
impl V_intarr3arr_ {
    pub unsafe fn constructor_1_1(this: *mut Self, t: *mut [i32; 3]) {
        (&raw mut (*this).r).write((t));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct V_intarr3arr_ {
    pub r: *mut [i32; 3],
}
impl V_intarr3arr_ {
    pub unsafe fn begin(this: LvalueRef<Const<Self>>) -> *mut i32 {
        let this = (this.as_ptr() as *const V_intarr3arr_);
        return begin_0(&mut (*(*this).r));
    }
    pub unsafe fn base(this: LvalueRef<Const<Self>>) -> *mut [i32; 3] {
        let this = (this.as_ptr() as *const V_intarr3arr_);
        return &mut (*(*this).r);
    }
}
pub unsafe fn test_aa_1() {
    let mut a: [i32; 3] = [1, 2, 3];
    let mut p: *mut [i32; 3] = (&mut a as *mut [i32; 3]);
    (*p)[(1) as usize] = 7;
    libc::printf(c"%d ".as_ptr() as *const libc::c_char, (a[(1) as usize]));
    let mut q: *mut [i32; 3] = (&mut a as *mut [i32; 3]);
    (*q)[(2) as usize] = 8;
    object!(v, V_intarr3arr_::constructor_1_1(&mut a));
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (*(V_intarr3arr_::begin(LvalueRef::bind(&raw const v)).offset((1) as isize))),
        ((*V_intarr3arr_::base(LvalueRef::bind(&raw const v)))[(2) as usize]),
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_aa_1();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
