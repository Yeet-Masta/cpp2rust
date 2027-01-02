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
pub struct S {
    pub v: i32,
}
impl S {
    pub unsafe fn constructor_1(this: *mut Self, mut _a0: *mut ::libc::c_void) {
        (&raw mut (*this).v).write(1);
    }
    pub unsafe fn constructor_2(this: *mut Self, mut _a0: *mut i32) {
        (&raw mut (*this).v).write(2);
    }
}
pub unsafe fn f_0(mut _a0: *mut ::libc::c_void) -> i32 {
    return 1;
}
pub unsafe fn f_1(mut p: *mut i32) -> i32 {
    return if !(p).is_null() { 3 } else { 2 };
}
pub unsafe fn impl_2(mut _a0: TrueType) -> i32 {
    return 1;
}
pub unsafe fn impl_3(mut _a0: FalseType) -> i32 {
    return 0;
}
pub unsafe fn g_4(mut _a0: i32) -> i32 {
    return ((impl_2(TrueType)) * (10)) + (impl_3(FalseType));
}
pub unsafe fn g_5(mut _a0: f64) -> i32 {
    return ((impl_3(FalseType)) * (10)) + (impl_3(FalseType));
}
pub unsafe fn g_6(mut _a0: *mut i32) -> i32 {
    return ((impl_3(FalseType)) * (10)) + (impl_2(TrueType));
}
pub unsafe fn is_null_7(mut p: *mut i32) -> bool {
    return (p).is_null();
}
pub unsafe fn is_null_8(mut p: *mut ::libc::c_void) -> bool {
    return true;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut n: *mut ::libc::c_void = std::ptr::null_mut();
    let mut m: *mut ::libc::c_void = std::ptr::null_mut();
    let mut p: *mut i32 = std::ptr::null_mut();
    let mut c: *const libc::c_char = std::ptr::null();
    let mut x: i32 = 0;
    libc::printf(
        c"%d %d %d %d\n".as_ptr() as *const libc::c_char,
        f_0(std::ptr::null_mut()),
        f_1(p),
        f_1(&mut x as *mut i32),
        f_0(std::ptr::null_mut::<::libc::c_void>()),
    );
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        ((p) == (::std::ptr::null_mut::<i32>())) as i32,
        ((c).is_null()) as i32,
        ((std::ptr::null_mut::<::libc::c_void>()) == (std::ptr::null_mut::<::libc::c_void>()))
            as i32,
    );
    {
        temporary!(__tmp_0: S = ZeroInitialization::zero_init());
        temporary!(__tmp_1: S = ZeroInitialization::zero_init());
        libc::printf(
            c"%d %d\n".as_ptr() as *const libc::c_char,
            (*temporary!(
                __tmp_0,
                S::constructor_1(&raw mut __tmp_0, std::ptr::null_mut())
            ))
            .v,
            (*temporary!(__tmp_1, S::constructor_2(&raw mut __tmp_1, p))).v,
        )
    };
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        g_4(1),
        g_5(1.5_f64),
        g_6(&mut x as *mut i32),
    );
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        is_null_7(p) as i32,
        is_null_8(std::ptr::null_mut()) as i32,
    );
    let mut five: Tag<()> = Tag::new();
    let mut t: TrueType = TrueType;
    let mut u: TrueType = t;
    libc::printf(
        c"%d %d %d %d\n".as_ptr() as *const libc::c_char,
        integral_constant_operator_Call_9(LvalueRef::bind(&five)) as i32,
        5 as i32,
        (integral_constant_operator_Call_10(LvalueRef::bind(&t)) as bool) as i32,
        ((integral_constant_convert_11(LvalueRef::bind(&u)) as bool) as bool) as i32,
    );
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        ((::std::mem::size_of::<*mut ::libc::c_void>())
            == (::std::mem::size_of::<*mut ::libc::c_void>())) as i32,
    );
    0
}
pub unsafe fn integral_constant_operator_Call_9(_a0: LvalueRef<Const<Tag<()>>>) -> i32 {
    let _a0 = _a0.as_ptr() as *const Tag<()>;
    return 5;
}
pub unsafe fn integral_constant_operator_Call_10(_a0: LvalueRef<Const<TrueType>>) -> bool {
    let _a0 = _a0.as_ptr() as *const TrueType;
    return true;
}
pub unsafe fn integral_constant_convert_11(_a0: LvalueRef<Const<TrueType>>) -> bool {
    let _a0 = _a0.as_ptr() as *const TrueType;
    return true;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_is_integral_int_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_is_pointer_int_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_is_integral_double_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_is_pointer_double_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_is_integral_int_ptr_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_is_pointer_int_ptr_ {
    __empty: EmptyObject,
}
pub unsafe fn __cpp2rust_init_globals() {}
