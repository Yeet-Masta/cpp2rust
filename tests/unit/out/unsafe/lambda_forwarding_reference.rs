#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn g_0(f: RvalueRef<FnPtr<fn(i32) -> i32>>) -> i32 {
    let f = (f.as_ptr() as *mut FnPtr<fn(i32) -> i32>);
    return (*f).call(2);
}
pub unsafe fn g_1(f: RvalueRef<FnPtr<fn(i32) -> i32>>) -> i32 {
    let f = (f.as_ptr() as *mut FnPtr<fn(i32) -> i32>);
    return (*f).call(2);
}
impl W {
    pub unsafe fn constructor_1_1(this: *mut Self, f: RvalueRef<FnPtr<fn(i32) -> i32>>) {
        let f = (f.as_ptr() as *mut FnPtr<fn(i32) -> i32>);
        (&raw mut (*this).v).write((*f).call(3));
    }
}
impl W {
    pub unsafe fn constructor_1_2(this: *mut Self, f: RvalueRef<FnPtr<fn(i32) -> i32>>) {
        let f = (f.as_ptr() as *mut FnPtr<fn(i32) -> i32>);
        (&raw mut (*this).v).write((*f).call(3));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct W {
    pub v: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct H__lambda_at_lambda_forwarding_reference_cpp_25_20__ {
    pub f: FnPtr<fn(i32) -> i32>,
}
impl H__lambda_at_lambda_forwarding_reference_cpp_25_20__ {
    pub unsafe fn constructor_1(this: *mut Self, x: RvalueRef<FnPtr<fn(i32) -> i32>>) {
        let x = (x.as_ptr() as *mut FnPtr<fn(i32) -> i32>);
        (&raw mut (*this).f).write((*x).move_from());
    }
}
pub unsafe fn h_2(f: RvalueRef<FnPtr<fn(i32) -> i32>>) -> i32 {
    let f = (f.as_ptr() as *mut FnPtr<fn(i32) -> i32>);
    let mut p: *mut H__lambda_at_lambda_forwarding_reference_cpp_25_20__ = {
        let __p: *mut H__lambda_at_lambda_forwarding_reference_cpp_25_20__ = Box::leak(Box::new(
            <H__lambda_at_lambda_forwarding_reference_cpp_25_20__>::zero_init(),
        ));
        H__lambda_at_lambda_forwarding_reference_cpp_25_20__::constructor_1(
            __p,
            RvalueRef::bind(f),
        );
        __p
    };
    let mut r: i32 = (*p).f.call(5);
    {
        let __p = p;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
    return r;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut k: i32 = 1;
    {
        temporary!(__tmp_0: FnPtr<fn(i32 ,) -> i32 > = ZeroInitialization::zero_init());
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            ({
                temporary!(
                    __tmp_0 = FnPtr::<fn(i32) -> i32>::new(|mut x: i32| -> i32 {
                        unsafe {
                            return -x;
                        }
                    })
                );
                g_0(RvalueRef::bind(&mut __tmp_0))
            }),
        )
    };
    {
        temporary!(__tmp_1: FnPtr<fn(i32 ,) -> i32 > = ZeroInitialization::zero_init());
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            ({
                temporary!(
                    __tmp_1 = lambda!(
                        {
                            let k: *mut i32 = &mut k;
                        },
                        |mut x: i32| -> i32 {
                            return ((*k) + (x));
                        }
                    )
                );
                g_1(RvalueRef::bind(&mut __tmp_1))
            }),
        )
    };
    object!(w, (W), |w| {
        temporary!(__tmp_2: FnPtr<fn(i32 ,) -> i32 > = ZeroInitialization::zero_init());
        W::constructor_1_1(
            w,
            RvalueRef::bind(temporary!(
                __tmp_2 = FnPtr::<fn(i32) -> i32>::new(|mut x: i32| -> i32 {
                    unsafe {
                        return x;
                    }
                })
            )),
        )
    });
    object!(z, (W), |z| {
        temporary!(__tmp_3: FnPtr<fn(i32 ,) -> i32 > = ZeroInitialization::zero_init());
        W::constructor_1_2(
            z,
            RvalueRef::bind(temporary!(
                __tmp_3 = lambda!(
                    {
                        let k: *mut i32 = &mut k;
                    },
                    |mut x: i32| -> i32 {
                        return ((x) + (*k));
                    }
                )
            )),
        )
    });
    libc::printf(c"%d %d\n".as_ptr() as *const libc::c_char, (w.v), (z.v));
    {
        temporary!(__tmp_4: FnPtr<fn(i32 ,) -> i32 > = ZeroInitialization::zero_init());
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            ({
                temporary!(
                    __tmp_4 = lambda!(
                        {
                            let k: i32 = k;
                        },
                        |mut x: i32| -> i32 {
                            return ((x) * (k));
                        }
                    )
                );
                h_2(RvalueRef::bind(&mut __tmp_4))
            }),
        )
    };
    return 0;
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
