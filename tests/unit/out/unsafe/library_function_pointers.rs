#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn __invoke_0(f: LvalueRef<C>, args: LvalueRef<i32>) -> i32 {
    let f = (f.as_ptr() as *mut C);
    let args = (args.as_ptr() as *mut i32);
    {
        return C::operator_call(LvalueRef::bind(&raw mut (*f)), (*args));
    }
    panic!("ub: non-void function does not return a value")
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct C {
    pub n: i32,
}
impl C {
    pub unsafe fn operator_call(this: LvalueRef<Self>, mut x: i32) -> i32 {
        let this = (this.as_ptr() as *mut C);
        (*this).n += x;
        return (*this).n;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for C {
    fn default() -> Self {
        unsafe { C { n: 0 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct H_std_reference_wrapper_C__ {
    pub f: *mut C,
}
impl H_std_reference_wrapper_C__ {
    pub unsafe fn go(this: LvalueRef<Self>, mut x: i32) {
        let this = (this.as_ptr() as *mut H_std_reference_wrapper_C__);
        reference_wrapper_operator_Call_1(LvalueRef::bind(&(*this).f), LvalueRef::bind(&mut x));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<H_std_reference_wrapper_C__>) {
        let _a0 = (_a0.as_ptr() as *mut H_std_reference_wrapper_C__);
        (&raw mut (*this).f).write((*_a0).f);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct H_void__ptr__const_char_ptr__ {
    pub f: Option<unsafe fn(*const libc::c_char)>,
}
impl H_void__ptr__const_char_ptr__ {
    pub unsafe fn raw_(this: LvalueRef<Self>) -> *mut ::libc::c_void {
        let this = (this.as_ptr() as *mut H_void__ptr__const_char_ptr__);
        return ((&mut ((*this).f) as *mut Option<unsafe fn(*const libc::c_char)>)
            as *mut ::libc::c_void);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct H_C_ {
    pub f: C,
}
impl H_C_ {
    pub unsafe fn raw_(this: LvalueRef<Self>) -> *mut ::libc::c_void {
        let this = (this.as_ptr() as *mut H_C_);
        return ((&mut (*this).f as *mut C) as *mut ::libc::c_void);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for H_C_ {
    fn default() -> Self {
        unsafe { H_C_ { f: <C>::default() } }
    }
}
pub unsafe fn show_2(mut s: *const libc::c_char) {
    libc::printf(c"%s\n".as_ptr() as *const libc::c_char, (s));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut c: C = <C>::default();
    let mut h: H_std_reference_wrapper_C__ = H_std_reference_wrapper_C__ {
        f: ref_3(LvalueRef::bind(&mut c)),
    };
    H_std_reference_wrapper_C__::go(LvalueRef::bind(&raw mut h), 3);
    H_std_reference_wrapper_C__::go(LvalueRef::bind(&raw mut h), 4);
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, (c.n));
    let mut k: H_void__ptr__const_char_ptr__ = H_void__ptr__const_char_ptr__ {
        f: Some(show_2 as unsafe fn(*const libc::c_char)),
    };
    (k.f).unwrap()(c"a".as_ptr());
    let mut v: *mut ::libc::c_void =
        H_void__ptr__const_char_ptr__::raw_(LvalueRef::bind(&raw mut k));
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        ((!((v).is_null())) as i32),
    );
    let mut hc: H_C_ = <H_C_>::default();
    (*(H_C_::raw_(LvalueRef::bind(&raw mut hc)) as *mut C)).n = 7;
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (C::operator_call(LvalueRef::bind(&raw mut hc.f), 1)),
    );
    let mut len: Option<unsafe fn(*const libc::c_char) -> usize> =
        Some(strlen_pointer_4 as unsafe fn(*const libc::c_char) -> usize);
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        ((len).unwrap()(c"four".as_ptr()) as i32),
    );
    let mut cl: Option<unsafe fn(*mut ::libc::FILE) -> i32> =
        Some(fclose_pointer_5 as unsafe fn(*mut ::libc::FILE) -> i32);
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        ((cl).unwrap()(libc::fopen((c"/dev/null".as_ptr()), (c"r".as_ptr())))),
    );
    let mut pf: Option<unsafe fn(*const libc::c_char) -> i32> =
        (Some(puts_pointer_6 as unsafe fn(*const libc::c_char) -> i32));
    (pf).unwrap()(c"x".as_ptr());
    0
}
pub unsafe fn ref_3(object: LvalueRef<C>) -> *mut C {
    let object = (object.as_ptr() as *mut C);
    return (object).bind_lvalue().as_ptr();
}
pub unsafe fn reference_wrapper_operator_Call_1(
    wrapper: LvalueRef<Const<*mut C>>,
    args: LvalueRef<i32>,
) -> i32 {
    let wrapper = (wrapper.as_ptr() as *const *mut C);
    let args = (args.as_ptr() as *mut i32);
    return __invoke_0(LvalueRef::bind((*wrapper)), LvalueRef::bind(args));
}
pub unsafe fn strlen_pointer_4(mut arg0: *const libc::c_char) -> usize {
    return libc::strlen((arg0));
}
pub unsafe fn fclose_pointer_5(mut arg0: *mut ::libc::FILE) -> i32 {
    return libc::fclose((arg0));
}
pub unsafe fn puts_pointer_6(mut arg0: *const libc::c_char) -> i32 {
    return libc::puts((arg0));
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
