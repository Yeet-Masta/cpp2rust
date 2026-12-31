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
pub struct A {
    pub c: usize,
    pub d: usize,
    pub e: [usize; 2],
}
impl A {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for A {
    fn default() -> Self {
        unsafe {
            A {
                c: (3_u64 as usize),
                d: (4_u64 as usize),
                e: [(1_u64 as usize), (2_u64 as usize)],
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct G {
    pub a: usize,
    pub b: u64,
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: A = <A>::default();
    let mut g: G = G {
        a: (7_u64 as usize),
        b: (8_usize as u64),
    };
    let mut p: *mut usize = (Box::leak(Box::new((5_u64 as usize))) as *mut usize);
    let mut z: usize = (6_u64 as usize);
    let mut l: FnPtr<fn() -> usize> = lambda!(
        {
            let q: usize = (9_u64 as usize);
        },
        || -> usize {
            return q;
        }
    );
    libc::printf(
        c"%zu %zu %zu %zu %zu %lu %zu %zu\n".as_ptr() as *const libc::c_char,
        (a.c),
        (a.d),
        (a.e[(1) as usize]),
        (*p),
        (g.a),
        (g.b),
        (z),
        (l.call()),
    );
    {
        let __p = p;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
