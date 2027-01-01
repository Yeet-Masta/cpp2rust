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
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct N_counter {
    __empty: EmptyObject,
}
impl N_counter {
    pub unsafe fn constructor_1(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut count_0)).prefix_inc();
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<N_counter>>) {
        let _a0 = _a0.as_ptr() as *const N_counter;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut count_0)).prefix_inc();
    }
}
impl Destructible for N_counter {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut N_counter;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut count_0)).prefix_dec();
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct N_other {
    pub id: i32,
    pub flag: bool,
}
impl N_other {
    pub unsafe fn constructor_1(this: *mut Self, mut i: i32) {
        (&raw mut (*this).id).write(i);
        (&raw mut (*this).flag).write(false);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut n_1)).prefix_inc();
    }
    pub unsafe fn reset() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut n_1)) = 0;
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    libc::puts(c"ok".as_ptr());
    let mut p: *mut tc_int_ = std::ptr::null_mut();
    0
}
pub static mut count_0: std::cell::LazyCell<u64> =
    std::cell::LazyCell::new(|| unsafe { unsafe { <u64>::zero_init() } });

pub static mut n_1: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { unsafe { <i32>::zero_init() } });

#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct tc_int_;
pub unsafe fn __cpp2rust_init_globals() {}
