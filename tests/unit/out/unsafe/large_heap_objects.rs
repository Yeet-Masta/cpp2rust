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
pub struct std_default_delete_Seg_ {
    __empty: EmptyObject,
}
impl std_default_delete_Seg_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut Seg) {
        let this = this.as_ptr() as *const std_default_delete_Seg_;
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((::std::mem::size_of::<Seg>()) > (0_usize), "sizeof(T) > 0");;
        {
            let __p = p;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_Seg_ptr__std_default_delete_Seg___true_ {
    pub pointer_: *mut Seg,
}
impl std___unique_ptr_data_Seg_ptr__std_default_delete_Seg___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut Seg) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut Seg) {
        let this =
            this.as_ptr() as *mut std___unique_ptr_data_Seg_ptr__std_default_delete_Seg___true_;
        let mut deleter: std_default_delete_Seg_ = <std_default_delete_Seg_>::default();
        std_default_delete_Seg_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
}
impl std_unique_ptr_Seg__std_default_delete_Seg__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut Seg) {
        std___unique_ptr_data_Seg_ptr__std_default_delete_Seg___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_Seg__std_default_delete_Seg__ {
    data_: std___unique_ptr_data_Seg_ptr__std_default_delete_Seg___true_,
}
impl std_unique_ptr_Seg__std_default_delete_Seg__ {
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut Seg {
        let this = this.as_ptr() as *const std_unique_ptr_Seg__std_default_delete_Seg__;
        return (*this).data_.pointer_;
    }
}
impl Destructible for std_unique_ptr_Seg__std_default_delete_Seg__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_unique_ptr_Seg__std_default_delete_Seg__;
        if !(((*this).data_.pointer_).is_null()) {
            {
                let _p: *mut Seg = (*this).data_.pointer_;
                std___unique_ptr_data_Seg_ptr__std_default_delete_Seg___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            };
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Seg {
    pub t: [i64; 262144],
    pub lazy: [i32; 262144],
    pub n: i32,
}
impl Seg {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).t).write([0_i64; 262144]);
        (&raw mut (*this).lazy).write([0_i32; 262144]);
        (&raw mut (*this).n).write(5);
        (*this).t[(7) as usize] = 3_i64;
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(
        u,
        std_unique_ptr_Seg__std_default_delete_Seg__::constructor_3_1({
            let __p: *mut Seg = Box::into_raw(Box::<Seg>::new_zeroed()).cast();
            Seg::constructor_1(__p);
            __p
        })
    );
    object!(
        w,
        std_unique_ptr_Seg__std_default_delete_Seg__::constructor_3_1({
            let __p: *mut Seg = Box::into_raw(Box::<Seg>::new_zeroed()).cast();
            Seg::constructor_1(__p);
            __p
        })
    );
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (*std_unique_ptr_Seg__std_default_delete_Seg__::operator_arrow(LvalueRef::bind(
            &raw const u,
        )))
        .n,
    );
    let mut p: *mut P_0 = Box::into_raw(Box::<P_0>::new_zeroed()) as *mut P_0;
    let mut q: *mut P_0 = Box::into_raw(Box::<P_0>::new_zeroed()) as *mut P_0;
    let mut r: *mut P_0 =
        Box::leak(Box::<[P_0]>::new_zeroed_slice((2_usize) as usize).assume_init()).as_mut_ptr();
    (*r.offset((1) as isize)).a[(3) as usize] = 2;
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        ((*q).a[(5) as usize]) + ((*r.offset((1) as isize)).a[(3) as usize]),
    );
    {
        let __p = p;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
    {
        let __p = q;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
    {
        let __p = r;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                __p,
                libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                    / ::std::mem::size_of::<P_0>(),
            )))
        }
    };
    let mut b: *mut i32 =
        Box::leak((0..5000000_usize).map(|_| 0_i32).collect::<Box<[i32]>>()).as_mut_ptr();
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        *b.offset((9) as isize),
    );
    {
        let __p = b;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                __p,
                libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                    / ::std::mem::size_of::<i32>(),
            )))
        }
    };
    0
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct P_0 {
    pub a: [i32; 2000000],
}
impl MoveAssignable for std_unique_ptr_Seg__std_default_delete_Seg__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_Seg__std_default_delete_Seg__::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
