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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct big_struct {
    pub d: f64,
    pub a: [i32; 9],
}
pub unsafe fn f_0() -> usize {
    return (::std::mem::size_of::<t_a_struct>() as usize)
        .wrapping_sub((::std::mem::size_of::<i32>() as usize));
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct t_a_struct {
    pub c: libc::c_char,
    pub t: i32,
}
pub unsafe fn g_1() -> usize {
    return (::std::mem::size_of::<t_a_struct_2>() as usize)
        .wrapping_sub((::std::mem::size_of::<big_struct>() as usize));
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct t_a_struct_2 {
    pub c: libc::c_char,
    pub t: big_struct,
}
pub unsafe fn h_2() -> i32 {
    let mut v: local_3 = local_3 { x: 3 };
    let mut k: kind_4 = kind_4_A;
    return (((v.x as u32).wrapping_add((k as u32))) as i32);
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct local_3 {
    pub x: i32,
}
pub type kind_4 = u32;
pub const kind_4_A: kind_4 = 4;
pub unsafe fn i_5() -> i32 {
    let mut v: local_6 = local_6 {
        y: [
            (1 as libc::c_char),
            (2 as libc::c_char),
            (3 as libc::c_char),
        ],
        z: 9_i16,
    };
    let mut k: kind_7 = kind_7_A;
    let mut w: u_8 = u_8 { a: 5 };
    return ((((((v.z as i32) + (v.y[(2) as usize] as i32)) as u32).wrapping_add((k as u32)))
        .wrapping_add((w.a as u32))) as i32);
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct local_6 {
    pub y: [libc::c_char; 3],
    pub z: i16,
}
pub type kind_7 = u32;
pub const kind_7_A: kind_7 = 8;
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union u_8 {
    pub a: i32,
    pub b: libc::c_char,
}
pub unsafe fn j_9() -> i32 {
    let mut w: u_10 = u_10 { a: 7_i64 };
    {
        let mut v: local_11 = local_11 { q: 1 };
        w.a += (v.q as i64);
    }
    return (w.b[(0) as usize] as i32);
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union u_10 {
    pub a: i64,
    pub b: [i16; 4],
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct local_11 {
    pub q: i32,
}
pub unsafe fn k_12() -> i32 {
    let mut n: num_enum = num_enum_TWO;
    return (n as i32);
}
pub type num_enum = u32;
pub const num_enum_ONE: num_enum = 1;
pub const num_enum_TWO: num_enum = 2;
pub unsafe fn l_13() -> i32 {
    let mut n: num_enum_2 = num_enum_2_TWO;
    return (n as i32);
}
pub type num_enum_2 = u32;
pub const num_enum_2_ONE: num_enum_2 = 10;
pub const num_enum_2_TWO: num_enum_2 = 11;
pub unsafe fn m_14() -> i32 {
    let mut b: box_union = box_union { a: 2_i16 };
    return ((b.a as i32) + (::std::mem::size_of::<box_union>() as i32));
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union box_union {
    pub a: i16,
}
pub unsafe fn o_15() -> i32 {
    let mut b: box_union_2 = box_union_2 { b: 3 };
    return ((b.b) + (::std::mem::size_of::<box_union_2>() as i32));
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union box_union_2 {
    pub b: i32,
    pub c: f64,
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    libc::printf(
        (c"%d %d %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (k_12()),
        (l_13()),
        (m_14()),
        (o_15()),
    );
    libc::printf(
        (c"%zu %zu %d %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (f_0()),
        (g_1()),
        (h_2()),
        (i_5()),
        (j_9()),
    );
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
