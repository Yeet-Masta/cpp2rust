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
pub struct Sum {
    pub total: i32,
}
impl Sum {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn construct_1(this: *mut Self, mut n: i32, __args: Box<[VaArg]>) {
        (&raw mut (*this).total).write(0);
        let mut args: *const VaArg = ::std::ptr::null();
        args = __args.as_ptr();
        {
            let mut i: i32 = 0;
            'loop_: while (i) < (n) {
                'for_body: {
                    (*this).total += args.arg::<i32>();
                }
                i.prefix_inc();
            }
        };
    }
}
impl Default for Sum {
    fn default() -> Self {
        unsafe { Sum { total: 0 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Base {
    pub name: *const libc::c_char,
    pub x: f64,
}
impl Base {
    pub unsafe fn construct(this: *mut Self, mut name: *const libc::c_char, __args: Box<[VaArg]>) {
        (&raw mut (*this).name).write(name);
        (&raw mut (*this).x).write(0_f64);
        let mut args: *const VaArg = ::std::ptr::null();
        args = __args.as_ptr();
        (*this).x = args.arg::<f64>();
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Derived {
    pub __base: Base,
    pub k: i32,
}
impl Derived {
    pub unsafe fn constructor_1(this: *mut Self, mut k: i32) {
        Base::construct(
            &raw mut (*this).__base,
            c"derived".as_ptr(),
            Box::<[VaArg]>::from([((2.5_f64) * (k as f64)).into()]),
        );
        (&raw mut (*this).k).write(k);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Any {
    pub v: i32,
}
impl Any {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Any {
    fn default() -> Self {
        unsafe { Any { v: 7 } }
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: Sum = <Sum>::default();
    object!(
        b,
        Sum::construct_1(
            3,
            Box::<[VaArg]>::from([(1).into(), (2).into(), (3).into(),])
        )
    );
    let mut c: *mut Sum = {
        let __p: *mut Sum = Box::leak(Box::new(<Sum>::zero_init()));
        Sum::construct_1(__p, 2, Box::<[VaArg]>::from([(10).into(), (20).into()]));
        __p
    };
    object!(d, Sum::construct_1(1, Box::<[VaArg]>::from([(5).into(),])));
    object!(e, Derived::constructor_1(2));
    let mut n: i32 = 1;
    let mut f: Any = <Any>::default();
    let mut g: Any = <Any>::default();
    let mut h: Any = {
        let _ = n.postfix_inc();
        <Any>::default()
    };
    libc::printf(c"%d ".as_ptr() as *const libc::c_char, n);
    let mut i: [Any; 2] = [<Any>::default(); 2];
    libc::printf(
        c"%d %d %d %d %s %.1f %d\n".as_ptr() as *const libc::c_char,
        a.total,
        b.total,
        (*c).total,
        d.total,
        e.__base.name,
        e.__base.x,
        e.k,
    );
    libc::printf(
        c"%d %d %d %d\n".as_ptr() as *const libc::c_char,
        f.v,
        g.v,
        h.v,
        i[(1) as usize].v,
    );
    {
        temporary!(__tmp_0: Sum = ZeroInitialization::zero_init());
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            (*temporary!(
                __tmp_0,
                Sum::construct_1(
                    &raw mut __tmp_0,
                    2,
                    Box::<[VaArg]>::from([(4).into(), (5).into(),])
                )
            ))
            .total,
        )
    };
    {
        let __p = c;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
