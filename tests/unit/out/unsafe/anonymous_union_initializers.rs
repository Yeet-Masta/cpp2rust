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
pub union anon_0 {
    pub i: i32,
    pub d: f64,
    pub s: *const libc::c_char,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct A {
    pub k: i32,
    pub anon_0: anon_0,
}
impl A {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).k).write(0);
        (&raw mut (*this).anon_0).write(anon_0 { i: v });
    }
    pub unsafe fn constructor_2(this: *mut Self, mut v: f64) {
        (&raw mut (*this).k).write(1);
        (&raw mut (*this).anon_0).write(anon_0 { d: v });
    }
    pub unsafe fn constructor_3(this: *mut Self, mut v: *const libc::c_char) {
        (&raw mut (*this).k).write(2);
        (&raw mut (*this).anon_0).write(anon_0 { s: v });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct anon_2 {
    pub x: i32,
    pub y: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union anon_1 {
    pub anon_2: anon_2,
    pub both: i64,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct anon_3 {
    pub p: i32,
    pub q: i32,
}
impl anon_3 {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for anon_3 {
    fn default() -> Self {
        unsafe { anon_3 { p: 0_i32, q: 9 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct B {
    pub anon_1: anon_1,
    pub anon_3: anon_3,
}
impl B {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).anon_1).write(anon_1 {
            anon_2: anon_2 { x: 1, y: 2 },
        });
        (&raw mut (*this).anon_3).write(anon_3 { p: 3, q: 9 });
    }
    pub unsafe fn constructor_2(this: *mut Self, mut b: i64) {
        (&raw mut (*this).anon_1).write(anon_1 { both: b });
        (&raw mut (*this).anon_3).write(anon_3 { p: 1, q: 4 });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub union anon_4 {
    pub a: i32,
    pub f: f32,
}
impl Default for anon_4 {
    fn default() -> Self {
        unsafe { anon_4 { a: 5 } }
    }
}
impl anon_4 {
    pub unsafe fn construct_1(this: *mut Self) {
        this.write(anon_4 { a: 5 });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct C {
    pub anon_4: anon_4,
    pub z: i32,
}
impl C {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).anon_4).write(anon_4 { a: 5 });
        (&raw mut (*this).z).write(0_i32);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub union anon_5 {
    pub a: i32,
    pub f: f32,
}
impl Default for anon_5 {
    fn default() -> Self {
        unsafe { anon_5 { a: 6 } }
    }
}
impl anon_5 {
    pub unsafe fn construct_1(this: *mut Self) {
        this.write(anon_5 { a: 6 });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct D {
    pub anon_5: anon_5,
}
impl D {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).anon_5).write(anon_5 { a: 6 });
    }
    pub unsafe fn constructor_2(this: *mut Self, mut f: f32) {
        (&raw mut (*this).anon_5).write(anon_5 { f: f });
    }
}
pub type anon_6 = u32;
pub const anon_6_I: anon_6 = 0;
pub const anon_6_T: anon_6 = 1;
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
pub union anon_7 {
    pub i: i32,
    pub t: ::std::mem::ManuallyDrop<Vec<libc::c_char>>,
}
impl Default for anon_7 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct S {
    pub k: anon_6,
    pub anon_7: anon_7,
}
impl S {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).k).write(anon_6_I);
        (&raw mut (*this).anon_7).write(anon_7 { i: v });
    }
    pub unsafe fn constructor_2(this: *mut Self, v: ParameterObject<Vec<libc::c_char>>) {
        let v = (v.as_ptr() as *mut Vec<libc::c_char>);
        (&raw mut (*this).k).write(anon_6_T);
        (&raw mut (*this).anon_7).write(anon_7 {
            t: ::std::mem::ManuallyDrop::new(std::mem::replace((&mut (*v)), vec![0])),
        });
    }
    pub unsafe fn constructor_3(this: *mut Self, o: LvalueRef<Const<S>>) {
        let o = (o.as_ptr() as *const S);
        (&raw mut (*this).k).write((*o).k);
        (&raw mut (*this).anon_7).write(<anon_7>::default());
        if (((*this).k as i32) == (anon_6_T as i32)) {
            {
                let __p: *mut Vec<libc::c_char> = ((&mut (*(&raw const (*this).anon_7.t)
                    .cast_mut()
                    .cast::<Vec<libc::c_char>>())
                    as *mut Vec<libc::c_char>)
                    as *mut ::libc::c_void)
                    .cast();
                (__p).write(
                    (*(&raw const (*o).anon_7.t)
                        .cast_mut()
                        .cast::<Vec<libc::c_char>>())
                    .clone(),
                );
                __p
            };
        } else {
            (*this).anon_7.i = (*o).anon_7.i;
        }
    }
}
impl Destructible for S {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut S);
        if (((*this).k as i32) == (anon_6_T as i32)) {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                &mut (*(&raw const (*this).anon_7.t)
                    .cast_mut()
                    .cast::<Vec<libc::c_char>>()),
            ));
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_7));
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(a, A::constructor_1(3));
    object!(b, A::constructor_2(2.5_f64));
    object!(c, A::constructor_3(c"str".as_ptr()));
    {
        {
            {
                {
                    (*libcc2rs::cout_unsafe()).put((a.anon_0.i));
                };
                {
                    (*libcc2rs::cout_unsafe()).put((b.anon_0.d));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_str(
                    ::std::ffi::CStr::from_ptr((c.anon_0.s) as *const libc::c_char).to_bytes(),
                );
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    object!(d, B::constructor_1());
    {
        {
            {
                {
                    {
                        (*libcc2rs::cout_unsafe()).put((d.anon_1.anon_2.x));
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put((d.anon_1.anon_2.y));
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put((d.anon_3.p));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put((d.anon_3.q));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    object!(e, B::constructor_2(7_i64));
    {
        {
            {
                {
                    (*libcc2rs::cout_unsafe()).put((e.anon_1.both));
                };
                {
                    (*libcc2rs::cout_unsafe()).put((e.anon_3.p));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put((e.anon_3.q));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    let mut f: C = C {
        anon_4: <anon_4>::default(),
        z: 0_i32,
    };
    object!(g, D::constructor_1());
    object!(h, D::constructor_2(1.5_f32));
    {
        {
            {
                {
                    (*libcc2rs::cout_unsafe()).put((f.anon_4.a));
                };
                {
                    (*libcc2rs::cout_unsafe()).put((g.anon_5.a));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put((h.anon_5.f));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    object!(s, S::constructor_1(4));
    object!(t, (S), |t| {
        temporary!(__tmp_0: Vec<libc::c_char> = ZeroInitialization::zero_init());
        S::constructor_2(
            t,
            ParameterObject::bind(temporary!(
                __tmp_0 = std::slice::from_raw_parts(
                    (c"text".as_ptr()),
                    (0..)
                        .take_while(|&i| *(c"text".as_ptr()).add(i) != 0)
                        .count()
                        + 1
                )
                .to_vec()
            )),
        )
    });
    object!(u, S::constructor_3(LvalueRef::bind(&t)));
    {
        {
            {
                {
                    (*libcc2rs::cout_unsafe()).put((s.anon_7.i));
                };
                {
                    (*libcc2rs::cout_unsafe()).put_str(&string_bytes(
                        (&(*(&raw const t.anon_7.t)
                            .cast_mut()
                            .cast::<Vec<libc::c_char>>())),
                    ));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_str(&string_bytes(
                    (&(*(&raw const u.anon_7.t)
                        .cast_mut()
                        .cast::<Vec<libc::c_char>>())),
                ));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
