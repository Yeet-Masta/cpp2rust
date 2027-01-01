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
pub struct Indexer_0 {
    pub total: i32,
}
impl Indexer_0 {
    pub unsafe fn add(this: LvalueRef<Self>, mut i: i32) {
        let this = (this.as_ptr() as *mut Indexer_0);
        (*this).total += i;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn run_2_2(mut p: *const i32) -> Indexer_0 {
        let mut i: Indexer_0 = <Indexer_0>::default();
        Indexer_0::step_1_2(LvalueRef::bind(&raw mut i), p);
        return i;
    }
    pub unsafe fn run_2_1(mut p: *const i32) -> Indexer_0 {
        let mut i: Indexer_0 = <Indexer_0>::default();
        Indexer_0::step_1_1(LvalueRef::bind(&raw mut i), p);
        return i;
    }
    pub unsafe fn get_4_int(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const Indexer_0);
        return (*this).total;
    }
}
impl Default for Indexer_0 {
    fn default() -> Self {
        unsafe { Indexer_0 { total: 0 } }
    }
}
impl Indexer_0 {
    pub unsafe fn step_1_2(this: LvalueRef<Self>, mut p: *const i32) {
        let this = (this.as_ptr() as *mut Indexer_0);
        Indexer_0::add(LvalueRef::bind(this), (*p.offset((0) as isize)));
        Indexer_0::add(LvalueRef::bind(this), (*p.offset((1) as isize)));
    }
}
impl Indexer_0 {
    pub unsafe fn step_1_1(this: LvalueRef<Self>, mut p: *const i32) {
        let this = (this.as_ptr() as *mut Indexer_0);
        Indexer_0::add(LvalueRef::bind(this), ((*p.offset((0) as isize)) * (100)));
    }
}
impl Indexer_0 {
    pub unsafe fn get_4_double(this: LvalueRef<Const<Self>>) -> f64 {
        let this = (this.as_ptr() as *const Indexer_0);
        return (((*this).total as f64) / (2_f64));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Inside {
    __empty: u8,
}
impl Inside {
    pub unsafe fn f_1_1(this: LvalueRef<Self>) -> i32 {
        let this = (this.as_ptr() as *mut Inside);
        return 100;
    }
    pub unsafe fn f_1_2(this: LvalueRef<Self>) -> i32 {
        let this = (this.as_ptr() as *mut Inside);
        return 2;
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: [i32; 2] = [3, 4];
    {
        temporary!(__tmp_0: Indexer_0 = ZeroInitialization::zero_init());
        temporary!(__tmp_1: Indexer_0 = ZeroInitialization::zero_init());
        libc::printf(
            c"%d %d %g %d\n".as_ptr() as *const libc::c_char,
            (Indexer_0::run_2_2((a.as_mut_ptr()).cast_const()).total),
            (Indexer_0::run_2_1((a.as_mut_ptr()).cast_const()).total),
            (Indexer_0::get_4_double(LvalueRef::bind(
                &(*(temporary!(__tmp_0 = Indexer_0::run_2_2((a.as_mut_ptr()).cast_const(),)))),
            ))),
            (Indexer_0::get_4_int(LvalueRef::bind(
                &(*(temporary!(__tmp_1 = Indexer_0::run_2_1((a.as_mut_ptr()).cast_const(),)))),
            ))),
        )
    };
    let mut i: Inside = <Inside>::default();
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (Inside::f_1_1(LvalueRef::bind(&raw mut i))),
        (Inside::f_1_2(LvalueRef::bind(&raw mut i))),
    );
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
