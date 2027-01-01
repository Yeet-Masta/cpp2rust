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
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct W {
    pub b_: *mut i32,
    pub n_: i32,
    pub own_: bool,
}
impl W {
    pub unsafe fn constructor_1(this: *mut Self, mut n: i32) {
        W::constructor_2(
            this,
            n,
            (*std::cell::LazyCell::force_mut(&mut *&raw mut storage_0)).as_mut_ptr(),
        );
        (*this).own_ = true;
    }
    pub unsafe fn constructor_2(this: *mut Self, mut n: i32, mut b: *mut i32) {
        (&raw mut (*this).b_).write(std::ptr::null_mut());
        (&raw mut (*this).n_).write(0);
        (&raw mut (*this).own_).write(false);
        (*this).b_ = b;
        (*this).n_ = n;
        (*this).own_ = false;
    }
}
pub static mut storage_0: std::cell::LazyCell<[i32; 4]> =
    std::cell::LazyCell::new(|| unsafe { [1, 2, 3, 4] });
impl W {}
impl W {}
impl Destructible for W {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut W);
        libc::printf(
            c"~W %d\n".as_ptr() as *const libc::c_char,
            ((*this).own_ as i32),
        );
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(w, W::constructor_1(3));
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        (w.n_),
        (w.own_ as i32),
        (*w.b_.offset((2) as isize)),
    );
    0
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const storage_0);
}
