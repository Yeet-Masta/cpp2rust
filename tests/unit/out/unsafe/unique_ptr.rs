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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_int_ {
    __empty: u8,
}
impl std_default_delete_int_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut i32) {
        let this = (this.as_ptr() as *const std_default_delete_int_);
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            ((::std::mem::size_of::<i32>()) > (0_usize)),
            "sizeof(T) > 0"
        );;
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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_SafePointer_ {
    __empty: u8,
}
impl std_default_delete_SafePointer_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut SafePointer) {
        let this = (this.as_ptr() as *const std_default_delete_SafePointer_);
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            ((::std::mem::size_of::<SafePointer>()) > (0_usize)),
            "sizeof(T) > 0"
        );;
        {
            let __p = p;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_Pair_ {
    __empty: u8,
}
impl std_default_delete_Pair_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut Pair) {
        let this = (this.as_ptr() as *const std_default_delete_Pair_);
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            ((::std::mem::size_of::<Pair>()) > (0_usize)),
            "sizeof(T) > 0"
        );;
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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_intarrarr_ {
    __empty: u8,
}
impl std_default_delete_intarrarr_ {
    pub unsafe fn operator_call_3_int(this: LvalueRef<Const<Self>>, mut p: *mut i32) {
        let this = (this.as_ptr() as *const std_default_delete_intarrarr_);
        const _: () = assert!(
            ((::std::mem::size_of::<i32>()) > (0_usize)),
            "sizeof(T) > 0"
        );;
        {
            let __p = p;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<i32>(),
                )))
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_Pairarrarr_ {
    __empty: u8,
}
impl std_default_delete_Pairarrarr_ {
    pub unsafe fn operator_call_3_struct_Pair(this: LvalueRef<Const<Self>>, mut p: *mut Pair) {
        let this = (this.as_ptr() as *const std_default_delete_Pairarrarr_);
        const _: () = assert!(
            ((::std::mem::size_of::<Pair>()) > (0_usize)),
            "sizeof(T) > 0"
        );;
        {
            let __p = p;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<Pair>(),
                )))
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_std_basic_string_char_arrarr_ {
    __empty: u8,
}
impl std_default_delete_std_basic_string_char_arrarr_ {
    pub unsafe fn operator_call_3_class_std_basic_string_char_(
        this: LvalueRef<Const<Self>>,
        mut p: *mut Vec<libc::c_char>,
    ) {
        let this = (this.as_ptr() as *const std_default_delete_std_basic_string_char_arrarr_);
        const _: () = assert!(
            ((::std::mem::size_of::<Vec<libc::c_char>>()) > (0_usize)),
            "sizeof(T) > 0"
        );;
        {
            let __p = p;
            if !__p.is_null() {
                let __n = libcc2rs::take_array_length(__p);
                for __i in (0..__n).rev() {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p.add(__i)));
                }
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(__p, __n)))
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_Point_ {
    __empty: u8,
}
impl std_default_delete_Point_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut Point) {
        let this = (this.as_ptr() as *const std_default_delete_Point_);
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            ((::std::mem::size_of::<Point>()) > (0_usize)),
            "sizeof(T) > 0"
        );;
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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_SelfPointer_ {
    __empty: u8,
}
impl std_default_delete_SelfPointer_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut SelfPointer) {
        let this = (this.as_ptr() as *const std_default_delete_SelfPointer_);
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            ((::std::mem::size_of::<SelfPointer>()) > (0_usize)),
            "sizeof(T) > 0"
        );;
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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_Incremented_ {
    __empty: u8,
}
impl std_default_delete_Incremented_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut Incremented) {
        let this = (this.as_ptr() as *const std_default_delete_Incremented_);
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            ((::std::mem::size_of::<Incremented>()) > (0_usize)),
            "sizeof(T) > 0"
        );;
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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_MoveCounter_ {
    __empty: u8,
}
impl std_default_delete_MoveCounter_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut MoveCounter) {
        let this = (this.as_ptr() as *const std_default_delete_MoveCounter_);
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            ((::std::mem::size_of::<MoveCounter>()) > (0_usize)),
            "sizeof(T) > 0"
        );;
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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_Text_ {
    __empty: u8,
}
impl std_default_delete_Text_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut Text) {
        let this = (this.as_ptr() as *const std_default_delete_Text_);
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            ((::std::mem::size_of::<Text>()) > (0_usize)),
            "sizeof(T) > 0"
        );;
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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_unsigned_long_ {
    __empty: u8,
}
impl std_default_delete_unsigned_long_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut u64) {
        let this = (this.as_ptr() as *const std_default_delete_unsigned_long_);
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            ((::std::mem::size_of::<u64>()) > (0_usize)),
            "sizeof(T) > 0"
        );;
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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_DestroyCounter_ {
    __empty: u8,
}
impl std_default_delete_DestroyCounter_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut DestroyCounter) {
        let this = (this.as_ptr() as *const std_default_delete_DestroyCounter_);
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            ((::std::mem::size_of::<DestroyCounter>()) > (0_usize)),
            "sizeof(T) > 0"
        );;
        {
            let __p = p;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
impl std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub unsafe fn constructor_4_1(
        this: *mut Self,
        mut p: *mut i32,
        _a1: LvalueRef<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>,
        mut _a2: TrueType,
    ) {
        let _a1 =
            (_a1.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_);
        (&raw mut (*this).pointer_).write(p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub pointer_: *mut i32,
}
impl std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut i32) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut i32) {
        let this =
            (this.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_);
        let mut deleter: std_default_delete_int_ = <std_default_delete_int_>::default();
        std_default_delete_int_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
    pub unsafe fn __reset(this: LvalueRef<Self>, mut p: *mut i32) {
        let this =
            (this.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_);
        let mut old: *mut i32 = (*this).pointer_;
        (*this).pointer_ = p;
        if !((old).is_null()) {
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__destroy(
                LvalueRef::bind(this),
                old,
            );
        }
    }
    pub unsafe fn __assign_8_int_ptr_struct_std_default_delete_int__1(
        this: LvalueRef<Self>,
        mut p: *mut i32,
        _a1: LvalueRef<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>,
    ) {
        let this =
            (this.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_);
        let _a1 =
            (_a1.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_);
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__reset(
            LvalueRef::bind(this),
            p,
        );
    }
}
impl Default for std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    fn default() -> Self {
        unsafe {
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
                pointer_: std::ptr::null_mut(),
            }
        }
    }
}
impl std___unique_ptr_data_SafePointer_ptr__std_default_delete_SafePointer___true_ {
    pub unsafe fn constructor_4_1(
        this: *mut Self,
        mut p: *mut SafePointer,
        _a1: LvalueRef<
            std___unique_ptr_data_SafePointer_ptr__std_default_delete_SafePointer___true_,
        >,
        mut _a2: TrueType,
    ) {
        let _a1 = (_a1.as_ptr()
            as *mut std___unique_ptr_data_SafePointer_ptr__std_default_delete_SafePointer___true_);
        (&raw mut (*this).pointer_).write(p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_SafePointer_ptr__std_default_delete_SafePointer___true_ {
    pub pointer_: *mut SafePointer,
}
impl std___unique_ptr_data_SafePointer_ptr__std_default_delete_SafePointer___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut SafePointer) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut SafePointer) {
        let this = (this.as_ptr()
            as *mut std___unique_ptr_data_SafePointer_ptr__std_default_delete_SafePointer___true_);
        let mut deleter: std_default_delete_SafePointer_ =
            <std_default_delete_SafePointer_>::default();
        std_default_delete_SafePointer_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_Pair_ptr__std_default_delete_Pair___true_ {
    pub pointer_: *mut Pair,
}
impl std___unique_ptr_data_Pair_ptr__std_default_delete_Pair___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut Pair) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut Pair) {
        let this =
            (this.as_ptr() as *mut std___unique_ptr_data_Pair_ptr__std_default_delete_Pair___true_);
        let mut deleter: std_default_delete_Pair_ = <std_default_delete_Pair_>::default();
        std_default_delete_Pair_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_ {
    pub pointer_: *mut i32,
}
impl std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut i32) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut i32) {
        let this = (this.as_ptr()
            as *mut std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_);
        let mut deleter: std_default_delete_intarrarr_ = <std_default_delete_intarrarr_>::default();
        std_default_delete_intarrarr_::operator_call_3_int(LvalueRef::bind(&raw const deleter), p);
    }
    pub unsafe fn __reset(this: LvalueRef<Self>, mut p: *mut i32) {
        let this = (this.as_ptr()
            as *mut std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_);
        let mut old: *mut i32 = (*this).pointer_;
        (*this).pointer_ = p;
        if !((old).is_null()) {
            std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_::__destroy(
                LvalueRef::bind(this),
                old,
            );
        }
    }
}
impl Default for std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_ {
    fn default() -> Self {
        unsafe {
            std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_ {
                pointer_: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_Pair_ptr__std_default_delete_Pairarrarr___true_ {
    pub pointer_: *mut Pair,
}
impl std___unique_ptr_data_Pair_ptr__std_default_delete_Pairarrarr___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut Pair) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut Pair) {
        let this = (this.as_ptr()
            as *mut std___unique_ptr_data_Pair_ptr__std_default_delete_Pairarrarr___true_);
        let mut deleter: std_default_delete_Pairarrarr_ =
            <std_default_delete_Pairarrarr_>::default();
        std_default_delete_Pairarrarr_::operator_call_3_struct_Pair(
            LvalueRef::bind(&raw const deleter),
            p,
        );
    }
    pub unsafe fn __reset(this: LvalueRef<Self>, mut p: *mut Pair) {
        let this = (this.as_ptr()
            as *mut std___unique_ptr_data_Pair_ptr__std_default_delete_Pairarrarr___true_);
        let mut old: *mut Pair = (*this).pointer_;
        (*this).pointer_ = p;
        if !((old).is_null()) {
            std___unique_ptr_data_Pair_ptr__std_default_delete_Pairarrarr___true_::__destroy(
                LvalueRef::bind(this),
                old,
            );
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_std_basic_string_char__ptr__std_default_delete_std_basic_string_char_arrarr___true_
{
    pub pointer_: *mut Vec<libc::c_char>,
}
impl std___unique_ptr_data_std_basic_string_char__ptr__std_default_delete_std_basic_string_char_arrarr___true_ { pub unsafe fn constructor_2(this: *mut Self, mut p: *mut Vec<libc::c_char> , ) { (&raw mut (*this).pointer_).write(p ); } pub unsafe fn __destroy ( this: LvalueRef<Self> , mut p : *mut Vec<libc::c_char> , ) { let this = (this.as_ptr() as *mut std___unique_ptr_data_std_basic_string_char__ptr__std_default_delete_std_basic_string_char_arrarr___true_ ); let mut deleter : std_default_delete_std_basic_string_char_arrarr_ = <std_default_delete_std_basic_string_char_arrarr_ >::default() ;
;
;
std_default_delete_std_basic_string_char_arrarr_ :: operator_call_3_class_std_basic_string_char_ ( LvalueRef::bind(&raw const deleter ) , p , ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_Point_ptr__std_default_delete_Point___true_ {
    pub pointer_: *mut Point,
}
impl std___unique_ptr_data_Point_ptr__std_default_delete_Point___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut Point) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut Point) {
        let this = (this.as_ptr()
            as *mut std___unique_ptr_data_Point_ptr__std_default_delete_Point___true_);
        let mut deleter: std_default_delete_Point_ = <std_default_delete_Point_>::default();
        std_default_delete_Point_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_SelfPointer_ptr__std_default_delete_SelfPointer___true_ {
    pub pointer_: *mut SelfPointer,
}
impl std___unique_ptr_data_SelfPointer_ptr__std_default_delete_SelfPointer___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut SelfPointer) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut SelfPointer) {
        let this = (this.as_ptr()
            as *mut std___unique_ptr_data_SelfPointer_ptr__std_default_delete_SelfPointer___true_);
        let mut deleter: std_default_delete_SelfPointer_ =
            <std_default_delete_SelfPointer_>::default();
        std_default_delete_SelfPointer_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_Incremented_ptr__std_default_delete_Incremented___true_ {
    pub pointer_: *mut Incremented,
}
impl std___unique_ptr_data_Incremented_ptr__std_default_delete_Incremented___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut Incremented) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut Incremented) {
        let this = (this.as_ptr()
            as *mut std___unique_ptr_data_Incremented_ptr__std_default_delete_Incremented___true_);
        let mut deleter: std_default_delete_Incremented_ =
            <std_default_delete_Incremented_>::default();
        std_default_delete_Incremented_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_MoveCounter_ptr__std_default_delete_MoveCounter___true_ {
    pub pointer_: *mut MoveCounter,
}
impl std___unique_ptr_data_MoveCounter_ptr__std_default_delete_MoveCounter___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut MoveCounter) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut MoveCounter) {
        let this = (this.as_ptr()
            as *mut std___unique_ptr_data_MoveCounter_ptr__std_default_delete_MoveCounter___true_);
        let mut deleter: std_default_delete_MoveCounter_ =
            <std_default_delete_MoveCounter_>::default();
        std_default_delete_MoveCounter_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_Text_ptr__std_default_delete_Text___true_ {
    pub pointer_: *mut Text,
}
impl std___unique_ptr_data_Text_ptr__std_default_delete_Text___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut Text) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut Text) {
        let this =
            (this.as_ptr() as *mut std___unique_ptr_data_Text_ptr__std_default_delete_Text___true_);
        let mut deleter: std_default_delete_Text_ = <std_default_delete_Text_>::default();
        std_default_delete_Text_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_ {
    pub pointer_: *mut u64,
}
impl std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut u64) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut u64) {
        let this = (this.as_ptr() as *mut std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_ );
        let mut deleter: std_default_delete_unsigned_long_ =
            <std_default_delete_unsigned_long_>::default();
        std_default_delete_unsigned_long_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_DestroyCounter_ptr__std_default_delete_DestroyCounter___true_ {
    pub pointer_: *mut DestroyCounter,
}
impl std___unique_ptr_data_DestroyCounter_ptr__std_default_delete_DestroyCounter___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut DestroyCounter) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut DestroyCounter) {
        let this = (this.as_ptr() as *mut std___unique_ptr_data_DestroyCounter_ptr__std_default_delete_DestroyCounter___true_ );
        let mut deleter: std_default_delete_DestroyCounter_ =
            <std_default_delete_DestroyCounter_>::default();
        std_default_delete_DestroyCounter_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub unsafe fn constructor_1_1(this: *mut Self) {
        (&raw mut (*this).data_)
            .write(<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>::default());
    }
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub unsafe fn constructor_3_2(this: *mut Self, mut p: *mut i32) {
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_int__std_default_delete_int__ {
    data_: std___unique_ptr_data_int_ptr__std_default_delete_int___true_,
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        other: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let other = (other.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__);
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::constructor_4_1(
            &raw mut (*this).data_,
            std_unique_ptr_int__std_default_delete_int__::release(LvalueRef::bind(
                &raw mut (*other),
            )),
            LvalueRef::bind(&mut (*other).data_),
            TrueType,
        );
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = (this.as_ptr() as *const std_unique_ptr_int__std_default_delete_int__);
        return LvalueRef::bind(&mut (*(*this).data_.pointer_));
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_unique_ptr_int__std_default_delete_int__);
        return !(((*this).data_.pointer_).is_null());
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut i32 {
        let this = (this.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__);
        let mut p: *mut i32 = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
    pub unsafe fn reset(this: LvalueRef<Self>, mut p: *mut i32) {
        let this = (this.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__);
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__reset(
            LvalueRef::bind(&raw mut (*this).data_),
            p,
        );
    }
}
impl Destructible for std_unique_ptr_int__std_default_delete_int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut i32 = (*this).data_.pointer_;
                std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl MoveAssignable for std_unique_ptr_int__std_default_delete_int__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__> {
        let this = (this.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__);
        let other = (other.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__);
        ({
            let _p: *mut i32 = std_unique_ptr_int__std_default_delete_int__::release(
                LvalueRef::bind(&raw mut (*other)),
            );
            let _arg1: *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_ =
                &mut (*other).data_;
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__assign_8_int_ptr_struct_std_default_delete_int__1 ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , _p , LvalueRef ::bind ( _arg1 ) , )
        });
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_unique_ptr_SafePointer__std_default_delete_SafePointer__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut SafePointer) {
        std___unique_ptr_data_SafePointer_ptr__std_default_delete_SafePointer___true_::constructor_2(&raw mut (*this).data_, p ) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_SafePointer__std_default_delete_SafePointer__ {
    data_: std___unique_ptr_data_SafePointer_ptr__std_default_delete_SafePointer___true_,
}
impl std_unique_ptr_SafePointer__std_default_delete_SafePointer__ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        other: RvalueRef<std_unique_ptr_SafePointer__std_default_delete_SafePointer__>,
    ) {
        let other =
            (other.as_ptr() as *mut std_unique_ptr_SafePointer__std_default_delete_SafePointer__);
        std___unique_ptr_data_SafePointer_ptr__std_default_delete_SafePointer___true_::constructor_4_1(&raw mut (*this).data_, std_unique_ptr_SafePointer__std_default_delete_SafePointer__::release ( LvalueRef::bind(&raw mut ( * other ) ) , ) , LvalueRef::bind(& mut ( * other ) . data_ ), TrueType ) ;
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<SafePointer> {
        let this =
            (this.as_ptr() as *const std_unique_ptr_SafePointer__std_default_delete_SafePointer__);
        return LvalueRef::bind(&mut (*(*this).data_.pointer_));
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut SafePointer {
        let this =
            (this.as_ptr() as *mut std_unique_ptr_SafePointer__std_default_delete_SafePointer__);
        let mut p: *mut SafePointer = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible for std_unique_ptr_SafePointer__std_default_delete_SafePointer__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this =
            (this.as_ptr() as *mut std_unique_ptr_SafePointer__std_default_delete_SafePointer__);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut SafePointer = (*this).data_.pointer_;
                std___unique_ptr_data_SafePointer_ptr__std_default_delete_SafePointer___true_::__destroy ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , _p , )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl std_unique_ptr_Pair__std_default_delete_Pair__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut Pair) {
        std___unique_ptr_data_Pair_ptr__std_default_delete_Pair___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_Pair__std_default_delete_Pair__ {
    data_: std___unique_ptr_data_Pair_ptr__std_default_delete_Pair___true_,
}
impl std_unique_ptr_Pair__std_default_delete_Pair__ {
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Pair> {
        let this = (this.as_ptr() as *const std_unique_ptr_Pair__std_default_delete_Pair__);
        return LvalueRef::bind(&mut (*(*this).data_.pointer_));
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut Pair {
        let this = (this.as_ptr() as *const std_unique_ptr_Pair__std_default_delete_Pair__);
        return (*this).data_.pointer_;
    }
}
impl Destructible for std_unique_ptr_Pair__std_default_delete_Pair__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_unique_ptr_Pair__std_default_delete_Pair__);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut Pair = (*this).data_.pointer_;
                std___unique_ptr_data_Pair_ptr__std_default_delete_Pair___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl std_unique_ptr_intarrarr__std_default_delete_intarrarr__ {
    pub unsafe fn constructor_1_1(this: *mut Self) {
        (&raw mut (*this).data_).write(
            <std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_>::default(),
        );
    }
}
impl std_unique_ptr_intarrarr__std_default_delete_intarrarr__ {
    pub unsafe fn constructor_3_2(this: *mut Self, mut p: *mut i32) {
        std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_intarrarr__std_default_delete_intarrarr__ {
    data_: std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_,
}
impl std_unique_ptr_intarrarr__std_default_delete_intarrarr__ {
    pub unsafe fn operator_index(this: LvalueRef<Const<Self>>, mut i: usize) -> LvalueRef<i32> {
        let this =
            (this.as_ptr() as *const std_unique_ptr_intarrarr__std_default_delete_intarrarr__);
        return LvalueRef::bind(&mut (*(*this).data_.pointer_.offset((i) as isize)));
    }
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> *mut i32 {
        let this =
            (this.as_ptr() as *const std_unique_ptr_intarrarr__std_default_delete_intarrarr__);
        return (*this).data_.pointer_;
    }
    pub unsafe fn reset_20_int_ptr_void(this: LvalueRef<Self>, mut p: *mut i32) {
        let this = (this.as_ptr() as *mut std_unique_ptr_intarrarr__std_default_delete_intarrarr__);
        std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_::__reset(
            LvalueRef::bind(&raw mut (*this).data_),
            p,
        );
    }
}
impl Destructible for std_unique_ptr_intarrarr__std_default_delete_intarrarr__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_unique_ptr_intarrarr__std_default_delete_intarrarr__);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut i32 = (*this).data_.pointer_;
                std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl std_unique_ptr_Pairarrarr__std_default_delete_Pairarrarr__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut Pair) {
        std___unique_ptr_data_Pair_ptr__std_default_delete_Pairarrarr___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_Pairarrarr__std_default_delete_Pairarrarr__ {
    data_: std___unique_ptr_data_Pair_ptr__std_default_delete_Pairarrarr___true_,
}
impl std_unique_ptr_Pairarrarr__std_default_delete_Pairarrarr__ {
    pub unsafe fn operator_index(this: LvalueRef<Const<Self>>, mut i: usize) -> LvalueRef<Pair> {
        let this =
            (this.as_ptr() as *const std_unique_ptr_Pairarrarr__std_default_delete_Pairarrarr__);
        return LvalueRef::bind(&mut (*(*this).data_.pointer_.offset((i) as isize)));
    }
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> *mut Pair {
        let this =
            (this.as_ptr() as *const std_unique_ptr_Pairarrarr__std_default_delete_Pairarrarr__);
        return (*this).data_.pointer_;
    }
    pub unsafe fn reset_20_struct_Pair_ptr_void(this: LvalueRef<Self>, mut p: *mut Pair) {
        let this =
            (this.as_ptr() as *mut std_unique_ptr_Pairarrarr__std_default_delete_Pairarrarr__);
        std___unique_ptr_data_Pair_ptr__std_default_delete_Pairarrarr___true_::__reset(
            LvalueRef::bind(&raw mut (*this).data_),
            p,
        );
    }
}
impl Destructible for std_unique_ptr_Pairarrarr__std_default_delete_Pairarrarr__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this =
            (this.as_ptr() as *mut std_unique_ptr_Pairarrarr__std_default_delete_Pairarrarr__);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut Pair = (*this).data_.pointer_;
                std___unique_ptr_data_Pair_ptr__std_default_delete_Pairarrarr___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl
    std_unique_ptr_std_basic_string_char_arrarr__std_default_delete_std_basic_string_char_arrarr__
{
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut Vec<libc::c_char>) {
        std___unique_ptr_data_std_basic_string_char__ptr__std_default_delete_std_basic_string_char_arrarr___true_::constructor_2(&raw mut (*this).data_, p ) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_std_basic_string_char_arrarr__std_default_delete_std_basic_string_char_arrarr__ { data_ : std___unique_ptr_data_std_basic_string_char__ptr__std_default_delete_std_basic_string_char_arrarr___true_ , }
impl
    std_unique_ptr_std_basic_string_char_arrarr__std_default_delete_std_basic_string_char_arrarr__
{
    pub unsafe fn operator_index(
        this: LvalueRef<Const<Self>>,
        mut i: usize,
    ) -> LvalueRef<Vec<libc::c_char>> {
        let this = (this.as_ptr() as *const std_unique_ptr_std_basic_string_char_arrarr__std_default_delete_std_basic_string_char_arrarr__ );
        return LvalueRef::bind(&mut (*(*this).data_.pointer_.offset((i) as isize)));
    }
}
impl Destructible for std_unique_ptr_std_basic_string_char_arrarr__std_default_delete_std_basic_string_char_arrarr__ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std_unique_ptr_std_basic_string_char_arrarr__std_default_delete_std_basic_string_char_arrarr__ ); if ! ( ( ( * this ) . data_ . pointer_ ).is_null() ) { ( { let _p: *mut Vec<libc::c_char>  = ( * this ) . data_ . pointer_ ; std___unique_ptr_data_std_basic_string_char__ptr__std_default_delete_std_basic_string_char_arrarr___true_::__destroy ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , _p , ) } ) ;
} ( * this ) . data_ . pointer_ = std::ptr::null_mut() ;
} }
impl std_unique_ptr_Point__std_default_delete_Point__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut Point) {
        std___unique_ptr_data_Point_ptr__std_default_delete_Point___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_Point__std_default_delete_Point__ {
    data_: std___unique_ptr_data_Point_ptr__std_default_delete_Point___true_,
}
impl std_unique_ptr_Point__std_default_delete_Point__ {
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Point> {
        let this = (this.as_ptr() as *const std_unique_ptr_Point__std_default_delete_Point__);
        return LvalueRef::bind(&mut (*(*this).data_.pointer_));
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut Point {
        let this = (this.as_ptr() as *const std_unique_ptr_Point__std_default_delete_Point__);
        return (*this).data_.pointer_;
    }
}
impl Destructible for std_unique_ptr_Point__std_default_delete_Point__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_unique_ptr_Point__std_default_delete_Point__);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut Point = (*this).data_.pointer_;
                std___unique_ptr_data_Point_ptr__std_default_delete_Point___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl std_unique_ptr_SelfPointer__std_default_delete_SelfPointer__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut SelfPointer) {
        std___unique_ptr_data_SelfPointer_ptr__std_default_delete_SelfPointer___true_::constructor_2(&raw mut (*this).data_, p ) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_SelfPointer__std_default_delete_SelfPointer__ {
    data_: std___unique_ptr_data_SelfPointer_ptr__std_default_delete_SelfPointer___true_,
}
impl std_unique_ptr_SelfPointer__std_default_delete_SelfPointer__ {
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut SelfPointer {
        let this =
            (this.as_ptr() as *const std_unique_ptr_SelfPointer__std_default_delete_SelfPointer__);
        return (*this).data_.pointer_;
    }
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> *mut SelfPointer {
        let this =
            (this.as_ptr() as *const std_unique_ptr_SelfPointer__std_default_delete_SelfPointer__);
        return (*this).data_.pointer_;
    }
}
impl Destructible for std_unique_ptr_SelfPointer__std_default_delete_SelfPointer__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this =
            (this.as_ptr() as *mut std_unique_ptr_SelfPointer__std_default_delete_SelfPointer__);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut SelfPointer = (*this).data_.pointer_;
                std___unique_ptr_data_SelfPointer_ptr__std_default_delete_SelfPointer___true_::__destroy ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , _p , )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl std_unique_ptr_Incremented__std_default_delete_Incremented__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut Incremented) {
        std___unique_ptr_data_Incremented_ptr__std_default_delete_Incremented___true_::constructor_2(&raw mut (*this).data_, p ) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_Incremented__std_default_delete_Incremented__ {
    data_: std___unique_ptr_data_Incremented_ptr__std_default_delete_Incremented___true_,
}
impl std_unique_ptr_Incremented__std_default_delete_Incremented__ {
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut Incremented {
        let this =
            (this.as_ptr() as *const std_unique_ptr_Incremented__std_default_delete_Incremented__);
        return (*this).data_.pointer_;
    }
}
impl Destructible for std_unique_ptr_Incremented__std_default_delete_Incremented__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this =
            (this.as_ptr() as *mut std_unique_ptr_Incremented__std_default_delete_Incremented__);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut Incremented = (*this).data_.pointer_;
                std___unique_ptr_data_Incremented_ptr__std_default_delete_Incremented___true_::__destroy ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , _p , )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl std_unique_ptr_MoveCounter__std_default_delete_MoveCounter__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut MoveCounter) {
        std___unique_ptr_data_MoveCounter_ptr__std_default_delete_MoveCounter___true_::constructor_2(&raw mut (*this).data_, p ) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_MoveCounter__std_default_delete_MoveCounter__ {
    data_: std___unique_ptr_data_MoveCounter_ptr__std_default_delete_MoveCounter___true_,
}
impl std_unique_ptr_MoveCounter__std_default_delete_MoveCounter__ {
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut MoveCounter {
        let this =
            (this.as_ptr() as *const std_unique_ptr_MoveCounter__std_default_delete_MoveCounter__);
        return (*this).data_.pointer_;
    }
}
impl Destructible for std_unique_ptr_MoveCounter__std_default_delete_MoveCounter__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this =
            (this.as_ptr() as *mut std_unique_ptr_MoveCounter__std_default_delete_MoveCounter__);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut MoveCounter = (*this).data_.pointer_;
                std___unique_ptr_data_MoveCounter_ptr__std_default_delete_MoveCounter___true_::__destroy ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , _p , )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl std_unique_ptr_Text__std_default_delete_Text__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut Text) {
        std___unique_ptr_data_Text_ptr__std_default_delete_Text___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_Text__std_default_delete_Text__ {
    data_: std___unique_ptr_data_Text_ptr__std_default_delete_Text___true_,
}
impl std_unique_ptr_Text__std_default_delete_Text__ {
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut Text {
        let this = (this.as_ptr() as *const std_unique_ptr_Text__std_default_delete_Text__);
        return (*this).data_.pointer_;
    }
}
impl Destructible for std_unique_ptr_Text__std_default_delete_Text__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_unique_ptr_Text__std_default_delete_Text__);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut Text = (*this).data_.pointer_;
                std___unique_ptr_data_Text_ptr__std_default_delete_Text___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut u64) {
        std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_::constructor_2(&raw mut (*this).data_, p ) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__ {
    data_: std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_,
}
impl std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__ {
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<u64> {
        let this = (this.as_ptr()
            as *const std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__);
        return LvalueRef::bind(&mut (*(*this).data_.pointer_));
    }
}
impl Destructible for std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr()
            as *mut std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut u64 = (*this).data_.pointer_;
                std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_::__destroy ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , _p , )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl std_unique_ptr_DestroyCounter__std_default_delete_DestroyCounter__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut DestroyCounter) {
        std___unique_ptr_data_DestroyCounter_ptr__std_default_delete_DestroyCounter___true_::constructor_2(&raw mut (*this).data_, p ) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_DestroyCounter__std_default_delete_DestroyCounter__ {
    data_: std___unique_ptr_data_DestroyCounter_ptr__std_default_delete_DestroyCounter___true_,
}
impl std_unique_ptr_DestroyCounter__std_default_delete_DestroyCounter__ {
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut DestroyCounter {
        let this = (this.as_ptr()
            as *const std_unique_ptr_DestroyCounter__std_default_delete_DestroyCounter__);
        return (*this).data_.pointer_;
    }
}
impl Destructible for std_unique_ptr_DestroyCounter__std_default_delete_DestroyCounter__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr()
            as *mut std_unique_ptr_DestroyCounter__std_default_delete_DestroyCounter__);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut DestroyCounter = (*this).data_.pointer_;
                std___unique_ptr_data_DestroyCounter_ptr__std_default_delete_DestroyCounter___true_::__destroy ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , _p , )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
