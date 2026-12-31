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
pub struct S {
    __empty: u8,
}
impl S {
    pub unsafe fn n(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const S);
        return 3_usize;
    }
    pub unsafe fn p(this: LvalueRef<Self>) -> *mut usize {
        let this = (this.as_ptr() as *mut S);
        return std::ptr::null_mut();
    }
}
pub unsafe fn f_0(mut a: usize) -> usize {
    return a;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct W_unsigned_long__unsigned_long_ {
    pub p: Option<unsafe fn(u64) -> u64>,
}
impl W_unsigned_long__unsigned_long_ {
    pub unsafe fn go(this: LvalueRef<Self>, mut a: u64) -> u64 {
        let this = (this.as_ptr() as *mut W_unsigned_long__unsigned_long_);
        return ((*this).p).unwrap()(a);
    }
}
pub unsafe fn w_1(mut p: Option<unsafe fn(u64) -> u64>) -> W_unsigned_long__unsigned_long_ {
    return W_unsigned_long__unsigned_long_ { p: p };
}
pub unsafe fn call_2(
    mut m: MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<S>>) -> u64>>,
    c: LvalueRef<S>,
) -> u64 {
    let c = (c.as_ptr() as *mut S);
    return m.call(LvalueRef::bind(c));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut x: W_unsigned_long__unsigned_long_ =
        w_1(std::mem::transmute::<
            Option<unsafe fn(usize) -> usize>,
            Option<unsafe fn(u64) -> u64>,
        >((Some(f_0 as unsafe fn(usize) -> usize))));
    libc::printf(
        c"%zu\n".as_ptr() as *const libc::c_char,
        (W_unsigned_long__unsigned_long_::go(LvalueRef::bind(&raw mut x), 4_u64)),
    );
    let mut q: Option<unsafe fn(u64) -> u64> = std::mem::transmute::<
        Option<unsafe fn(usize) -> usize>,
        Option<unsafe fn(u64) -> u64>,
    >(Some(f_0 as unsafe fn(usize) -> usize));
    libc::printf(
        c"%lu\n".as_ptr() as *const libc::c_char,
        ((q).unwrap()(5_u64)),
    );
    let mut s: S = <S>::default();
    libc::printf(
        c"%zu\n".as_ptr() as *const libc::c_char,
        (call_2(
            (MemberFunctionPointer::new(Some(S::n as unsafe fn(LvalueRef<Const<S>>) -> usize)))
                .convert::<unsafe fn(LvalueRef<Const<S>>) -> u64>(0),
            LvalueRef::bind(&mut s),
        )),
    );
    let mut m: MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<S>>) -> u64>> =
        (MemberFunctionPointer::new(Some(S::n as unsafe fn(LvalueRef<Const<S>>) -> usize)))
            .convert::<unsafe fn(LvalueRef<Const<S>>) -> u64>(0);
    libc::printf(
        c"%lu\n".as_ptr() as *const libc::c_char,
        (m.call(LvalueRef::bind(&s))),
    );
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
