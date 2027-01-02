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
pub union U {
    pub b: [u8; 4],
    pub u: u32,
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut u: U = <U>::default();
    u.u = 16909060_u32;
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        u.b[0_usize] as i32,
        u.b[3_usize] as i32,
    );
    u.b[1_usize] = 9_u8;
    libc::printf(c"%x\n".as_ptr() as *const libc::c_char, u.u);
    let mut x: u32 = 5_u32;
    let mut a: *mut [u8; 4] = (&mut x as *mut u32) as *mut [u8; 4];
    (&mut (*a))[1_usize] = 1_u8;
    libc::printf(c"%u %zu\n".as_ptr() as *const libc::c_char, x, 4 as usize);
    0
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct I {
    __empty: EmptyObject,
}
impl I {
    pub unsafe fn constructor_1(this: *mut Self) {
        let mut z: [i32; 6] = [1, 2, 3, 4, 5, 6];
        let mut p: *mut [[i32; 3]; 2] = z.as_mut_ptr() as *mut [[i32; 3]; 2];
        (&mut (*p))[1_usize][0_usize].postfix_inc();
        object!(c, [[i32; 3]; 2], |c| Constructor::construct(
            c,
            ((&raw const *(p)).bind_lvalue_const(),)
        ));
        libc::printf(
            c"%d %d\n".as_ptr() as *const libc::c_char,
            z[(3) as usize],
            c[1_usize][1_usize],
        );
        let mut q: *mut [[i32; 3]; 2] = z.as_mut_ptr() as *mut [[i32; 3]; 2];
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            (*q)[(1) as usize][(2) as usize],
        );
    }
}
pub static mut gi_0: std::cell::LazyCell<I> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: I = ZeroInitialization::zero_init();
        I::constructor_1(&raw mut __v);
        __v
    }
});
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const gi_0);
}
