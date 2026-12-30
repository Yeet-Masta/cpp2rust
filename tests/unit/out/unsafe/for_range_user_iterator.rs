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
pub struct I_int__true_ {
    pub p: *const i32,
}
impl I_int__true_ {
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = (this.as_ptr() as *const I_int__true_);
        return LvalueRef::bind(&(*(*this).p));
    }
    pub unsafe fn operator_inc(this: LvalueRef<Self>) -> LvalueRef<I_int__true_> {
        let this = (this.as_ptr() as *mut I_int__true_);
        (*this).p.prefix_inc();
        return LvalueRef::bind(&mut (*this));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct I_int__false_ {
    pub p: *const i32,
}
pub unsafe fn operator_eq_0(
    a: LvalueRef<Const<I_int__true_>>,
    b: LvalueRef<Const<I_int__true_>>,
) -> bool {
    let a = (a.as_ptr() as *const I_int__true_);
    let b = (b.as_ptr() as *const I_int__true_);
    return (((*a).p) == ((*b).p));
}
pub unsafe fn operator_eq_1(
    a: LvalueRef<Const<I_int__false_>>,
    b: LvalueRef<Const<I_int__true_>>,
) -> bool {
    let a = (a.as_ptr() as *const I_int__false_);
    let b = (b.as_ptr() as *const I_int__true_);
    return (((*a).p) == ((*b).p));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct R {
    pub a: [i32; 3],
}
impl R {
    pub unsafe fn begin(this: LvalueRef<Const<Self>>) -> I_int__true_ {
        let this = (this.as_ptr() as *const R);
        return I_int__true_ {
            p: (*this).a.as_ptr(),
        };
    }
    pub unsafe fn end(this: LvalueRef<Const<Self>>) -> I_int__true_ {
        let this = (this.as_ptr() as *const R);
        return I_int__true_ {
            p: (*this).a.as_ptr().offset((3) as isize),
        };
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut r: R = R { a: [1, 2, 3] };
    {
        let mut __begin1: I_int__true_ = R::begin(LvalueRef::bind(&raw const r));
        let mut __end1: I_int__true_ = R::end(LvalueRef::bind(&raw const r));
        'loop_: while !({
            let _a: *const I_int__true_ = &__begin1;
            operator_eq_0(LvalueRef::bind(_a), LvalueRef::bind(&__end1))
        }) {
            'for_body: {
                let mut x: i32 = (*((I_int__true_::operator_deref(LvalueRef::bind(
                    &raw const __begin1,
                )))
                .as_ptr() as *const i32));
                libc::printf(c"%d ".as_ptr() as *const libc::c_char, (x));
            }
            I_int__true_::operator_inc(LvalueRef::bind(&raw mut __begin1));
        }
    }
    let mut i: I_int__false_ = I_int__false_ {
        p: (r.a.as_mut_ptr()).cast_const(),
    };
    {
        temporary!(__tmp_0: I_int__true_ = ZeroInitialization::zero_init());
        temporary!(__tmp_1: I_int__true_ = ZeroInitialization::zero_init());
        temporary!(__tmp_2: I_int__true_ = ZeroInitialization::zero_init());
        temporary!(__tmp_3: I_int__true_ = ZeroInitialization::zero_init());
        libc::printf(
            c"%d %d %d\n".as_ptr() as *const libc::c_char,
            ((!({
                let _a: *const I_int__false_ = &i;
                temporary!(__tmp_0 = R::end(LvalueRef::bind(&raw const r),));
                operator_eq_1(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_0))
            })) as i32),
            (({
                let _a: *const I_int__false_ = &i;
                temporary!(__tmp_1 = R::begin(LvalueRef::bind(&raw const r),));
                operator_eq_1(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_1))
            }) as i32),
            ((!({
                temporary!(__tmp_2 = R::begin(LvalueRef::bind(&raw const r),));
                temporary!(__tmp_3 = R::begin(LvalueRef::bind(&raw const r),));
                operator_eq_0(LvalueRef::bind(&mut __tmp_2), LvalueRef::bind(&mut __tmp_3))
            })) as i32),
        )
    };
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
