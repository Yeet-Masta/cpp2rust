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
#[derive(CppRecord)]
pub struct N {
    pub p: *mut i32,
}
impl N {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut q: *mut i32) {
        (&raw mut (*this).p).write(q);
    }
    pub unsafe fn constructor_3(this: *mut Self, o: RvalueRef<N>) {
        let o = o.as_ptr() as *mut N;
        (&raw mut (*this).p).write((*o).p);
        (*o).p = std::ptr::null_mut();
    }
}
impl Destructible for N {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut N;
        if !((*this).p).is_null() {
            (*(*this).p).postfix_inc();
        }
    }
}
impl Default for N {
    fn default() -> Self {
        unsafe {
            N {
                p: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
pub struct W {
    pub a: N,
    pub x: i32,
    pub b: N,
}
impl W {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<W>) {
        let _a0 = _a0.as_ptr() as *mut W;
        N::constructor_3(&raw mut (*this).a, RvalueRef::bind(&mut (*_a0).a));
        (&raw mut (*this).x).write((*_a0).x);
        N::constructor_3(&raw mut (*this).b, RvalueRef::bind(&mut (*_a0).b));
    }
}
impl Default for W {
    fn default() -> Self {
        unsafe {
            W {
                a: <N>::default(),
                x: 3,
                b: <N>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
pub struct V {
    pub __base: W,
    pub c: N,
}
impl V {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<V>) {
        let _a0 = _a0.as_ptr() as *mut V;
        W::constructor_3(&raw mut (*this).__base, RvalueRef::bind(&mut (*_a0).__base));
        N::constructor_3(&raw mut (*this).c, RvalueRef::bind(&mut (*_a0).c));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for V {
    fn default() -> Self {
        unsafe {
            V {
                __base: <W>::default(),
                c: <N>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Vec_W_ {
    pub a: *mut W,
    pub n: i32,
}
impl Vec_W_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn add(this: LvalueRef<Self>) -> *mut W {
        let this = this.as_ptr() as *mut Vec_W_;
        return {
            let __p: *mut W = (((*this).a.offset(((*this).n.postfix_inc()) as isize))
                as *mut ::libc::c_void)
                .cast();
            (__p).write(<W>::default());
            __p
        };
    }
    pub unsafe fn pop(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Vec_W_;
        Destructible::destroy(ReferenceBinding::bind_lvalue(
            (*this).a.offset((*(*this).n.prefix_dec()) as isize),
        ));
    }
    pub unsafe fn last(this: LvalueRef<Const<Self>>) -> *const W {
        let this = this.as_ptr() as *const Vec_W_;
        return ((*this).a.offset((((*this).n) - (1)) as isize)).cast_const();
    }
    pub unsafe fn get(this: LvalueRef<Self>, mut out: *mut *const W) {
        let this = this.as_ptr() as *mut Vec_W_;
        (*out) = ((*this).a.offset((((*this).n) - (1)) as isize)).cast_const();
    }
}
impl Destructible for Vec_W_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Vec_W_;
        let mut p: *mut W = (*this)
            .a
            .offset(((*this).n) as isize)
            .offset(-((1) as isize));
        {
            let mut i: i32 = (*this).n;
            'loop_: while i != 0 {
                'for_body: {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(p.postfix_dec()));
                }
                i.postfix_dec();
            }
        }
        c_free((*this).a as *mut ::libc::c_void);
    }
}
impl Default for Vec_W_ {
    fn default() -> Self {
        unsafe {
            Vec_W_ {
                a: ((c_malloc((8_usize).wrapping_mul(::std::mem::size_of::<W>() as usize)))
                    as *mut W),
                n: 0,
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Vec_V_ {
    pub a: *mut V,
    pub n: i32,
}
impl Vec_V_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn add(this: LvalueRef<Self>) -> *mut V {
        let this = this.as_ptr() as *mut Vec_V_;
        return {
            let __p: *mut V = (((*this).a.offset(((*this).n.postfix_inc()) as isize))
                as *mut ::libc::c_void)
                .cast();
            (__p).write(<V>::default());
            __p
        };
    }
}
impl Destructible for Vec_V_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Vec_V_;
        let mut p: *mut V = (*this)
            .a
            .offset(((*this).n) as isize)
            .offset(-((1) as isize));
        {
            let mut i: i32 = (*this).n;
            'loop_: while i != 0 {
                'for_body: {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(p.postfix_dec()));
                }
                i.postfix_dec();
            }
        }
        c_free((*this).a as *mut ::libc::c_void);
    }
}
impl Default for Vec_V_ {
    fn default() -> Self {
        unsafe {
            Vec_V_ {
                a: ((c_malloc((8_usize).wrapping_mul(::std::mem::size_of::<V>() as usize)))
                    as *mut V),
                n: 0,
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Vec_int_ {
    pub a: *mut i32,
    pub n: i32,
}
impl Vec_int_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn add(this: LvalueRef<Self>) -> *mut i32 {
        let this = this.as_ptr() as *mut Vec_int_;
        return {
            let __p: *mut i32 = (((*this).a.offset(((*this).n.postfix_inc()) as isize))
                as *mut ::libc::c_void)
                .cast();
            (__p).write(0_i32);
            __p
        };
    }
    pub unsafe fn get(this: LvalueRef<Self>, mut out: *mut *const i32) {
        let this = this.as_ptr() as *mut Vec_int_;
        (*out) = ((*this).a.offset((((*this).n) - (1)) as isize)).cast_const();
    }
}
impl Destructible for Vec_int_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Vec_int_;
        let mut p: *mut i32 = (*this)
            .a
            .offset(((*this).n) as isize)
            .offset(-((1) as isize));
        {
            let mut i: i32 = (*this).n;
            'loop_: while i != 0 {
                'for_body: {
                    _ = p.postfix_dec();
                }
                i.postfix_dec();
            }
        }
        c_free((*this).a as *mut ::libc::c_void);
    }
}
impl Default for Vec_int_ {
    fn default() -> Self {
        unsafe {
            Vec_int_ {
                a: ((c_malloc((8_usize).wrapping_mul(::std::mem::size_of::<i32>() as usize)))
                    as *mut i32),
                n: 0,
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
    let mut c: i32 = 0;
    {
        let mut v: Vec_W_ = <Vec_W_>::default();
        let _dtor_v = DestroyGuard::new(&raw mut v);
        (*Vec_W_::add(LvalueRef::bind(&raw mut v))).a.p = &mut c as *mut i32;
        (*Vec_W_::add(LvalueRef::bind(&raw mut v))).b.p = &mut c as *mut i32;
        let mut w: *const W = std::ptr::null();
        Vec_W_::get(LvalueRef::bind(&raw mut v), &mut w as *mut *const W);
        libc::printf(
            c"%d %d\n".as_ptr() as *const libc::c_char,
            (*w).x,
            (*Vec_W_::last(LvalueRef::bind(&raw const v))).x,
        );
        Vec_W_::pop(LvalueRef::bind(&raw mut v));
        libc::printf(c"%d\n".as_ptr() as *const libc::c_char, c);
    }
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, c);
    {
        let mut v: Vec_V_ = <Vec_V_>::default();
        let _dtor_v = DestroyGuard::new(&raw mut v);
        let mut q: *mut V = Vec_V_::add(LvalueRef::bind(&raw mut v));
        (*q).__base.a.p = {
            (*q).__base.b.p = {
                (*q).c.p = &mut c as *mut i32;
                (*q).c.p
            };
            (*q).__base.b.p
        };
    }
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, c);
    let mut i: Vec_int_ = <Vec_int_>::default();
    let _dtor_i = DestroyGuard::new(&raw mut i);
    (*Vec_int_::add(LvalueRef::bind(&raw mut i))) = 4;
    let mut r: *const i32 = std::ptr::null();
    Vec_int_::get(LvalueRef::bind(&raw mut i), &mut r as *mut *const i32);
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, *r);
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
