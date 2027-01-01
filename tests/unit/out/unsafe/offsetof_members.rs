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
    pub b0: i32,
    pub b1: [i16; 4],
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct D {
    pub __base: B,
    pub d: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct E2 {
    pub pad: libc::c_char,
    pub ds: [D; 3],
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union U {
    pub u32: u32,
    pub u16: [u16; 2],
    pub u8: [u8; 4],
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct anon_0 {
    pub q: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union anon_1 {
    pub z: i32,
    pub zz: [i16; 2],
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct G {
    pub cp: i32,
    pub var1: U,
    pub var2: U,
    pub in_: [anon_0; 2],
    pub anon_1: anon_1,
}
pub fn main() {
    let mut args: Vec<Vec<u8>> = std::env::args()
        .map(|arg| arg.as_bytes().to_vec())
        .collect();
    args.iter_mut().for_each(|v| v.push(0));
    let mut argv: Vec<*mut libc::c_char> = args
        .iter()
        .map(|arg| arg.as_ptr() as *mut libc::c_char)
        .collect();
    argv.push(::std::ptr::null_mut());
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0((argv.len() - 1) as i32, argv.as_mut_ptr()) as i32)
    }
}
unsafe fn main_0(mut argc: i32, mut _a1: *mut *mut libc::c_char) -> i32 {
    libc::printf(
        c"%zu %zu\n".as_ptr() as *const libc::c_char,
        ::std::mem::offset_of!(G, var2.u16) + 1_usize * ::std::mem::size_of::<u16>(),
        ::std::mem::offset_of!(G, in_)
            + 1_usize * ::std::mem::size_of::<anon_0>()
            + ::std::mem::offset_of!(anon_0, q),
    );
    libc::printf(
        c"%zu %zu %zu\n".as_ptr() as *const libc::c_char,
        ::std::mem::offset_of!(D, __base.b1),
        ::std::mem::offset_of!(D, __base.b1) + 2_usize * ::std::mem::size_of::<i16>(),
        ::std::mem::offset_of!(D, d),
    );
    libc::printf(
        c"%zu %zu\n".as_ptr() as *const libc::c_char,
        ::std::mem::offset_of!(E2, ds)
            + 2_usize * ::std::mem::size_of::<D>()
            + ::std::mem::offset_of!(D, __base.b1)
            + 1_usize * ::std::mem::size_of::<i16>(),
        ::std::mem::offset_of!(E2, ds)
            + (argc) as usize * ::std::mem::size_of::<D>()
            + ::std::mem::offset_of!(D, __base.b0),
    );
    libc::printf(
        c"%zu %zu\n".as_ptr() as *const libc::c_char,
        ::std::mem::offset_of!(G, anon_1.zz) + 1_usize * ::std::mem::size_of::<i16>(),
        ::std::mem::offset_of!(G, var1.u8) + ((argc) + (1)) as usize * ::std::mem::size_of::<u8>(),
    );
    let mut d: D = <D>::default();
    d.__base.b1[(1) as usize] = 3_i16;
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        d.__base.b1[(1) as usize] as i32,
    );
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
