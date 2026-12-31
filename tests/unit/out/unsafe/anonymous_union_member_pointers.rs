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
pub struct anon_1 {
    pub lo: i16,
    pub hi: i16,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union anon_0 {
    pub i: i32,
    pub f: f32,
    pub s: anon_1,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct V {
    pub k: i32,
    pub anon_0: anon_0,
    pub name: Vec<libc::c_char>,
}
impl V {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<V>) {
        let _a0 = (_a0.as_ptr() as *mut V);
        (&raw mut (*this).k).write((*_a0).k);
        (&raw mut (*this).anon_0).write((*_a0).anon_0);
        (&raw mut (*this).name).write(std::mem::replace((&mut (*_a0).name), vec![0]));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).k).write(0_i32);
        (&raw mut (*this).anon_0).write(<anon_0>::default());
        (&raw mut (*this).name).write(vec![0]);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct D {
    pub __base: V,
    pub z: i32,
}
impl Upcast<V> for D {
    unsafe fn upcast(__p: *mut D) -> *mut V {
        (base_ptr!(__p, __base) as *mut V)
    }
}
impl Downcast<D> for V {
    unsafe fn downcast(__p: *mut V) -> *mut D {
        (derived_ptr!(__p, D, __base) as *mut D)
    }
}
impl D {
    pub unsafe fn constructor_1(this: *mut Self) {
        V::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).z).write(0_i32);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<D>) {
        let _a0 = (_a0.as_ptr() as *mut D);
        V::constructor_3(&raw mut (*this).__base, RvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).z).write((*_a0).z);
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut v: [V; 2] = ZeroInitialization::zero_init();
    for __tmp_0 in 0..2 {
        V::constructor_1(&raw mut (*&raw mut v)[__tmp_0]);
    }
    let _dtor_v = DestroyGuard::new(&raw mut v);
    v[(1) as usize].k = 7;
    {
        let mut __s =
            ::std::slice::from_raw_parts((c"nm".as_ptr()), libc::strlen((c"nm".as_ptr()))).to_vec();
        __s.push(0);
        (v[(1) as usize].name) = __s;
    };
    v[(1) as usize].anon_0.i = 65538;
    let mut p: DataMemberPointer =
        DataMemberPointer::from_offset(::std::mem::offset_of!(V, anon_0) as isize);
    let mut q: DataMemberPointer =
        DataMemberPointer::from_offset(::std::mem::offset_of!(V, anon_0) as isize);
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (*(&mut v[(1) as usize] as *mut V)
            .wrapping_byte_offset((p).offset())
            .cast::<i32>()),
    );
    (*(&mut v[(1) as usize] as *mut V)
        .wrapping_byte_offset((q).offset())
        .cast::<f32>()) = 1.5_f32;
    libc::printf(
        c"%g %d %s\n".as_ptr() as *const libc::c_char,
        (v[(1) as usize].anon_0.f as f64),
        (v[(1) as usize].k),
        ((v[(1) as usize].name).as_ptr()),
    );
    object!(d, D::constructor_1());
    d.__base.anon_0.i = 5;
    let mut r: DataMemberPointer = (p).convert(((::std::mem::offset_of!(D, __base)) as isize));
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (*(&mut d as *mut D)
            .wrapping_byte_offset((r).offset())
            .cast::<i32>()),
    );
    let mut vp: *mut V = v.as_mut_ptr().offset((1) as isize);
    (*(vp).wrapping_byte_offset((p).offset()).cast::<i32>()) = 9;
    libc::printf(
        c"%d %s\n".as_ptr() as *const libc::c_char,
        (v[(1) as usize].anon_0.i),
        ((v[(1) as usize].name).as_ptr()),
    );
    let mut n: DataMemberPointer =
        DataMemberPointer::from_offset(::std::mem::offset_of!(V, name) as isize);
    {
        let __s =
            ::std::slice::from_raw_parts((c"x".as_ptr()), libc::strlen((c"x".as_ptr()))).to_vec();
        (*(vp)
            .wrapping_byte_offset((n).offset())
            .cast::<Vec<libc::c_char>>())
        .append_chars(&__s);
    };
    libc::printf(
        c"%s\n".as_ptr() as *const libc::c_char,
        ((v[(1) as usize].name).as_ptr()),
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
