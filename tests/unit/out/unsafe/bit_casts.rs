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
pub struct P {
    pub a: i16,
    pub b: i16,
}
#[repr(C, align(4))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct F {
    __bits0: [u8; 4],
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union U {
    pub i: i32,
    pub f: f32,
}
pub unsafe fn get_0(p: LvalueRef<Const<P>>) -> i32 {
    let p = p.as_ptr() as *const P;
    return ::std::mem::transmute_copy::<P, i32>(&{ *p });
}
pub static mut half_1: std::cell::LazyCell<f32> =
    std::cell::LazyCell::new(|| unsafe { ::std::mem::transmute_copy::<i32, f32>(&{ 1056964608 }) });
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut f: f32 = 1.5_f32;
    libc::printf(
        c"%x %g\n".as_ptr() as *const libc::c_char,
        (::std::mem::transmute_copy::<f32, u32>(&{ f })),
        (::std::mem::transmute_copy::<u64, f64>(&{ 4611686018427387904_u64 })),
    );
    let mut p: P = ::std::mem::transmute_copy::<i32, P>(&{ 131073 });
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        p.a as i32,
        p.b as i32,
        get_0(LvalueRef::bind(&p)),
    );
    let mut a: [u8; 4] = ::std::mem::transmute_copy::<f32, [u8; 4]>(&{ f });
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        a[3_usize] as i32,
        a[2_usize] as i32,
    );
    let mut b: F = ::std::mem::transmute_copy::<u32, F>(&{ 33_u32 });
    libc::printf(
        c"%u %u %g\n".as_ptr() as *const libc::c_char,
        b.__bits0.bits::<u32>(0, 5) as i32,
        b.__bits0.bits::<u32>(5, 27) as i32,
        (*std::cell::LazyCell::force_mut(&mut *&raw mut half_1)) as f64,
    );
    let mut c: u8 = 1_u8;
    let mut t: bool = ::std::mem::transmute_copy::<u8, bool>(&{ c });
    let mut u: U = ::std::mem::transmute_copy::<f32, U>(&{ f });
    libc::printf(
        c"%d %g\n".as_ptr() as *const libc::c_char,
        t as i32,
        u.f as f64,
    );
    let mut s: *const libc::c_char = c"x".as_ptr();
    let mut n: u64 = ::std::mem::transmute_copy::<*const libc::c_char, u64>(&{ s });
    libc::printf(
        c"%s\n".as_ptr() as *const libc::c_char,
        (::std::mem::transmute_copy::<u64, *const libc::c_char>(&{ n })),
    );
    let mut q: P = p;
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, q.b as i32);
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const half_1);
}
