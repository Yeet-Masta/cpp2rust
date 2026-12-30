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
#[derive(CppRecord, MoveAssignable)]
pub struct T {
    pub n: *const libc::c_char,
}
impl T {
    pub unsafe fn constructor_1(this: *mut Self, mut n: *const libc::c_char) {
        (&raw mut (*this).n).write(n);
        libc::printf(c"+%s ".as_ptr() as *const libc::c_char, (n));
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<T>>) {
        let o = (o.as_ptr() as *const T);
        (&raw mut (*this).n).write((*o).n);
        libc::printf(c"c%s ".as_ptr() as *const libc::c_char, ((*this).n));
    }
    pub unsafe fn constructor_3(this: *mut Self, o: RvalueRef<T>) {
        let o = (o.as_ptr() as *mut T);
        (&raw mut (*this).n).write((*o).n);
        libc::printf(c"m%s ".as_ptr() as *const libc::c_char, ((*this).n));
    }
}
impl CopyAssignable for T {
    unsafe fn copy_assign(this: LvalueRef<Self>, o: LvalueRef<Const<T>>) -> LvalueRef<T> {
        let this = (this.as_ptr() as *mut T);
        let o = (o.as_ptr() as *const T);
        libc::printf(c"=%s ".as_ptr() as *const libc::c_char, ((*o).n));
        (*this).n = (*o).n;
        return LvalueRef::bind(&mut (*this));
    }
}
impl Destructible for T {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut T);
        libc::printf(c"-%s ".as_ptr() as *const libc::c_char, ((*this).n));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct X {
    pub __base: T,
    pub m: T,
}
impl Upcast<T> for X {
    unsafe fn upcast(__p: *mut X) -> *mut T {
        (base_ptr!(__p, __base) as *mut T)
    }
}
impl Downcast<X> for T {
    unsafe fn downcast(__p: *mut T) -> *mut X {
        (derived_ptr!(__p, X, __base) as *mut X)
    }
}
impl X {
    pub unsafe fn constructor_1(this: *mut Self) {
        T::constructor_1(&raw mut (*this).__base, c"X".as_ptr());
        T::constructor_1(&raw mut (*this).m, c"xm".as_ptr());
        libc::printf(c"X() ".as_ptr() as *const libc::c_char);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<X>>) {
        let _a0 = (_a0.as_ptr() as *const X);
        T::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        T::constructor_2(&raw mut (*this).m, LvalueRef::bind(&(*_a0).m));
    }
}
impl Destructible for X {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut X);
        libc::printf(c"~X ".as_ptr() as *const libc::c_char);
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).m));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Y {
    pub __base: X,
    pub k: T,
    pub v: i32,
}
impl Upcast<X> for Y {
    unsafe fn upcast(__p: *mut Y) -> *mut X {
        (base_ptr!(__p, __base) as *mut X)
    }
}
impl Downcast<Y> for X {
    unsafe fn downcast(__p: *mut X) -> *mut Y {
        (derived_ptr!(__p, Y, __base) as *mut Y)
    }
}
impl Upcast<T> for Y {
    unsafe fn upcast(__p: *mut Y) -> *mut T {
        (base_ptr!(__p, __base.__base) as *mut T)
    }
}
impl Downcast<Y> for T {
    unsafe fn downcast(__p: *mut T) -> *mut Y {
        (derived_ptr!(__p, Y, __base.__base) as *mut Y)
    }
}
impl Y {
    pub unsafe fn constructor_1(this: *mut Self) {
        X::constructor_1(&raw mut (*this).__base);
        T::constructor_1(&raw mut (*this).k, c"yk".as_ptr());
        (&raw mut (*this).v).write(1);
        libc::printf(c"Y() ".as_ptr() as *const libc::c_char);
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<Y>>) {
        let o = (o.as_ptr() as *const Y);
        X::constructor_3(&raw mut (*this).__base, LvalueRef::bind(&(*o).__base));
        T::constructor_2(&raw mut (*this).k, LvalueRef::bind(&(*o).k));
        (&raw mut (*this).v).write((*o).v);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct L {
    pub l: i32,
}
impl L {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).l).write(0);
        libc::printf(c"L ".as_ptr() as *const libc::c_char);
    }
}
impl Destructible for L {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut L);
        libc::printf(c"~L ".as_ptr() as *const libc::c_char);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct R {
    pub r: i32,
}
impl R {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).r).write(0);
        libc::printf(c"R ".as_ptr() as *const libc::c_char);
    }
}
impl Destructible for R {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut R);
        libc::printf(c"~R ".as_ptr() as *const libc::c_char);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct LR {
    pub __base: R,
    pub __base_1: L,
    pub t: T,
}
impl Upcast<R> for LR {
    unsafe fn upcast(__p: *mut LR) -> *mut R {
        (base_ptr!(__p, __base) as *mut R)
    }
}
impl Downcast<LR> for R {
    unsafe fn downcast(__p: *mut R) -> *mut LR {
        (derived_ptr!(__p, LR, __base) as *mut LR)
    }
}
impl Upcast<L> for LR {
    unsafe fn upcast(__p: *mut LR) -> *mut L {
        (base_ptr!(__p, __base_1) as *mut L)
    }
}
impl Downcast<LR> for L {
    unsafe fn downcast(__p: *mut L) -> *mut LR {
        (derived_ptr!(__p, LR, __base_1) as *mut LR)
    }
}
impl LR {
    pub unsafe fn constructor_1(this: *mut Self) {
        R::constructor_1(&raw mut (*this).__base);
        L::constructor_1(&raw mut (*this).__base_1);
        T::constructor_1(&raw mut (*this).t, c"t".as_ptr());
        libc::printf(c"LR ".as_ptr() as *const libc::c_char);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<LR>>) {
        let _a0 = (_a0.as_ptr() as *const LR);
        (&raw mut (*this).__base).write((*_a0).__base.clone());
        (&raw mut (*this).__base_1).write((*_a0).__base_1.clone());
        T::constructor_2(&raw mut (*this).t, LvalueRef::bind(&(*_a0).t));
    }
}
impl Destructible for LR {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut LR);
        libc::printf(c"~LR ".as_ptr() as *const libc::c_char);
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).t));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base_1));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
    }
}
pub unsafe fn make_0(__return: *mut Y) {
    object!(y, Y::constructor_1());
    y.v = 4;
    Y::constructor_2(__return, LvalueRef::bind(&y));
    return;
}
pub unsafe fn byval_1(x: ParameterObject<X>) {
    let x = (x.as_ptr() as *mut X);
    libc::printf(c"in ".as_ptr() as *const libc::c_char);
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    {
        object!(a, Y::constructor_1());
        libc::printf(c"\n".as_ptr() as *const libc::c_char);
        object!(b, Y::constructor_2(LvalueRef::bind(&a)));
        libc::printf(c"\n".as_ptr() as *const libc::c_char);
        assign!(b = a);
        libc::printf(c"\n".as_ptr() as *const libc::c_char);
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    {
        object!(lr, LR::constructor_1());
        let mut l: *mut L = (&mut lr.__base_1 as *mut L);
        (*l).l = 3;
        libc::printf(c"%d ".as_ptr() as *const libc::c_char, (lr.__base_1.l));
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    {
        object!(y, Y::constructor_1());
        libc::printf(c"| ".as_ptr() as *const libc::c_char);
        {
            temporary!(__tmp_0: X = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_0,
                    X::constructor_3(&raw mut __tmp_0, LvalueRef::bind(&y.__base))
                );
                byval_1(ParameterObject::bind(&mut __tmp_0))
            })
        };
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    let mut p: *mut Y = {
        let __p: *mut Y = Box::leak(Box::new(<Y>::zero_init()));
        Y::constructor_1(__p);
        __p
    };
    {
        let __p = p;
        if !__p.is_null() {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    {
        let mut arr: [Y; 2] = ZeroInitialization::zero_init();
        for __tmp_1 in 0..2 {
            Y::constructor_1(&raw mut (*&raw mut arr)[__tmp_1]);
        }
        let _dtor_arr = DestroyGuard::new(&raw mut arr);
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
