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
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct O {
    pub v: i32,
}
impl O {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<O>>) {
        let o = (o.as_ptr() as *const O);
        (&raw mut (*this).v).write((((*o).v) + (1)));
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct R {
    pub p: *mut i32,
}
impl R {
    pub unsafe fn constructor_1(this: *mut Self, p: LvalueRef<i32>) {
        let p = (p.as_ptr() as *mut i32);
        (&raw mut (*this).p).write(p);
    }
    pub unsafe fn to_O(this: LvalueRef<Self>, __return: *mut O) {
        let this = (this.as_ptr() as *mut R);
        O::constructor_1(__return, (*(*this).p));
        return;
    }
}
impl Destructible for R {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut R);
        (*(*this).p).postfix_inc();
    }
}
#[repr(C)]
#[derive(
    TypeTraits, CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable,
)]
#[memberwise(copy_assign)]
pub struct S {
    pub p: [i32; 3],
}
impl S {
    pub unsafe fn constructor_1(this: *mut Self, mut x: i32) {
        (&raw mut (*this).p).write([x, 0_i32, 0_i32]);
    }
    pub unsafe fn to_i32(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const S);
        return (*this).p[(0) as usize];
    }
    pub unsafe fn get(this: RvalueRef<Self>) -> i32 {
        let this = (this.as_ptr() as *mut S);
        return (*this).p[(0) as usize].postfix_inc();
    }
    pub unsafe fn ref_(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = (this.as_ptr() as *mut S);
        return LvalueRef::bind(&mut (*this).p[(0) as usize]);
    }
}
pub unsafe fn f_0(__return: *mut O, mut x: i32) {
    object!(r, R::constructor_1(LvalueRef::bind(&mut x)));
    R::to_O(LvalueRef::bind(&raw mut r), __return);
    return;
}
pub unsafe fn g_1(mut x: i32) -> i32 {
    object!(r, S::constructor_1(x));
    return S::to_i32(LvalueRef::bind(&raw const r));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    {
        temporary!(__tmp_0: O = ZeroInitialization::zero_init());
        libc::printf(
            c"%d %d\n".as_ptr() as *const libc::c_char,
            ((*temporary!(__tmp_0, f_0(&raw mut __tmp_0, 4,))).v),
            (g_1(5)),
        )
    };
    object!(s, S::constructor_1(7));
    let mut a: i32 = S::get(RvalueRef::bind(&raw mut s));
    a += S::get(RvalueRef::bind(&raw mut s));
    (*((S::ref_(LvalueRef::bind(&raw mut s))).as_ptr() as *mut i32)) += 10;
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (a),
        (s.p[(0) as usize]),
    );
    0
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct itimerspec {
    pub it_interval: ::libc::timespec,
    pub it_value: ::libc::timespec,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union sigval {
    pub sival_int: i32,
    pub sival_ptr: *mut ::libc::c_void,
}
pub unsafe fn __cpp2rust_init_globals() {}
