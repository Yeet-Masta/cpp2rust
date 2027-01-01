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
pub struct Mix_P_ {
    __empty: EmptyObject,
}
impl Mix_P_ {
    pub unsafe fn thiz(this: LvalueRef<Const<Self>>) -> *const P {
        let this = this.as_ptr() as *const Mix_P_;
        return derived_ptr!(this, P, __base) as *const P;
    }
    pub unsafe fn a(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const Mix_P_;
        return (*Mix_P_::thiz(LvalueRef::bind(this))).x;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Mix_Q_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Next_P_ {
    __empty: EmptyObject,
}
impl Next_P_ {
    pub unsafe fn thiz(this: LvalueRef<Self>) -> *mut P {
        let this = this.as_ptr() as *mut Next_P_;
        return derived_ptr!(this, P, __base) as *mut P;
    }
    pub unsafe fn inc(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Next_P_;
        (*Next_P_::thiz(LvalueRef::bind(this))).x.postfix_inc();
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Next_Q_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Both_P_ {
    pub __base: EmptyBase<Mix_P_>,
    pub __base_1: EmptyBase<Next_P_>,
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Both_Q_ {
    pub __base: EmptyBase<Mix_Q_>,
    pub __base_1: EmptyBase<Next_Q_>,
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct P {
    pub __base: EmptyBase<Both_P_>,
    pub x: i32,
    pub y: i32,
}
impl P {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for P {
    fn default() -> Self {
        unsafe {
            P {
                __base: EmptyBase::new(<Both_P_>::default()),
                x: 3,
                y: 4,
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Q {
    pub __base: EmptyBase<Both_Q_>,
    pub __base_1: P,
    pub z: i64,
}
impl Q {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Q {
    fn default() -> Self {
        unsafe {
            Q {
                __base: EmptyBase::new(<Both_Q_>::default()),
                __base_1: <P>::default(),
                z: 5_i64,
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union EU {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct HasEU {
    pub e: EU,
    pub k: i32,
}
impl HasEU {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for HasEU {
    fn default() -> Self {
        unsafe {
            HasEU {
                e: <EU>::default(),
                k: 9,
            }
        }
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut p: P = <P>::default();
    Next_P_::inc(LvalueRef::bind(
        &raw mut (*(&raw const (*(&raw const p.__base).cast_mut().cast::<Both_P_>()).__base_1)
            .cast_mut()
            .cast::<Next_P_>()),
    ));
    Next_P_::inc(LvalueRef::bind(
        &raw mut (*(&raw const (*(&raw const p.__base).cast_mut().cast::<Both_P_>()).__base_1)
            .cast_mut()
            .cast::<Next_P_>()),
    ));
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        Mix_P_::a(LvalueRef::bind(
            &raw const (*(&raw const (*(&raw const p.__base).cast_mut().cast::<Both_P_>()).__base)
                .cast_mut()
                .cast::<Mix_P_>()),
        )),
        (((&mut p as *mut P) as *mut ::libc::c_void)
            == ((&mut (*(&raw const (*(&raw const p.__base).cast_mut().cast::<Both_P_>()).__base_1)
                .cast_mut()
                .cast::<Next_P_>()) as *mut Next_P_) as *mut ::libc::c_void)) as i32,
        (((&mut p as *mut P) as *mut ::libc::c_void)
            == ((&mut (*(&raw const (*(&raw const p.__base).cast_mut().cast::<Both_P_>()).__base)
                .cast_mut()
                .cast::<Mix_P_>()) as *mut Mix_P_) as *mut ::libc::c_void)) as i32,
    );
    let b: *mut Both_P_ = &mut (*(&raw const p.__base).cast_mut().cast::<Both_P_>());
    let n: *mut Next_P_ = &mut (*(&raw const (*b).__base_1).cast_mut().cast::<Next_P_>());
    Next_P_::inc(LvalueRef::bind(&raw mut (*n)));
    let m: *mut Mix_P_ = &mut (*(&raw const (*b).__base).cast_mut().cast::<Mix_P_>());
    libc::printf(
        c"%d %zu\n".as_ptr() as *const libc::c_char,
        Mix_P_::a(LvalueRef::bind(&raw const (*m))),
        ::std::mem::size_of::<P>(),
    );
    let mut q: Q = <Q>::default();
    Next_P_::inc(LvalueRef::bind(
        &raw mut (*(&raw const (*(&raw const q.__base_1.__base).cast_mut().cast::<Both_P_>())
            .__base_1)
            .cast_mut()
            .cast::<Next_P_>()),
    ));
    libc::printf(
        c"%d %ld %zu %d\n".as_ptr() as *const libc::c_char,
        Mix_P_::a(LvalueRef::bind(
            &raw const (*(&raw const (*(&raw const q.__base_1.__base)
                .cast_mut()
                .cast::<Both_P_>())
            .__base)
                .cast_mut()
                .cast::<Mix_P_>()),
        )),
        q.z,
        ::std::mem::size_of::<Q>(),
        (((&mut q as *mut Q) as *mut ::libc::c_void)
            == ((&mut q.__base_1 as *mut P) as *mut ::libc::c_void)) as i32,
    );
    let mut u: EU = <EU>::default();
    let mut v: EU = u;
    let mut h: HasEU = <HasEU>::default();
    libc::printf(
        c"%d %zu %zu\n".as_ptr() as *const libc::c_char,
        h.k,
        ::std::mem::size_of::<EU>(),
        ::std::mem::size_of::<HasEU>(),
    );
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
