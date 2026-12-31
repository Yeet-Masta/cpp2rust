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
pub struct A_3__4_ {
    pub c: usize,
    pub l: i64,
    pub d: usize,
}
impl A_3__4_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).c).write((3_u64 as usize));
        (&raw mut (*this).l).write(4_i64);
        (&raw mut (*this).d).write((3_u64 as usize));
        let mut p: *mut usize = (Box::leak(Box::new((3_u64 as usize))) as *mut usize);
        (*this).d = ((*this).d).wrapping_add((*p));
        {
            let __p = p;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
    pub unsafe fn f(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const A_3__4_);
        return (3_u64 as usize);
    }
}
pub unsafe fn g_0(x: LvalueRef<Const<usize>>) -> usize {
    let x = (x.as_ptr() as *const usize);
    return (((*x) as u64).wrapping_add((5_u64 as u64)) as usize);
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(a, A_3__4_::constructor_1());
    {
        temporary!(__tmp_0: usize = ZeroInitialization::zero_init());
        libc::printf(
            c"%zu %ld %zu %zu %zu\n".as_ptr() as *const libc::c_char,
            (a.c),
            (a.l),
            (a.d),
            (A_3__4_::f(LvalueRef::bind(&raw const a))),
            ({
                temporary!(__tmp_0 = (5_u64 as usize));
                g_0(LvalueRef::bind(&mut __tmp_0))
            }),
        )
    };
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
