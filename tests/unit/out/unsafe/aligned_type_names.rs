#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C, align(8))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct BN {
    pub t: [u8; 8],
}
#[repr(C, align(16))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct C {
    pub c: libc::c_char,
    __pad0: [u8; 15],
    pub i: i32,
    pub d: libc::c_char,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct D {
    pub __base: BN,
    pub e: libc::c_char,
}
pub unsafe fn g_0() -> i32 {
    return 8_usize as i32;
}
#[repr(C, align(8))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Opt_double_ {
    pub has: bool,
    __pad0: [u8; 7],
    pub buf: [u8; 8],
}
impl Opt_double_ {
    pub unsafe fn p(this: LvalueRef<Self>) -> *mut f64 {
        let this = this.as_ptr() as *mut Opt_double_;
        return (*this).buf.as_mut_ptr() as *mut f64;
    }
    pub unsafe fn constructor_1(this: *mut Self, mut v: f64) {
        (&raw mut (*this).has).write(true);
        (&raw mut (*this).__pad0).write([0; 7]);
        (&raw mut (*this).buf).write([0_u8; 8]);
        {
            let __p: *mut f64 = ((*this).buf.as_mut_ptr() as *mut ::libc::c_void).cast();
            (__p).write(v);
            __p
        };
    }
}
impl Destructible for Opt_double_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Opt_double_;
        _ = Opt_double_::p(LvalueRef::bind(this));
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    libc::printf(
        c"%d %zu %d\n".as_ptr() as *const libc::c_char,
        8_usize as i32,
        ::std::mem::align_of::<BN>(),
        g_0(),
    );
    libc::printf(
        c"%zu %zu %zu %zu %zu\n".as_ptr() as *const libc::c_char,
        ::std::mem::size_of::<C>(),
        ::std::mem::align_of::<C>(),
        ::std::mem::offset_of!(C, i),
        ::std::mem::offset_of!(C, d),
        ::std::mem::size_of::<D>(),
    );
    let mut c: C = C {
        c: (1 as libc::c_char),
        __pad0: [0u8; 15],
        i: 2,
        d: (3 as libc::c_char),
    };
    let mut cs: [C; 2] = [c, c];
    cs[(1) as usize].i = 7;
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        cs[(0) as usize].i,
        cs[(1) as usize].i,
    );
    object!(o, Opt_double_::constructor_1(2.5_f64));
    libc::printf(
        c"%g %zu %zu %d\n".as_ptr() as *const libc::c_char,
        *Opt_double_::p(LvalueRef::bind(&raw mut o)),
        ::std::mem::size_of::<Opt_double_>(),
        ::std::mem::align_of::<Opt_double_>(),
        (((Opt_double_::p(LvalueRef::bind(&raw mut o)) as usize) as u64)
            .wrapping_rem(::std::mem::align_of::<f64>() as u64)) as i32,
    );
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
