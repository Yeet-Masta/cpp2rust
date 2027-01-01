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
pub struct V {
    pub v: [i32; 4],
}
impl V {
    pub unsafe fn operator_index_1(this: LvalueRef<Self>, mut i: u32) -> LvalueRef<i32> {
        let this = this.as_ptr() as *mut V;
        return LvalueRef::bind((*this).v.as_mut_ptr().offset((i) as isize) as *mut i32);
    }
    pub unsafe fn operator_index_2(
        this: LvalueRef<Const<Self>>,
        mut i: u32,
    ) -> LvalueRef<Const<i32>> {
        let this = this.as_ptr() as *const V;
        return LvalueRef::bind((*this).v.as_ptr().offset((i) as isize) as *const i32);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for V {
    fn default() -> Self {
        unsafe { V { v: [1, 2, 3, 4] } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct M {
    pub m: [[i32; 3]; 2],
}
impl M {
    pub unsafe fn row(this: LvalueRef<Self>, mut i: u32) -> *mut [i32; 3] {
        let this = this.as_ptr() as *mut M;
        return (*this).m.as_mut_ptr().offset((i) as isize) as *mut [i32; 3];
    }
    pub unsafe fn at(
        this: LvalueRef<Const<Self>>,
        mut i: u32,
        mut j: u32,
    ) -> LvalueRef<Const<i32>> {
        let this = this.as_ptr() as *const M;
        return LvalueRef::bind(
            ((*this).m.as_ptr().offset((i) as isize) as *const i32).offset((j) as isize)
                as *const i32,
        );
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for M {
    fn default() -> Self {
        unsafe {
            M {
                m: [[1, 2, 3], [4, 5, 6]],
            }
        }
    }
}
pub unsafe fn sum_0(v: LvalueRef<Const<V>>) -> i32 {
    let v = v.as_ptr() as *const V;
    let mut s: i32 = 0;
    let mut i: u32 = 0_u32;
    {
        let mut p: *const i32 = &(*((V::operator_index_2(LvalueRef::bind(&raw const (*v)), i))
            .as_ptr() as *const i32)) as *const i32;
        'loop_: while (i) < (4_u32) {
            'for_body: {
                s += *p;
            }
            p = &(*((V::operator_index_2(LvalueRef::bind(&raw const (*v)), *i.prefix_inc()))
                .as_ptr() as *const i32)) as *const i32;
        }
    }
    return s;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut v: V = <V>::default();
    (*((V::operator_index_1(LvalueRef::bind(&raw mut v), 1_u32)).as_ptr() as *mut i32)) = 20;
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        sum_0(LvalueRef::bind(&v)),
        ((((&mut (*((V::operator_index_1(LvalueRef::bind(&raw mut v), 4_u32)).as_ptr() as *mut i32))
            as *mut i32) as usize)
            .wrapping_sub(
                (&mut (*((V::operator_index_1(LvalueRef::bind(&raw mut v), 0_u32)).as_ptr()
                    as *mut i32)) as *mut i32) as usize,
            )
            .cast_signed() / ::std::mem::size_of::<i32>().cast_signed()) as i64) as i32,
    );
    let mut a: [i32; 3] = [7, 8, 9];
    let mut e: *mut i32 = a.as_mut_ptr().offset((3) as isize) as *mut i32;
    let first: *mut i32 = &mut a[(0) as usize];
    let last: *mut i32 = a.as_mut_ptr().offset((3) as isize) as *mut i32;
    (*first) = 70;
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (((e as usize)
            .wrapping_sub(a.as_mut_ptr() as usize)
            .cast_signed()
            / ::std::mem::size_of::<i32>().cast_signed()) as i64) as i32,
        ((((last) as usize)
            .wrapping_sub((first) as usize)
            .cast_signed()
            / ::std::mem::size_of::<i32>().cast_signed()) as i64) as i32,
    );
    let mut m: M = <M>::default();
    (*M::row(LvalueRef::bind(&raw mut m), 1_u32))[(2) as usize] = 60;
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        *((M::at(LvalueRef::bind(&raw const m), 1_u32, 2_u32)).as_ptr() as *const i32),
        *((M::at(LvalueRef::bind(&raw const m), 0_u32, 1_u32)).as_ptr() as *const i32),
        (((((M::at(LvalueRef::bind(&raw const m), 1_u32, 3_u32)).as_ptr() as *const i32) as usize)
            .wrapping_sub(
                ((M::at(LvalueRef::bind(&raw const m), 1_u32, 0_u32)).as_ptr() as *const i32)
                    as usize,
            )
            .cast_signed()
            / ::std::mem::size_of::<i32>().cast_signed()) as i64) as i32,
    );
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
