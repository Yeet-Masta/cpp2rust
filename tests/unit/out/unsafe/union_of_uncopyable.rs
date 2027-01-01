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
#[derive(
    TypeTraits,
    Copy,
    Clone,
    CppRecord,
    TriviallyDefaultConstructible,
    Destructible,
    TriviallyDestructible,
)]
pub struct Tail {
    pub n: u16,
    pub a: [u8; 1],
}
impl Tail {
    pub unsafe fn get(this: LvalueRef<Const<Self>>, mut i: i32) -> i32 {
        let this = this.as_ptr() as *const Tail;
        return (*(*this).a.as_ptr().add((i) as usize)) as i32;
    }
}
#[repr(C)]
#[derive(
    TypeTraits,
    Copy,
    Clone,
    CppRecord,
    TriviallyDefaultConstructible,
    Destructible,
    TriviallyDestructible,
)]
pub struct F0 {
    pub format: u16,
    pub t: Tail,
}
impl F0 {
    pub unsafe fn sum(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const F0;
        return (Tail::get(LvalueRef::bind(&raw const (*this).t), 0)) + ((*this).t.n as i32);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct F2 {
    pub format: u16,
    pub v: [u16; 3],
}
#[repr(C)]
#[derive(TypeTraits, Copy, Clone, VaArg, CppRecord, Trivial)]
pub union anon_0 {
    pub format: u16,
    pub f0: F0,
    pub f2: F2,
}
#[repr(C)]
#[derive(
    TypeTraits,
    Copy,
    Clone,
    CppRecord,
    TriviallyDefaultConstructible,
    Destructible,
    TriviallyDestructible,
)]
pub struct Look {
    pub u: anon_0,
}
impl Look {
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const Look;
        'switch: {
            match { (*this).u.format as i32 } {
                __v if __v == 0 => {
                    return F0::sum(LvalueRef::bind(&raw const (*this).u.f0));
                }
                __v if __v == 2 => {
                    return (*this).u.f2.v[(1) as usize] as i32;
                }
                _ => {
                    return -1_i32;
                }
            }
        };
        panic!("ub: non-void function does not return a value")
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: libcc2rs::Aligned<[u8; 8], libcc2rs::Align4> =
        libcc2rs::Aligned::new([0_u8, 0_u8, 5_u8, 0_u8, 7_u8, 0_u8, 0_u8, 0_u8]);
    let mut b: libcc2rs::Aligned<[u8; 8], libcc2rs::Align4> =
        libcc2rs::Aligned::new([2_u8, 0_u8, 1_u8, 0_u8, 9_u8, 0_u8, 3_u8, 0_u8]);
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        Look::get(LvalueRef::bind(
            &raw const (*(a.value.as_mut_ptr() as *const Look)),
        )),
        Look::get(LvalueRef::bind(
            &raw const (*(b.value.as_mut_ptr() as *const Look)),
        )),
    );
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
