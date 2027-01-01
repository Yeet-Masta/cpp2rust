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
pub struct Key {
    pub cur: i32,
    pub next: i32,
    pub lock: bool,
}
impl Key {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).cur).write(0_i32);
        (&raw mut (*this).next).write(0_i32);
        (&raw mut (*this).lock).write(false);
        (*this).cur = {
            (*this).next = -1_i32;
            (*this).next
        };
        (*this).lock = false;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Buf {
    pub p: *mut f32,
    pub n: i32,
}
impl Buf {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).p).write(std::ptr::null_mut());
        (&raw mut (*this).n).write(0_i32);
        (*this).p = std::ptr::null_mut();
        (*this).n = 0;
    }
}
impl Destructible for Buf {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Buf);
        c_free(((*this).p as *mut ::libc::c_void));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
pub struct Ctx {
    pub a: i32,
    pub keys: [Key; 5],
    pub grid: [[Key; 3]; 2],
    pub bufs: [Buf; 2],
    pub plain: [i32; 3],
}
impl Ctx {
    pub unsafe fn constructor_1(this: *mut Self, mut x: i32) {
        (&raw mut (*this).a).write(x);
        for __tmp_0 in 0..5 {
            Key::constructor_1(&raw mut (*&raw mut (*this).keys)[__tmp_0]);
        }
        for __tmp_1 in 0..2 {
            for __tmp_2 in 0..3 {
                Key::constructor_1(&raw mut (*&raw mut (*&raw mut (*this).grid)[__tmp_1])[__tmp_2]);
            }
        }
        for __tmp_3 in 0..2 {
            Buf::constructor_1(&raw mut (*&raw mut (*this).bufs)[__tmp_3]);
        }
        (&raw mut (*this).plain).write([0_i32; 3]);
        (*this).plain[(0) as usize] = 1;
        (*this).plain[(1) as usize] = {
            (*this).plain[(2) as usize] = 2;
            (*this).plain[(2) as usize]
        };
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut c: *mut Ctx = {
        let __p: *mut Ctx = (c_malloc((::std::mem::size_of::<Ctx>()))).cast();
        Ctx::constructor_1(__p, 3);
        __p
    };
    libc::printf(
        c"%d %d %d %d\n".as_ptr() as *const libc::c_char,
        ((*c).a),
        ((*c).keys[(4) as usize].cur),
        ((*c).grid[(1) as usize][(2) as usize].next),
        ((*c).bufs[(1) as usize].n),
    );
    (*c).keys[(2) as usize].cur = 9;
    let mut k: *mut Key = (&mut (*c).keys[(1) as usize] as *mut Key);
    k.prefix_inc();
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, ((*k).cur));
    (*c).bufs[(0) as usize].p = ((c_malloc((8_usize))) as *mut f32);
    (*(*c).bufs[(0) as usize].p.offset((1) as isize)) = 2.5_f32;
    libc::printf(
        c"%g\n".as_ptr() as *const libc::c_char,
        ((*(*c).bufs[(0) as usize].p.offset((1) as isize)) as f64),
    );
    let mut d: Ctx = (*c).clone();
    let _dtor_d = DestroyGuard::new(&raw mut d);
    d.bufs[(0) as usize].p = std::ptr::null_mut();
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (d.keys[(2) as usize].cur),
    );
    Destructible::destroy(ReferenceBinding::bind_lvalue(c));
    c_free((c as *mut ::libc::c_void));
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
