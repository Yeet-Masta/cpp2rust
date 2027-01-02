#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut in_place_index_0: std::cell::LazyCell<std_in_place_index_t_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_0_>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct B_int_ {
    pub v: i32,
}
impl B_int_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<B_int_>>) {
        let o = o.as_ptr() as *const B_int_;
        (&raw mut (*this).v).write(((*o).v) + (1));
    }
    pub unsafe fn constructor_3(this: *mut Self, o: RvalueRef<B_int_>) {
        let o = o.as_ptr() as *mut B_int_;
        this.write(<B_int_>::default());
        swap((&mut (*this).v).bind_lvalue(), (&mut (*o).v).bind_lvalue());
    }
}
impl Default for B_int_ {
    fn default() -> Self {
        unsafe { B_int_ { v: 1 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct D {
    pub __base: B_int_,
}
impl D {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<D>>) {
        let o = o.as_ptr() as *const D;
        B_int_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind((&raw const (*o).__base).cast_mut()),
        );
    }
    pub unsafe fn constructor_3(this: *mut Self, o: RvalueRef<D>) {
        let o = o.as_ptr() as *mut D;
        B_int_::constructor_3(&raw mut (*this).__base, RvalueRef::bind(&mut (*o).__base));
    }
}
impl Default for D {
    fn default() -> Self {
        unsafe {
            D {
                __base: <B_int_>::default(),
            }
        }
    }
}
pub unsafe fn get_1(b: LvalueRef<B_int_>) -> i32 {
    let b = b.as_ptr() as *mut B_int_;
    return (*b).v;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut d: D = <D>::default();
    d.__base.v = 5;
    object!(c, D::constructor_2(LvalueRef::bind(&d)));
    object!(e, D::constructor_3(RvalueRef::bind(&mut d)));
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        c.__base.v,
        e.__base.v,
        d.__base.v,
    );
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        get_1(LvalueRef::bind(&mut c.__base)),
    );
    (e.__base).v = 3;
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, e.__base.v);
    0
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_index_0);
}
