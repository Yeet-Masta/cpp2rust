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
pub unsafe fn f_0(it: LvalueRef<*mut i32>, mut n: isize, mut b: *mut i32) -> isize {
    let it = (it.as_ptr() as *mut *mut i32);
    let d: i64 = ((b as usize).wrapping_sub((*it) as usize).cast_signed()
        / ::std::mem::size_of::<i32>().cast_signed()) as i64;
    if if ((d) > (0_i64)) {
        ((n) >= (d as isize))
    } else {
        ((n) <= (d as isize))
    } {
        return (((n as i64) - (d)) as isize);
    }
    return n;
}
pub unsafe fn g_1(mut a: *mut i32, mut b: *mut i32, mut n: i64, mut m: isize) -> i64 {
    let mut d: i64 = ((b as usize).wrapping_sub(a as usize).cast_signed()
        / ::std::mem::size_of::<i32>().cast_signed()) as i64;
    let e: i64 = ((b as usize).wrapping_sub(a as usize).cast_signed()
        / ::std::mem::size_of::<i32>().cast_signed()) as i64;
    let mut k: isize = (((b as usize).wrapping_sub(a as usize).cast_signed()
        / ::std::mem::size_of::<i32>().cast_signed()) as i64 as isize);
    return (((((((((n) >= (d)) as i32) + ((((m) >= (d as isize)) as i32) * (2)))
        + ((((m) >= (e as isize)) as i32) * (4)))
        + ((((k) <= (n as isize)) as i32) * (8)))
        + ((((d as isize) == (k)) as i32) * (16)))
        + ((((d) == (e)) as i32) * (32))) as i64);
}
pub unsafe fn test_df_2() {
    let mut a: [i32; 5] = [0_i32; 5];
    let mut p: *mut i32 = a.as_mut_ptr();
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (f_0(
            LvalueRef::bind(&mut p),
            6_isize,
            a.as_mut_ptr().offset((5) as isize),
        ) as i32),
        (({
            let _a: *mut i32 = a.as_mut_ptr();
            let _b: *mut i32 = a.as_mut_ptr().offset((3) as isize);
            g_1(_a, _b, 2_i64, 5_isize)
        }) as i32),
    );
}
pub unsafe fn test_df2_3() {
    let mut a: [i32; 5] = [0_i32; 5];
    let mut p: *mut i32 = a.as_mut_ptr();
    let mut q: *mut i32 = a.as_mut_ptr().offset((3) as isize);
    let mut d: i64 = ((q as usize).wrapping_sub(p as usize).cast_signed()
        / ::std::mem::size_of::<i32>().cast_signed()) as i64;
    let mut m: isize = 5_isize;
    let mut l: i64 = 5_i64;
    let mut b1: bool = ((m) >= (d as isize));
    let mut b2: bool = ((d as isize) >= (m));
    let mut b3: bool = ((d) >= (l));
    let mut b4: bool = ((m) >= (l as isize));
    let mut z: usize = ::std::mem::size_of::<i32>();
    let mut s: usize = 3_usize;
    let mut u: u64 = 4_u64;
    let mut b5: bool = ((s) < (z));
    let mut b6: bool = ((z) < (u as usize));
    let mut b7: bool = ((z) < (s));
    libc::printf(
        c"%d%d%d%d%d%d%d\n".as_ptr() as *const libc::c_char,
        (b1 as i32),
        (b2 as i32),
        (b3 as i32),
        (b4 as i32),
        (b5 as i32),
        (b6 as i32),
        (b7 as i32),
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_df_2();
    test_df2_3();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
