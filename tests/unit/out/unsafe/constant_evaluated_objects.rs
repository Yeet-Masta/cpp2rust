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
    pub n: i32,
    pub m: i32,
}
impl A {
    pub unsafe fn constructor_1(this: *mut Self, mut n: i32) {
        (&raw mut (*this).n).write(n);
        (&raw mut (*this).m).write(false as i32);
    }
}
pub static mut global_0: std::cell::LazyCell<A> =
    std::cell::LazyCell::new(|| unsafe { A { n: 42, m: 1 } });
pub unsafe fn length_1() -> u32 {
    return if false { 42 } else { 1 } as u32;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct View {
    pub len: i64,
    pub str: libc::c_char,
}
impl View {
    pub unsafe fn constructor_1(this: *mut Self, mut _a0: *const libc::c_char) {
        (&raw mut (*this).len).write(length_1() as i64);
        (&raw mut (*this).str).write(0 as libc::c_char);
    }
}
pub unsafe fn pick_2(mut x: i32) -> i32 {
    {}
    return -x;
}
pub static mut ci_3: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 3 as i32 });
pub unsafe fn dyn_4(mut v: i32) -> i32 {
    let k: i32 = 4 as i32;
    let mut n: i32 = pick_2(6);
    return (((((*std::cell::LazyCell::force_mut(&mut *&raw mut local_5)).m) * (1000))
        + ((k) * (10)))
        + (n))
        + (v);
}
static mut local_5: std::cell::LazyCell<A> =
    std::cell::LazyCell::new(|| unsafe { A { n: 5, m: 1 } });
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let v: View = View {
        len: 42_i64,
        str: (0 as libc::c_char),
    };
    let arr: [A; 2] = [A { n: 1, m: 1 }, A { n: 2, m: 1 }];
    object!(automatic, A::constructor_1(3));
    libc::printf(
        c"%d %ld %d %d %d %d\n".as_ptr() as *const libc::c_char,
        (*std::cell::LazyCell::force_mut(&mut *&raw mut global_0)).m,
        v.len,
        arr[(1) as usize].m,
        automatic.m,
        *std::cell::LazyCell::force_mut(&mut *&raw mut ci_3),
        dyn_4(0),
    );
    0
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const global_0);
    std::cell::LazyCell::force(&*&raw const ci_3);
}
