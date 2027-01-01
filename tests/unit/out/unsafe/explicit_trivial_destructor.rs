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
pub struct T {
    pub a: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyDefaultConstructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct N {
    pub p: *mut i32,
}
impl Destructible for N {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut N;
        (*(*this).p).postfix_inc();
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Vec_T_ {
    pub a: *mut T,
    pub n: i32,
}
impl Vec_T_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn push(this: LvalueRef<Self>, x: LvalueRef<Const<T>>) -> *mut T {
        let this = this.as_ptr() as *mut Vec_T_;
        let x = x.as_ptr() as *const T;
        return {
            let __p: *mut T = ((&mut (*(*this).a.offset(((*this).n.postfix_inc()) as isize))
                as *mut T) as *mut ::libc::c_void)
                .cast();
            (__p).write(*x);
            __p
        };
    }
    pub unsafe fn fini(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Vec_T_;
        let mut p: *mut T = (*this)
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
        (*this).n = 0;
        c_free((*this).a as *mut ::libc::c_void);
    }
    pub unsafe fn pop(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Vec_T_;
        if (*this).n != 0 {
            (*this).n.postfix_dec();
        }
    }
    pub unsafe fn tail(this: LvalueRef<Self>) -> LvalueRef<T> {
        let this = this.as_ptr() as *mut Vec_T_;
        return LvalueRef::bind(&mut (*(*this).a.offset((((*this).n) - (1)) as isize)));
    }
}
impl Destructible for Vec_T_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Vec_T_;
        Vec_T_::fini(LvalueRef::bind(this));
    }
}
impl Default for Vec_T_ {
    fn default() -> Self {
        unsafe {
            Vec_T_ {
                a: ((c_malloc((8_usize).wrapping_mul(::std::mem::size_of::<T>() as usize)))
                    as *mut T),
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
pub struct Vec_N_ {
    pub a: *mut N,
    pub n: i32,
}
impl Vec_N_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn push(this: LvalueRef<Self>, x: LvalueRef<Const<N>>) -> *mut N {
        let this = this.as_ptr() as *mut Vec_N_;
        let x = x.as_ptr() as *const N;
        return {
            let __p: *mut N = ((&mut (*(*this).a.offset(((*this).n.postfix_inc()) as isize))
                as *mut N) as *mut ::libc::c_void)
                .cast();
            (__p).write((*x).clone());
            __p
        };
    }
    pub unsafe fn fini(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Vec_N_;
        let mut p: *mut N = (*this)
            .a
            .offset(((*this).n) as isize)
            .offset(-((1) as isize));
        {
            let mut i: i32 = (*this).n;
            'loop_: while i != 0 {
                'for_body: {
                    <N as Destructible>::destroy(LvalueRef::bind(&raw mut (*p.postfix_dec())));
                }
                i.postfix_dec();
            }
        }
        (*this).n = 0;
        c_free((*this).a as *mut ::libc::c_void);
    }
    pub unsafe fn pop(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Vec_N_;
        if (*this).n != 0 {
            (*this).n.postfix_dec();
            <N as Destructible>::destroy(LvalueRef::bind(
                &raw mut (*(*this).a.offset(((*this).n) as isize)),
            ));
        }
    }
}
impl Destructible for Vec_N_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Vec_N_;
        Vec_N_::fini(LvalueRef::bind(this));
    }
}
impl Default for Vec_N_ {
    fn default() -> Self {
        unsafe {
            Vec_N_ {
                a: ((c_malloc((8_usize).wrapping_mul(::std::mem::size_of::<N>() as usize)))
                    as *mut N),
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
    pub unsafe fn push(this: LvalueRef<Self>, x: LvalueRef<Const<i32>>) -> *mut i32 {
        let this = this.as_ptr() as *mut Vec_int_;
        let x = x.as_ptr() as *const i32;
        return {
            let __p: *mut i32 = ((&mut (*(*this).a.offset(((*this).n.postfix_inc()) as isize))
                as *mut i32) as *mut ::libc::c_void)
                .cast();
            (__p).write(*x);
            __p
        };
    }
    pub unsafe fn fini(this: LvalueRef<Self>) {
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
        (*this).n = 0;
        c_free((*this).a as *mut ::libc::c_void);
    }
    pub unsafe fn pop(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Vec_int_;
        if (*this).n != 0 {
            (*this).n.postfix_dec();
        }
    }
}
impl Destructible for Vec_int_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Vec_int_;
        Vec_int_::fini(LvalueRef::bind(this));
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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Vec_T_ptr_ {
    pub a: *mut *mut T,
    pub n: i32,
}
impl Vec_T_ptr_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn push(this: LvalueRef<Self>, x: LvalueRef<Const<*mut T>>) -> *mut *mut T {
        let this = this.as_ptr() as *mut Vec_T_ptr_;
        let x = x.as_ptr() as *const *mut T;
        return {
            let __p: *mut *mut T = ((&mut (*(*this).a.offset(((*this).n.postfix_inc()) as isize))
                as *mut *mut T) as *mut ::libc::c_void)
                .cast();
            (__p).write(*x);
            __p
        };
    }
    pub unsafe fn fini(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Vec_T_ptr_;
        let mut p: *mut *mut T = (*this)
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
        (*this).n = 0;
        c_free((*this).a as *mut ::libc::c_void);
    }
    pub unsafe fn tail(this: LvalueRef<Self>) -> LvalueRef<*mut T> {
        let this = this.as_ptr() as *mut Vec_T_ptr_;
        return LvalueRef::bind(&mut (*(*this).a.offset((((*this).n) - (1)) as isize)));
    }
}
impl Destructible for Vec_T_ptr_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Vec_T_ptr_;
        Vec_T_ptr_::fini(LvalueRef::bind(this));
    }
}
impl Default for Vec_T_ptr_ {
    fn default() -> Self {
        unsafe {
            Vec_T_ptr_ {
                a: ((c_malloc((8_usize).wrapping_mul(::std::mem::size_of::<*mut T>() as usize)))
                    as *mut *mut T),
                n: 0,
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct M_unsigned_int_ {
    pub v: u32,
}
impl M_unsigned_int_ {
    pub unsafe fn has_1(this: LvalueRef<Self>, mut k: i32, mut vp: *mut *mut u32) -> bool {
        let this = this.as_ptr() as *mut M_unsigned_int_;
        if k != 0 {
            if !(vp).is_null() {
                (*vp) = &mut (*this).v as *mut u32;
            }
            return true;
        }
        return false;
    }
    pub unsafe fn any(this: LvalueRef<Self>, mut vp: *mut *const u32) -> bool {
        let this = this.as_ptr() as *mut M_unsigned_int_;
        if !(vp).is_null() {
            (*vp) = (&raw mut (*this).v as *mut u32).cast_const();
        }
        return true;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for M_unsigned_int_ {
    fn default() -> Self {
        unsafe { M_unsigned_int_ { v: 0_u32 } }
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
        let mut v: Vec_T_ = <Vec_T_>::default();
        let _dtor_v = DestroyGuard::new(&raw mut v);
        {
            temporary!(__tmp_0: T = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_0 = T { a: 1 });
                Vec_T_::push(LvalueRef::bind(&raw mut v), LvalueRef::bind(&mut __tmp_0))
            }
        };
        {
            temporary!(__tmp_1: T = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_1 = T { a: 2 });
                Vec_T_::push(LvalueRef::bind(&raw mut v), LvalueRef::bind(&mut __tmp_1))
            }
        };
        Vec_T_::pop(LvalueRef::bind(&raw mut v));
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            (*((Vec_T_::tail(LvalueRef::bind(&raw mut v))).as_ptr() as *mut T)).a,
        );
        let mut w: Vec_N_ = <Vec_N_>::default();
        let _dtor_w = DestroyGuard::new(&raw mut w);
        {
            temporary!(__tmp_2: N = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_2 = N {
                        p: (&mut c as *mut i32),
                    }
                );
                Vec_N_::push(LvalueRef::bind(&raw mut w), LvalueRef::bind(&mut __tmp_2))
            }
        };
        {
            temporary!(__tmp_3: N = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_3 = N {
                        p: (&mut c as *mut i32),
                    }
                );
                Vec_N_::push(LvalueRef::bind(&raw mut w), LvalueRef::bind(&mut __tmp_3))
            }
        };
        libc::printf(c"%d\n".as_ptr() as *const libc::c_char, c);
        Vec_N_::pop(LvalueRef::bind(&raw mut w));
        libc::printf(c"%d\n".as_ptr() as *const libc::c_char, c);
        let mut i: Vec_int_ = <Vec_int_>::default();
        let _dtor_i = DestroyGuard::new(&raw mut i);
        {
            temporary!(__tmp_4: i32 = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_4 = 3);
                Vec_int_::push(LvalueRef::bind(&raw mut i), LvalueRef::bind(&mut __tmp_4))
            }
        };
        Vec_int_::pop(LvalueRef::bind(&raw mut i));
        let mut q: Vec_T_ptr_ = <Vec_T_ptr_>::default();
        let _dtor_q = DestroyGuard::new(&raw mut q);
        let mut t: T = T { a: 4 };
        {
            temporary!(__tmp_5: *mut T = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_5 = &mut t as *mut T);
                Vec_T_ptr_::push(LvalueRef::bind(&raw mut q), LvalueRef::bind(&mut __tmp_5))
            }
        };
        let key: *const *mut T =
            (Vec_T_ptr_::tail(LvalueRef::bind(&raw mut q))).as_ptr() as *mut *mut T;
        let mut k2: *const *const T = (key) as *const *const T;
        let mut k3: *const *const T = ((Vec_T_ptr_::tail(LvalueRef::bind(&raw mut q))).as_ptr()
            as *mut *mut T) as *const *const T;
        libc::printf(
            c"%d %d\n".as_ptr() as *const libc::c_char,
            (*(*k2)).a,
            (*(*k3)).a,
        );
    }
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, c);
    let mut m: M_unsigned_int_ = <M_unsigned_int_>::default();
    let mut u: *const u32 = std::ptr::null();
    let mut u2: *mut u32 = std::ptr::null_mut();
    M_unsigned_int_::any(LvalueRef::bind(&raw mut m), &mut u as *mut *const u32);
    libc::printf(c"%u\n".as_ptr() as *const libc::c_char, *u);
    M_unsigned_int_::has_1(LvalueRef::bind(&raw mut m), 1, &mut u2 as *mut *mut u32);
    (*u2) = 5_u32;
    libc::printf(c"%u\n".as_ptr() as *const libc::c_char, *u);
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
