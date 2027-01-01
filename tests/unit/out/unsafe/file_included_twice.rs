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
pub struct anon_0 {
    pub str4: [libc::c_char; 4],
    pub str5: [libc::c_char; 4],
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union pool_a_t {
    pub st: anon_0,
    pub str: [libc::c_char; 1],
}
impl pool_a_t {
    pub unsafe fn total(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const pool_a_t;
        let mut l: Local_1 = <Local_1>::default();
        return l.n;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Local_1 {
    pub n: i32,
}
impl Local_1 {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Local_1 {
    fn default() -> Self {
        unsafe {
            Local_1 {
                n: (::std::mem::size_of::<anon_0>() as i32),
            }
        }
    }
}
pub static mut pool_a_2: std::cell::LazyCell<pool_a_t> = std::cell::LazyCell::new(|| unsafe {
    pool_a_t {
        st: anon_0 {
            str4: std::mem::transmute(*b"one\0"),
            str5: std::mem::transmute(*b"two\0"),
        },
    }
});
pub unsafe fn pool_a_first_3() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut pool_a_2))
        .st
        .str4[(0) as usize] as i32;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct anon_4 {
    pub str4: [libc::c_char; 6],
    pub str5: [libc::c_char; 5],
    pub str6: [libc::c_char; 6],
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union pool_b_t {
    pub st: anon_4,
    pub str: [libc::c_char; 1],
}
impl pool_b_t {
    pub unsafe fn total(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const pool_b_t;
        let mut l: Local_5 = <Local_5>::default();
        return l.n;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Local_5 {
    pub n: i32,
}
impl Local_5 {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Local_5 {
    fn default() -> Self {
        unsafe {
            Local_5 {
                n: (::std::mem::size_of::<anon_4>() as i32),
            }
        }
    }
}
pub static mut pool_b_6: std::cell::LazyCell<pool_b_t> = std::cell::LazyCell::new(|| unsafe {
    pool_b_t {
        st: anon_4 {
            str4: std::mem::transmute(*b"alpha\0"),
            str5: std::mem::transmute(*b"beta\0"),
            str6: std::mem::transmute(*b"gamma\0"),
        },
    }
});
pub unsafe fn pool_b_first_7() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut pool_b_6))
        .st
        .str4[(0) as usize] as i32;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    libc::printf(
        c"%s %s %s\n".as_ptr() as *const libc::c_char,
        (*std::cell::LazyCell::force_mut(&mut *&raw mut pool_a_2))
            .str
            .as_ptr(),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut pool_b_6))
            .st
            .str5
            .as_ptr(),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut pool_b_6))
            .st
            .str6
            .as_ptr(),
    );
    libc::printf(
        c"%d %d %c %c\n".as_ptr() as *const libc::c_char,
        pool_a_t::total(LvalueRef::bind(
            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut pool_a_2)),
        )),
        pool_b_t::total(LvalueRef::bind(
            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut pool_b_6)),
        )),
        pool_a_first_3(),
        pool_b_first_7(),
    );
    0
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const pool_a_2);
    std::cell::LazyCell::force(&*&raw const pool_b_6);
}
