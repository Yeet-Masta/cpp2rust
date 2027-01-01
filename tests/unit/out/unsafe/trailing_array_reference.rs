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
pub struct Un {
    pub len: i32,
    pub items: [i32; 1],
}
impl Un {
    pub unsafe fn at_1(this: LvalueRef<Const<Self>>, mut i: u32) -> LvalueRef<Const<i32>> {
        let this = this.as_ptr() as *const Un;
        return LvalueRef::bind((*this).items.as_ptr().add((i) as usize));
    }
    pub unsafe fn at_2(this: LvalueRef<Self>, mut i: u32) -> LvalueRef<i32> {
        let this = this.as_ptr() as *mut Un;
        return LvalueRef::bind((*this).items.as_mut_ptr().add((i) as usize));
    }
}
pub unsafe fn twice_0(x: LvalueRef<Const<i32>>) -> i32 {
    let x = x.as_ptr() as *const i32;
    return (2) * (*x);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Big {
    pub u: Un,
    pub more: [i32; 3],
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut u: *mut Un = (c_malloc(
        (::std::mem::size_of::<Un>() as usize)
            .wrapping_add((3_usize).wrapping_mul(::std::mem::size_of::<i32>() as usize) as usize),
    )) as *mut Un;
    (*u).len = 4;
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (4) {
            'for_body: {
                (*((Un::at_2(LvalueRef::bind(&raw mut (*u)), i as u32)).as_ptr() as *mut i32)) =
                    (10) * (i);
            }
            i.postfix_inc();
        }
    }
    let mut c: *const Un = (u).cast_const();
    let mut s: i32 = 0;
    {
        let mut i: i32 = 0;
        'loop_: while (i) < ((*c).len) {
            'for_body: {
                let r: *const i32 = (*c).items.as_ptr().add((i) as usize);
                s += ((*r) + (twice_0(LvalueRef::bind((*c).items.as_ptr().add((i) as usize)))))
                    + (*((Un::at_1(LvalueRef::bind(&raw const (*c)), i as u32)).as_ptr()
                        as *const i32));
            }
            i.postfix_inc();
        }
    }
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, s);
    c_free(u as *mut ::libc::c_void);
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
