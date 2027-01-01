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
pub struct P_int_ {
    pub v: *mut i32,
}
impl P_int_ {
    pub unsafe fn set(this: LvalueRef<Const<Self>>, mut o: *mut i32, mut n: *mut i32) -> bool {
        let this = this.as_ptr() as *const P_int_;
        let mut p: *mut *mut ::libc::c_void = (&mut (*(&raw const (*this).v).cast_mut())
            as *mut *mut i32)
            as *mut *mut ::libc::c_void;
        if (*p) != (o as *mut ::libc::c_void) {
            return false;
        }
        (*((&mut (*(&raw const (*this).v).cast_mut()) as *mut *mut i32)
            as *mut *mut ::libc::c_void)) = n as *mut ::libc::c_void;
        return true;
    }
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> *mut i32 {
        let this = this.as_ptr() as *const P_int_;
        return (*this).v;
    }
    pub unsafe fn clear(this: LvalueRef<Const<Self>>) {
        let this = this.as_ptr() as *const P_int_;
        (*((&mut (*(&raw const (*this).v).cast_mut()) as *mut *mut i32)
            as *mut *const ::libc::c_void)) = std::ptr::null();
        (*(&mut (*(&raw const (*this).v).cast_mut()) as *mut *mut i32)) = std::ptr::null_mut();
        (*(&mut (*(&raw const (*this).v).cast_mut()) as *mut *mut i32)) = std::ptr::null_mut();
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for P_int_ {
    fn default() -> Self {
        unsafe {
            P_int_ {
                v: std::ptr::null_mut(),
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
    pub n: i32,
    pub k: i32,
}
impl Q {
    pub unsafe fn inc(this: LvalueRef<Const<Self>>) {
        let this = this.as_ptr() as *const Q;
        (*((&mut (*(&raw const (*this).n).cast_mut()) as *mut i32) as *mut u32)) =
            (*((&mut (*(&raw const (*this).n).cast_mut()) as *mut i32) as *mut u32))
                .wrapping_add(2_u32);
        (*(&mut (*(&raw const (*this).n).cast_mut()) as *mut i32)) += 1;
        (*(&mut (*(&raw const (*this).n).cast_mut()) as *mut i32)).prefix_inc();
        (*(&raw const (*this).k as *mut i32)) = 9;
        (*((&mut (*(&raw const (*this).n).cast_mut()) as *mut i32) as *mut libc::c_char)) =
            7 as libc::c_char;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Q {
    fn default() -> Self {
        unsafe { Q { n: 1, k: 2 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct R_int_ {
    pub v: *mut i32,
    pub k: i32,
}
impl R_int_ {
    pub unsafe fn cas(this: LvalueRef<Const<Self>>, mut o: *const i32, mut n: *mut i32) -> bool {
        let this = this.as_ptr() as *const R_int_;
        return if (o) == (((*this).v).cast_const()) {
            {
                (*((&raw const (*this).v as *const *mut i32) as *mut *mut ::libc::c_void)) =
                    n as *mut ::libc::c_void;
                true
            }
        } else {
            false
        };
    }
    pub unsafe fn set(this: LvalueRef<Const<Self>>, mut n: *mut i32) {
        let this = this.as_ptr() as *const R_int_;
        (*((&raw const (*this).v as *const *mut i32) as *mut *mut i32)) = n;
        (*((&raw const (*this).k as *const i32) as *mut i32)) = 5;
        (*((&raw const (*this).k as *const i32) as *mut u32)) =
            (*((&raw const (*this).k as *const i32) as *mut u32)).wrapping_add(1_u32);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for R_int_ {
    fn default() -> Self {
        unsafe {
            R_int_ {
                v: std::ptr::null_mut(),
                k: 1,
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
    let mut rr: R_int_ = <R_int_>::default();
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        R_int_::cas(
            LvalueRef::bind(&raw const rr),
            std::ptr::null(),
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut z_0)) as *mut i32,
        ) as i32,
        *rr.v,
    );
    R_int_::set(LvalueRef::bind(&raw const rr), std::ptr::null_mut());
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        ((rr.v).is_null()) as i32,
        rr.k,
    );
    let mut a: i32 = 1;
    let mut b: i32 = 2;
    let p: P_int_ = <P_int_>::default();
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        P_int_::set(
            LvalueRef::bind(&raw const p),
            std::ptr::null_mut(),
            &mut a as *mut i32,
        ) as i32,
    );
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        *P_int_::get(LvalueRef::bind(&raw const p)),
        P_int_::set(
            LvalueRef::bind(&raw const p),
            &mut b as *mut i32,
            &mut a as *mut i32,
        ) as i32,
    );
    P_int_::clear(LvalueRef::bind(&raw const p));
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        ((P_int_::get(LvalueRef::bind(&raw const p))).is_null()) as i32,
    );
    let mut q: Q = <Q>::default();
    let r: *const Q = &q;
    Q::inc(LvalueRef::bind(&raw const (*r)));
    libc::printf(c"%d %d\n".as_ptr() as *const libc::c_char, q.n, q.k);
    0
}
static mut z_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 3 });
pub unsafe fn __cpp2rust_init_globals() {}