pub unsafe fn operator_eq_0(
    p: LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
    mut _a1: *mut ::libc::c_void,
) -> bool {
    let p = (p.as_ptr() as *const std_unique_ptr_int__std_default_delete_int__);
    return !(std_unique_ptr_int__std_default_delete_int__::to_bool(LvalueRef::bind(
        &raw const (*p),
    )));
}
pub unsafe fn make_unique_1(
    __return: *mut std_unique_ptr_int__std_default_delete_int__,
    args: RvalueRef<i32>,
) {
    let args = (args.as_ptr() as *mut i32);
    std_unique_ptr_int__std_default_delete_int__::constructor_3_2(
        __return,
        (Box::leak(Box::new((*args))) as *mut i32),
    );
    return;
}
pub unsafe fn make_unique_2(
    __return: *mut std_unique_ptr_Pair__std_default_delete_Pair__,
    args: RvalueRef<Pair>,
) {
    let args = (args.as_ptr() as *mut Pair);
    std_unique_ptr_Pair__std_default_delete_Pair__::constructor_3_1(
        __return,
        (Box::leak(Box::new((*args))) as *mut Pair),
    );
    return;
}
pub unsafe fn make_unique_3(
    __return: *mut std_unique_ptr_Point__std_default_delete_Point__,
    args_0: RvalueRef<i32>,
    args_1: RvalueRef<i32>,
) {
    let args_0 = (args_0.as_ptr() as *mut i32);
    let args_1 = (args_1.as_ptr() as *mut i32);
    std_unique_ptr_Point__std_default_delete_Point__::constructor_3_1(__return, {
        let __p: *mut Point = Box::leak(Box::new(<Point>::zero_init()));
        Point::constructor_1(__p, (*args_0), (*args_1));
        __p
    });
    return;
}
pub unsafe fn make_unique_4(
    __return: *mut std_unique_ptr_Point__std_default_delete_Point__,
    args_0: LvalueRef<i32>,
    args_1: LvalueRef<i32>,
) {
    let args_0 = (args_0.as_ptr() as *mut i32);
    let args_1 = (args_1.as_ptr() as *mut i32);
    std_unique_ptr_Point__std_default_delete_Point__::constructor_3_1(__return, {
        let __p: *mut Point = Box::leak(Box::new(<Point>::zero_init()));
        Point::constructor_1(__p, (*args_0), (*args_1));
        __p
    });
    return;
}
pub unsafe fn make_unique_5(
    __return: *mut std_unique_ptr_Point__std_default_delete_Point__,
    args: LvalueRef<Point>,
) {
    let args = (args.as_ptr() as *mut Point);
    std_unique_ptr_Point__std_default_delete_Point__::constructor_3_1(
        __return,
        (Box::leak(Box::new((*args))) as *mut Point),
    );
    return;
}
pub unsafe fn make_unique_6(
    __return: *mut std_unique_ptr_Point__std_default_delete_Point__,
    args_0: LvalueRef<i32>,
    args_1: RvalueRef<i32>,
) {
    let args_0 = (args_0.as_ptr() as *mut i32);
    let args_1 = (args_1.as_ptr() as *mut i32);
    std_unique_ptr_Point__std_default_delete_Point__::constructor_3_1(__return, {
        let __p: *mut Point = Box::leak(Box::new(<Point>::zero_init()));
        Point::constructor_1(__p, (*args_0), (*args_1));
        __p
    });
    return;
}
pub unsafe fn make_unique_7(
    __return: *mut std_unique_ptr_SelfPointer__std_default_delete_SelfPointer__,
    args: RvalueRef<i32>,
) {
    let args = (args.as_ptr() as *mut i32);
    std_unique_ptr_SelfPointer__std_default_delete_SelfPointer__::constructor_3_1(__return, {
        let __p: *mut SelfPointer = Box::leak(Box::new(<SelfPointer>::zero_init()));
        SelfPointer::constructor_1(__p, (*args));
        __p
    });
    return;
}
pub unsafe fn make_unique_8(
    __return: *mut std_unique_ptr_Incremented__std_default_delete_Incremented__,
    args: RvalueRef<i32>,
) {
    let args = (args.as_ptr() as *mut i32);
    std_unique_ptr_Incremented__std_default_delete_Incremented__::constructor_3_1(__return, {
        let __p: *mut Incremented = Box::leak(Box::new(<Incremented>::zero_init()));
        Incremented::constructor_1(__p, (*args));
        __p
    });
    return;
}
pub unsafe fn make_unique_9(
    __return: *mut std_unique_ptr_MoveCounter__std_default_delete_MoveCounter__,
    args: RvalueRef<i32>,
) {
    let args = (args.as_ptr() as *mut i32);
    std_unique_ptr_MoveCounter__std_default_delete_MoveCounter__::constructor_3_1(__return, {
        let __p: *mut MoveCounter = Box::leak(Box::new(<MoveCounter>::zero_init()));
        MoveCounter::constructor_1(__p, (*args));
        __p
    });
    return;
}
pub unsafe fn make_unique_10(
    __return: *mut std_unique_ptr_MoveCounter__std_default_delete_MoveCounter__,
    args: RvalueRef<MoveCounter>,
) {
    let args = (args.as_ptr() as *mut MoveCounter);
    std_unique_ptr_MoveCounter__std_default_delete_MoveCounter__::constructor_3_1(__return, {
        let __p: *mut MoveCounter = Box::leak(Box::new(<MoveCounter>::zero_init()));
        MoveCounter::constructor_2(__p, RvalueRef::bind(args));
        __p
    });
    return;
}
pub unsafe fn make_unique_11(
    __return: *mut std_unique_ptr_Text__std_default_delete_Text__,
    args: LvalueRef<*mut libc::c_char>,
) {
    let args = (args.as_ptr() as *mut *mut libc::c_char);
    std_unique_ptr_Text__std_default_delete_Text__::constructor_3_1(__return, {
        let __p: *mut Text = Box::leak(Box::new(<Text>::zero_init()));
        Text::constructor_1(__p, (*args));
        __p
    });
    return;
}
pub unsafe fn make_unique_12(
    __return: *mut std_unique_ptr_Text__std_default_delete_Text__,
    args: LvalueRef<*const libc::c_char>,
) {
    let args = (args.as_ptr() as *mut *const libc::c_char);
    std_unique_ptr_Text__std_default_delete_Text__::constructor_3_1(__return, {
        let __p: *mut Text = Box::leak(Box::new(<Text>::zero_init()));
        Text::constructor_2(__p, (*args));
        __p
    });
    return;
}
pub unsafe fn make_unique_13(
    __return: *mut std_unique_ptr_Point__std_default_delete_Point__,
    args_0: LvalueRef<u64>,
    args_1: LvalueRef<u64>,
) {
    let args_0 = (args_0.as_ptr() as *mut u64);
    let args_1 = (args_1.as_ptr() as *mut u64);
    std_unique_ptr_Point__std_default_delete_Point__::constructor_3_1(__return, {
        let __p: *mut Point = Box::leak(Box::new(<Point>::zero_init()));
        Point::constructor_1(__p, ((*args_0) as i32), ((*args_1) as i32));
        __p
    });
    return;
}
pub unsafe fn make_unique_14(
    __return: *mut std_unique_ptr_MoveCounter__std_default_delete_MoveCounter__,
    args: LvalueRef<u64>,
) {
    let args = (args.as_ptr() as *mut u64);
    std_unique_ptr_MoveCounter__std_default_delete_MoveCounter__::constructor_3_1(__return, {
        let __p: *mut MoveCounter = Box::leak(Box::new(<MoveCounter>::zero_init()));
        MoveCounter::constructor_1(__p, ((*args) as i32));
        __p
    });
    return;
}
pub unsafe fn make_unique_15(
    __return: *mut std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__,
    args: LvalueRef<u64>,
) {
    let args = (args.as_ptr() as *mut u64);
    std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__::constructor_3_1(
        __return,
        (Box::leak(Box::new((*args))) as *mut u64),
    );
    return;
}
pub unsafe fn make_unique_16(
    __return: *mut std_unique_ptr_DestroyCounter__std_default_delete_DestroyCounter__,
    args: RvalueRef<*mut i32>,
) {
    let args = (args.as_ptr() as *mut *mut i32);
    std_unique_ptr_DestroyCounter__std_default_delete_DestroyCounter__::constructor_3_1(
        __return,
        {
            let __p: *mut DestroyCounter = Box::leak(Box::new(<DestroyCounter>::zero_init()));
            DestroyCounter::constructor_1(__p, (*args));
            __p
        },
    );
    return;
}
pub unsafe fn make_unique_17(
    __return: *mut std_unique_ptr_SafePointer__std_default_delete_SafePointer__,
    args: RvalueRef<SafePointer>,
) {
    let args = (args.as_ptr() as *mut SafePointer);
    std_unique_ptr_SafePointer__std_default_delete_SafePointer__::constructor_3_1(__return, {
        let __p: *mut SafePointer = Box::leak(Box::new(<SafePointer>::zero_init()));
        SafePointer::constructor_3(__p, RvalueRef::bind(args));
        __p
    });
    return;
}
pub unsafe fn make_unique_18(
    __return: *mut std_unique_ptr_Pairarrarr__std_default_delete_Pairarrarr__,
    mut size: usize,
) {
    std_unique_ptr_Pairarrarr__std_default_delete_Pairarrarr__::constructor_3_1(
        __return,
        Box::leak(
            (0..size)
                .map(|_| <Pair>::default())
                .collect::<Box<[Pair]>>(),
        )
        .as_mut_ptr(),
    );
    return;
}
pub unsafe fn make_unique_19(
    __return: *mut std_unique_ptr_std_basic_string_char_arrarr__std_default_delete_std_basic_string_char_arrarr__,
    mut size: usize,
) {
    std_unique_ptr_std_basic_string_char_arrarr__std_default_delete_std_basic_string_char_arrarr__::constructor_3_1(__return, libcc2rs::leak_array( Box::leak((0..size ).map(|_| vec![0]).collect::<Box<[Vec<libc::c_char> ]>>()) ) ) ;
    return;
}
pub unsafe fn make_unique_20(
    __return: *mut std_unique_ptr_intarrarr__std_default_delete_intarrarr__,
    mut size: usize,
) {
    std_unique_ptr_intarrarr__std_default_delete_intarrarr__::constructor_3_2(
        __return,
        Box::leak((0..size).map(|_| 0_i32).collect::<Box<[i32]>>()).as_mut_ptr(),
    );
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct SafePointer {
    pub ptr: std_unique_ptr_int__std_default_delete_int__,
}
impl SafePointer {
    pub unsafe fn inc(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut SafePointer);
        (*((std_unique_ptr_int__std_default_delete_int__::operator_deref(LvalueRef::bind(
            &raw const (*this).ptr,
        )))
        .as_ptr() as *mut i32))
            .prefix_inc();
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<SafePointer>) {
        let _a0 = (_a0.as_ptr() as *mut SafePointer);
        std_unique_ptr_int__std_default_delete_int__::constructor_6(
            &raw mut (*this).ptr,
            RvalueRef::bind(&mut (*_a0).ptr),
        );
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_unique_ptr_int__std_default_delete_int__::constructor_1_1(&raw mut (*this).ptr);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Pair {
    pub x: i32,
    pub y: i32,
}
impl Pair {
    pub unsafe fn inc(this: LvalueRef<Self>, mut k: i32) {
        let this = (this.as_ptr() as *mut Pair);
        (*this).x += k;
        (*this).y += k;
    }
}
pub unsafe fn DoStuffWithSafePointer_21(
    safe_ptr: LvalueRef<std_unique_ptr_SafePointer__std_default_delete_SafePointer__>,
) {
    let safe_ptr =
        (safe_ptr.as_ptr() as *mut std_unique_ptr_SafePointer__std_default_delete_SafePointer__);
    object!(x1, (std_unique_ptr_int__std_default_delete_int__), |x1| {
        temporary!(__tmp_0: i32 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_0 = 0);
            make_unique_1(x1, RvalueRef::bind(&mut __tmp_0))
        })
    });
    object!(x2, (std_unique_ptr_int__std_default_delete_int__), |x2| {
        temporary!(__tmp_1: i32 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_1 = 0);
            make_unique_1(x2, RvalueRef::bind(&mut __tmp_1))
        })
    });
    (*((std_unique_ptr_int__std_default_delete_int__::operator_deref(LvalueRef::bind(
        &raw const x2,
    )))
    .as_ptr() as *mut i32)) = 1;
    assign!(x1 = RvalueRef(x2));
    let mut raw_ptr1: *mut i32 =
        (&mut (*((std_unique_ptr_int__std_default_delete_int__::operator_deref(LvalueRef::bind(
            &raw const x1,
        )))
        .as_ptr() as *mut i32)) as *mut i32);
    (*raw_ptr1).prefix_inc();
    assign!(
        (*((std_unique_ptr_SafePointer__std_default_delete_SafePointer__::operator_deref(
            LvalueRef::bind(&raw const (*safe_ptr)),
        ))
        .as_ptr() as *mut SafePointer))
            .ptr = RvalueRef(x1)
    );
    SafePointer::inc(LvalueRef::bind(
        &raw mut (*((std_unique_ptr_SafePointer__std_default_delete_SafePointer__::operator_deref(
            LvalueRef::bind(&raw const (*safe_ptr)),
        ))
        .as_ptr() as *mut SafePointer)),
    ));
    SafePointer::inc(LvalueRef::bind(
        &raw mut (*((std_unique_ptr_SafePointer__std_default_delete_SafePointer__::operator_deref(
            LvalueRef::bind(&raw const (*safe_ptr)),
        ))
        .as_ptr() as *mut SafePointer)),
    ));
    object!(x3, (std_unique_ptr_int__std_default_delete_int__), |x3| {
        temporary!(__tmp_2: i32 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_2 = 10);
            make_unique_1(x3, RvalueRef::bind(&mut __tmp_2))
        })
    });
    object!(x4, (std_unique_ptr_int__std_default_delete_int__), |x4| {
        temporary!(__tmp_3: i32 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_3 = 20);
            make_unique_1(x4, RvalueRef::bind(&mut __tmp_3))
        })
    });
    (*((std_unique_ptr_int__std_default_delete_int__::operator_deref(LvalueRef::bind(
        &raw const x3,
    )))
    .as_ptr() as *mut i32)) = ((*((std_unique_ptr_int__std_default_delete_int__::operator_deref(
        LvalueRef::bind(&raw const x3),
    ))
    .as_ptr() as *mut i32))
        + (*((std_unique_ptr_int__std_default_delete_int__::operator_deref(LvalueRef::bind(
            &raw const x4,
        )))
        .as_ptr() as *mut i32)));
    assign!(x4 = RvalueRef(x3));
    let mut raw_ptr2: *mut i32 =
        (&mut (*((std_unique_ptr_int__std_default_delete_int__::operator_deref(LvalueRef::bind(
            &raw const x4,
        )))
        .as_ptr() as *mut i32)) as *mut i32);
    (*raw_ptr2) += 1;
    object!(
        pair,
        (std_unique_ptr_Pair__std_default_delete_Pair__),
        |pair| {
            temporary!(__tmp_4: Pair = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_4 = Pair {
                        x: (*raw_ptr2),
                        y: 5,
                    }
                );
                make_unique_2(pair, RvalueRef::bind(&mut __tmp_4))
            })
        }
    );
    Pair::inc(
        LvalueRef::bind(
            &raw mut (*((std_unique_ptr_Pair__std_default_delete_Pair__::operator_deref(
                LvalueRef::bind(&raw const pair),
            ))
            .as_ptr() as *mut Pair)),
        ),
        10,
    );
    ( * ((std_unique_ptr_int__std_default_delete_int__ :: operator_deref ( LvalueRef::bind(&raw const ( ( * ((std_unique_ptr_SafePointer__std_default_delete_SafePointer__ :: operator_deref ( LvalueRef::bind(&raw const ( * safe_ptr ) ) , ) ).as_ptr() as *mut SafePointer ) ) ) . ptr ) , ) ).as_ptr() as *mut i32 ) ) = ( ( ( ( ( * ((std_unique_ptr_int__std_default_delete_int__ :: operator_deref ( LvalueRef::bind(&raw const ( ( * ((std_unique_ptr_SafePointer__std_default_delete_SafePointer__ :: operator_deref ( LvalueRef::bind(&raw const ( * safe_ptr ) ) , ) ).as_ptr() as *mut SafePointer ) ) ) . ptr ) , ) ).as_ptr() as *mut i32 ) ) ) + ( ( ( * ((std_unique_ptr_Pair__std_default_delete_Pair__ :: operator_deref ( LvalueRef::bind(&raw const pair ) , ) ).as_ptr() as *mut Pair ) ) ) . x ) ) ) + ( ( ( * ((std_unique_ptr_Pair__std_default_delete_Pair__ :: operator_deref ( LvalueRef::bind(&raw const pair ) , ) ).as_ptr() as *mut Pair ) ) ) . y ) ) ;
}
pub unsafe fn Consume_22(
    safe_ptr: ParameterObject<std_unique_ptr_SafePointer__std_default_delete_SafePointer__>,
) -> i32 {
    let safe_ptr =
        (safe_ptr.as_ptr() as *mut std_unique_ptr_SafePointer__std_default_delete_SafePointer__);
    object!(
        x,
        std_unique_ptr_SafePointer__std_default_delete_SafePointer__::constructor_6(
            RvalueRef::bind(safe_ptr)
        )
    );
    object!(
        p,
        std_unique_ptr_Pair__std_default_delete_Pair__::constructor_3_1(
            (Box::leak(Box::<Pair>::new(<Pair>::default())) as *mut Pair)
        )
    );
    return ( ( ( * ((std_unique_ptr_int__std_default_delete_int__ :: operator_deref ( LvalueRef::bind(&raw const ( ( * ((std_unique_ptr_SafePointer__std_default_delete_SafePointer__ :: operator_deref ( LvalueRef::bind(&raw const x ) , ) ).as_ptr() as *mut SafePointer ) ) ) . ptr ) , ) ).as_ptr() as *mut i32 ) ) ) + ( ( * std_unique_ptr_Pair__std_default_delete_Pair__ :: operator_arrow ( LvalueRef::bind(&raw const p ) , ) ) . x ) ) ;
}
pub unsafe fn RndStuff_23() {
    object!(
        x1,
        std_unique_ptr_intarrarr__std_default_delete_intarrarr__::constructor_1_1()
    );
    object!(
        x2,
        std_unique_ptr_intarrarr__std_default_delete_intarrarr__::constructor_3_2(
            Box::leak((0..100_usize).map(|_| 0_i32).collect::<Box<[i32]>>()).as_mut_ptr()
        )
    );
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (100)) {
            'for_body: {
                (*((std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
                    LvalueRef::bind(&raw const x2),
                    (i as usize),
                ))
                .as_ptr() as *mut i32)) = 1;
            }
            i.prefix_inc();
        }
    }
    std_unique_ptr_intarrarr__std_default_delete_intarrarr__::reset_20_int_ptr_void(
        LvalueRef::bind(&raw mut x2),
        Box::leak((0..200_usize).map(|_| 0_i32).collect::<Box<[i32]>>()).as_mut_ptr(),
    );
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (200)) {
            'for_body: {
                (*((std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
                    LvalueRef::bind(&raw const x2),
                    (i as usize),
                ))
                .as_ptr() as *mut i32)) = 2;
            }
            i.prefix_inc();
        }
    }
    let mut p2: *mut i32 = std_unique_ptr_intarrarr__std_default_delete_intarrarr__::get(
        LvalueRef::bind(&raw const x2),
    );
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (200)) {
            'for_body: {
                assert!(((*p2.offset((i) as isize)) == (2)));
            }
            i.prefix_inc();
        }
    }
    object!(
        x3,
        (std_unique_ptr_Pairarrarr__std_default_delete_Pairarrarr__),
        |x3| make_unique_18(x3, 10_usize,)
    );
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (10)) {
            'for_body: {
                (*((std_unique_ptr_Pairarrarr__std_default_delete_Pairarrarr__::operator_index(
                    LvalueRef::bind(&raw const x3),
                    (i as usize),
                ))
                .as_ptr() as *mut Pair)) = Pair { x: 1, y: 2 };
            }
            i.prefix_inc();
        }
    }
    let mut p3_0: *mut Pair = std_unique_ptr_Pairarrarr__std_default_delete_Pairarrarr__::get(
        LvalueRef::bind(&raw const x3),
    );
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (10)) {
            'for_body: {
                assert!((((*p3_0.offset((i) as isize)).x) == (1)));
                assert!((((*p3_0.offset((i) as isize)).y) == (2)));
                Pair::inc ( LvalueRef::bind(&raw mut ( * ((std_unique_ptr_Pairarrarr__std_default_delete_Pairarrarr__ :: operator_index ( LvalueRef::bind(&raw const x3 ) , ( i as usize ) , ) ).as_ptr() as *mut Pair ) ) ) , 10 , ) ;
                assert!((((*p3_0.offset((i) as isize)).x) == (11)));
                assert!((((*p3_0.offset((i) as isize)).y) == (12)));
            }
            i.prefix_inc();
        }
    }
    std_unique_ptr_Pairarrarr__std_default_delete_Pairarrarr__::reset_20_struct_Pair_ptr_void(
        LvalueRef::bind(&raw mut x3),
        Box::leak(
            (0..50_usize)
                .map(|_| <Pair>::default())
                .collect::<Box<[Pair]>>(),
        )
        .as_mut_ptr(),
    );
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (50)) {
            'for_body: {
                (*((std_unique_ptr_Pairarrarr__std_default_delete_Pairarrarr__::operator_index(
                    LvalueRef::bind(&raw const x3),
                    (i as usize),
                ))
                .as_ptr() as *mut Pair)) = Pair {
                    x: -1_i32,
                    y: -2_i32,
                };
            }
            i.prefix_inc();
        }
    }
    let mut p3_1: *mut Pair = std_unique_ptr_Pairarrarr__std_default_delete_Pairarrarr__::get(
        LvalueRef::bind(&raw const x3),
    );
    assert!(((p3_0) != (p3_1)));
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (50)) {
            'for_body: {
                assert!((((*p3_1.offset((i) as isize)).x) == (-1_i32)));
                assert!((((*p3_1.offset((i) as isize)).y) == (-2_i32)));
                Pair::inc ( LvalueRef::bind(&raw mut ( * ((std_unique_ptr_Pairarrarr__std_default_delete_Pairarrarr__ :: operator_index ( LvalueRef::bind(&raw const x3 ) , ( i as usize ) , ) ).as_ptr() as *mut Pair ) ) ) , - 10_i32 , ) ;
                assert!((((*p3_1.offset((i) as isize)).x) == (-11_i32)));
                assert!((((*p3_1.offset((i) as isize)).y) == (-12_i32)));
            }
            i.prefix_inc();
        }
    }
}
pub unsafe fn unique_ptr_that_wraps_container_24() {
    object!(v, (std_unique_ptr_std_basic_string_char_arrarr__std_default_delete_std_basic_string_char_arrarr__ ), |v| make_unique_19 ( v , 2_usize , ) );
    assert!((( ( ((( * ((std_unique_ptr_std_basic_string_char_arrarr__std_default_delete_std_basic_string_char_arrarr__ :: operator_index ( LvalueRef::bind(&raw const v ) , 0_usize , ) ).as_ptr() as *mut Vec<libc::c_char> ) ) ).len() - 1) ) == ( 0_usize ) ) ));
    assert!((( ( ((( * ((std_unique_ptr_std_basic_string_char_arrarr__std_default_delete_std_basic_string_char_arrarr__ :: operator_index ( LvalueRef::bind(&raw const v ) , 1_usize , ) ).as_ptr() as *mut Vec<libc::c_char> ) ) ).len() - 1) ) == ( 0_usize ) ) ));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Point {
    pub x: i32,
    pub y: i64,
}
impl Point {
    pub unsafe fn constructor_1(this: *mut Self, mut a: i32, mut b: i32) {
        (&raw mut (*this).x).write(a);
        (&raw mut (*this).y).write((b as i64));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct SelfPointer {
    pub self_: *mut SelfPointer,
}
impl SelfPointer {
    pub unsafe fn constructor_1(this: *mut Self, mut _a0: i32) {
        (&raw mut (*this).self_).write(this);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Incremented {
    pub n: i32,
}
impl Incremented {
    pub unsafe fn constructor_1(this: *mut Self, mut a: i32) {
        (&raw mut (*this).n).write(a);
        (*this).n.prefix_inc();
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
pub struct MoveCounter {
    pub moves: i32,
}
impl MoveCounter {
    pub unsafe fn constructor_1(this: *mut Self, mut a: i32) {
        (&raw mut (*this).moves).write(a);
    }
    pub unsafe fn constructor_2(this: *mut Self, o: RvalueRef<MoveCounter>) {
        let o = (o.as_ptr() as *mut MoveCounter);
        (&raw mut (*this).moves).write((((*o).moves) + (1)));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct DestroyCounter {
    pub target: *mut i32,
}
impl DestroyCounter {
    pub unsafe fn constructor_1(this: *mut Self, mut p: *mut i32) {
        (&raw mut (*this).target).write(p);
    }
}
impl Destructible for DestroyCounter {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut DestroyCounter);
        (*(*this).target).prefix_inc();
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Text {
    pub constant: bool,
}
impl Text {
    pub unsafe fn constructor_1(this: *mut Self, mut s: *mut libc::c_char) {
        (&raw mut (*this).constant).write(false);
        (*this).constant = (s).is_null();
    }
    pub unsafe fn constructor_2(this: *mut Self, mut s: *const libc::c_char) {
        (&raw mut (*this).constant).write(false);
        (*this).constant = !((s).is_null());
    }
}
pub unsafe fn make_unique_constructors_25() {
    let mut k: i32 = 5;
    object!(
        simple,
        (std_unique_ptr_Point__std_default_delete_Point__),
        |simple| {
            temporary!(__tmp_5: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_6: i32 = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_5 = 3);
                temporary!(__tmp_6 = 4);
                make_unique_3(
                    simple,
                    RvalueRef::bind(&mut __tmp_5),
                    RvalueRef::bind(&mut __tmp_6),
                )
            })
        }
    );
    object!(
        lvalues,
        (std_unique_ptr_Point__std_default_delete_Point__),
        |lvalues| ({
            let _args_0: *mut i32 = &mut k;
            let _args_1: *mut i32 = &mut k;
            make_unique_4(lvalues, LvalueRef::bind(_args_0), LvalueRef::bind(_args_1))
        })
    );
    object!(
        copy,
        (std_unique_ptr_Point__std_default_delete_Point__),
        |copy| make_unique_5(
            copy,
            LvalueRef::bind(
                &mut (*((std_unique_ptr_Point__std_default_delete_Point__::operator_deref(
                    LvalueRef::bind(&raw const simple),
                ))
                .as_ptr() as *mut Point))
            ),
        )
    );
    assert!(
        ((((*std_unique_ptr_Point__std_default_delete_Point__::operator_arrow(LvalueRef::bind(
            &raw const simple
        ),))
        .x) == (3))
            && (((*std_unique_ptr_Point__std_default_delete_Point__::operator_arrow(
                LvalueRef::bind(&raw const simple),
            ))
            .y) == (4_i64)))
    );
    assert!(
        ((((*std_unique_ptr_Point__std_default_delete_Point__::operator_arrow(LvalueRef::bind(
            &raw const lvalues
        ),))
        .x) == (5))
            && (((*std_unique_ptr_Point__std_default_delete_Point__::operator_arrow(
                LvalueRef::bind(&raw const lvalues),
            ))
            .y) == (5_i64)))
    );
    assert!(
        ((((*std_unique_ptr_Point__std_default_delete_Point__::operator_arrow(LvalueRef::bind(
            &raw const copy
        ),))
        .x) == (3))
            && (((*std_unique_ptr_Point__std_default_delete_Point__::operator_arrow(
                LvalueRef::bind(&raw const copy),
            ))
            .y) == (4_i64)))
    );
    object!(
        reads_last,
        (std_unique_ptr_Point__std_default_delete_Point__),
        |reads_last| {
            temporary!(__tmp_7: i32 = ZeroInitialization::zero_init());
            ({
                let _args_0: *mut i32 = &mut k;
                temporary!(__tmp_7 = k.postfix_inc());
                make_unique_6(
                    reads_last,
                    LvalueRef::bind(_args_0),
                    RvalueRef::bind(&mut __tmp_7),
                )
            })
        }
    );
    assert!(
        ((((*std_unique_ptr_Point__std_default_delete_Point__::operator_arrow(LvalueRef::bind(
            &raw const reads_last
        ),))
        .x) == (6))
            && (((*std_unique_ptr_Point__std_default_delete_Point__::operator_arrow(
                LvalueRef::bind(&raw const reads_last),
            ))
            .y) == (5_i64)))
    );
    object!(
        self_,
        (std_unique_ptr_SelfPointer__std_default_delete_SelfPointer__),
        |self_| {
            temporary!(__tmp_8: i32 = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_8 = 1);
                make_unique_7(self_, RvalueRef::bind(&mut __tmp_8))
            })
        }
    );
    assert!(
        (((*std_unique_ptr_SelfPointer__std_default_delete_SelfPointer__::operator_arrow(
            LvalueRef::bind(&raw const self_),
        ))
        .self_)
            == (std_unique_ptr_SelfPointer__std_default_delete_SelfPointer__::get(
                LvalueRef::bind(&raw const self_),
            )))
    );
    object!(
        body,
        (std_unique_ptr_Incremented__std_default_delete_Incremented__),
        |body| {
            temporary!(__tmp_9: i32 = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_9 = 1);
                make_unique_8(body, RvalueRef::bind(&mut __tmp_9))
            })
        }
    );
    assert!(
        (((*std_unique_ptr_Incremented__std_default_delete_Incremented__::operator_arrow(
            LvalueRef::bind(&raw const body),
        ))
        .n) == (2))
    );
    object!(
        in_place,
        (std_unique_ptr_MoveCounter__std_default_delete_MoveCounter__),
        |in_place| {
            temporary!(__tmp_10: i32 = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_10 = 0);
                make_unique_9(in_place, RvalueRef::bind(&mut __tmp_10))
            })
        }
    );
    object!(
        moved,
        (std_unique_ptr_MoveCounter__std_default_delete_MoveCounter__),
        |moved| {
            temporary!(__tmp_11: MoveCounter = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_11, MoveCounter::constructor_1(&raw mut __tmp_11, 0));
                make_unique_10(moved, RvalueRef::bind(&mut __tmp_11))
            })
        }
    );
    assert!(
        ((((*std_unique_ptr_MoveCounter__std_default_delete_MoveCounter__::operator_arrow(
            LvalueRef::bind(&raw const in_place),
        ))
        .moves)
            == (0))
            && (((*std_unique_ptr_MoveCounter__std_default_delete_MoveCounter__::operator_arrow(
                LvalueRef::bind(&raw const moved),
            ))
            .moves)
                == (1)))
    );
    let mut buffer: [libc::c_char; 2] = std::mem::transmute(*b"a\0");
    let mut text: *mut libc::c_char = buffer.as_mut_ptr();
    let mut constant_text: *const libc::c_char = (buffer.as_mut_ptr()).cast_const();
    {
        temporary!(__tmp_12: std_unique_ptr_Text__std_default_delete_Text__ = ZeroInitialization::zero_init());
        assert!(
            (!((*std_unique_ptr_Text__std_default_delete_Text__::operator_arrow(
                LvalueRef::bind(
                    &(*(temporary!(
                        __tmp_12,
                        make_unique_11(&raw mut __tmp_12, LvalueRef::bind(&mut text),)
                    )))
                ),
            ))
            .constant))
        )
    };
    {
        temporary!(__tmp_13: std_unique_ptr_Text__std_default_delete_Text__ = ZeroInitialization::zero_init());
        assert!(
            ((*std_unique_ptr_Text__std_default_delete_Text__::operator_arrow(LvalueRef::bind(
                &(*(temporary!(
                    __tmp_13,
                    make_unique_12(&raw mut __tmp_13, LvalueRef::bind(&mut constant_text),)
                )))
            ),))
            .constant)
        )
    };
    let mut size: usize = 6_usize;
    object!(
        from_size,
        (std_unique_ptr_Point__std_default_delete_Point__),
        |from_size| ({
            let _args_0: *mut u64 = &mut *(&raw mut size).cast::<u64>();
            let _args_1: *mut u64 = &mut *(&raw mut size).cast::<u64>();
            make_unique_13(
                from_size,
                LvalueRef::bind(_args_0),
                LvalueRef::bind(_args_1),
            )
        })
    );
    object!(
        moves,
        (std_unique_ptr_MoveCounter__std_default_delete_MoveCounter__),
        |moves| make_unique_14(moves, LvalueRef::bind(&mut *(&raw mut size).cast::<u64>()),)
    );
    object!(
        scalar,
        (std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__),
        |scalar| make_unique_15(scalar, LvalueRef::bind(&mut *(&raw mut size).cast::<u64>()),)
    );
    object!(
        array,
        (std_unique_ptr_intarrarr__std_default_delete_intarrarr__),
        |array| make_unique_20(array, size,)
    );
    assert!((( ( ( ( * std_unique_ptr_Point__std_default_delete_Point__ :: operator_arrow ( LvalueRef::bind(&raw const from_size ) , ) ) . y ) == ( 6_i64 ) ) ) && ( ( ( ( * std_unique_ptr_MoveCounter__std_default_delete_MoveCounter__ :: operator_arrow ( LvalueRef::bind(&raw const moves ) , ) ) . moves ) == ( 6 ) ) ) && ( ( ( ( * ((std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__ :: operator_deref ( LvalueRef::bind(&raw const scalar ) , ) ).as_ptr() as *mut u64 ) ) ) == ( 6_u64 ) ) ) ));
    assert!(
        ((*((std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
            LvalueRef::bind(&raw const array),
            (size).wrapping_sub(1_usize),
        ))
        .as_ptr() as *mut i32))
            == (0))
    );
    let mut destroyed: i32 = 0;
    object!(
        counter,
        (std_unique_ptr_DestroyCounter__std_default_delete_DestroyCounter__),
        |counter| {
            temporary!(__tmp_14: *mut i32 = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_14 = (&mut destroyed as *mut i32));
                make_unique_16(counter, RvalueRef::bind(&mut __tmp_14))
            })
        }
    );
    assert!((( ( ( destroyed ) == ( 0 ) ) ) && ( ( ( ( * std_unique_ptr_DestroyCounter__std_default_delete_DestroyCounter__ :: operator_arrow ( LvalueRef::bind(&raw const counter ) , ) ) . target ) == ( ( & mut destroyed as *mut i32 ) ) ) ) ));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(x, (std_unique_ptr_int__std_default_delete_int__), |x| {
        temporary!(__tmp_15: i32 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_15 = 0);
            make_unique_1(x, RvalueRef::bind(&mut __tmp_15))
        })
    });
    object!(
        safe_ptr,
        (std_unique_ptr_SafePointer__std_default_delete_SafePointer__),
        |safe_ptr| {
            temporary!(__tmp_16: SafePointer = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_16, {
                    std_unique_ptr_int__std_default_delete_int__::constructor_6(
                        &raw mut (*&raw mut __tmp_16).ptr,
                        RvalueRef::bind(&mut x),
                    );
                });
                make_unique_17(safe_ptr, RvalueRef::bind(&mut __tmp_16))
            })
        }
    );
    DoStuffWithSafePointer_21(LvalueRef::bind(&mut safe_ptr));
    {
        temporary!(__tmp_17: std_unique_ptr_SafePointer__std_default_delete_SafePointer__ = ZeroInitialization::zero_init());
        assert!(
            (({
                temporary!(
                    __tmp_17,
                    std_unique_ptr_SafePointer__std_default_delete_SafePointer__::constructor_6(
                        &raw mut __tmp_17,
                        RvalueRef::bind(&mut safe_ptr)
                    )
                );
                Consume_22(ParameterObject::bind(&mut __tmp_17))
            }) == (60))
        )
    };
    object!(
        p,
        std_unique_ptr_int__std_default_delete_int__::constructor_3_2(
            (Box::leak(Box::new(1)) as *mut i32)
        )
    );
    std_unique_ptr_int__std_default_delete_int__::reset(
        LvalueRef::bind(&raw mut p),
        (Box::leak(Box::new(2)) as *mut i32),
    );
    assert!(
        ((*((std_unique_ptr_int__std_default_delete_int__::operator_deref(LvalueRef::bind(
            &raw const p
        ),))
        .as_ptr() as *mut i32))
            == (2))
    );
    std_unique_ptr_int__std_default_delete_int__::reset(
        LvalueRef::bind(&raw mut p),
        std::ptr::null_mut(),
    );
    assert!(
        ({
            let _p: *const std_unique_ptr_int__std_default_delete_int__ = &p;
            operator_eq_0(LvalueRef::bind(_p), std::ptr::null_mut())
        })
    );
    unique_ptr_that_wraps_container_24();
    make_unique_constructors_25();
    return 0;
}
impl MoveAssignable for std_unique_ptr_DestroyCounter__std_default_delete_DestroyCounter__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_DestroyCounter__std_default_delete_DestroyCounter__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_Incremented__std_default_delete_Incremented__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_Incremented__std_default_delete_Incremented__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_MoveCounter__std_default_delete_MoveCounter__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_MoveCounter__std_default_delete_MoveCounter__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_Pair__std_default_delete_Pair__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_Pair__std_default_delete_Pair__::move_assign is never defined")
    }
}
impl MoveAssignable for std_unique_ptr_Pairarrarr__std_default_delete_Pairarrarr__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_Pairarrarr__std_default_delete_Pairarrarr__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_Point__std_default_delete_Point__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_Point__std_default_delete_Point__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_SafePointer__std_default_delete_SafePointer__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_SafePointer__std_default_delete_SafePointer__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_SelfPointer__std_default_delete_SelfPointer__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_SelfPointer__std_default_delete_SelfPointer__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_Text__std_default_delete_Text__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_Text__std_default_delete_Text__::move_assign is never defined")
    }
}
impl MoveAssignable for std_unique_ptr_intarrarr__std_default_delete_intarrarr__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_intarrarr__std_default_delete_intarrarr__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_std_basic_string_char_arrarr__std_default_delete_std_basic_string_char_arrarr__ { unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_unique_ptr_std_basic_string_char_arrarr__std_default_delete_std_basic_string_char_arrarr__::move_assign is never defined") } }
impl MoveAssignable for std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__::move_assign is never defined"
        )
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
