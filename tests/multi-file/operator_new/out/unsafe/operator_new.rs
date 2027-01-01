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
pub struct Point {
    pub x: i32,
    pub y: i32,
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut p: *mut Point = {
        let __m = operator_new_1(8_usize);
        let __p = (__m as *mut Point);
        (__p).write(Point { x: 1, y: 2 });
        __p
    };
    let mut a: *mut i32 = {
        let __n = (3_usize) as usize;
        let __m = operator_new_1((__n * 4));
        let __first = (__m as *mut i32);
        {
            let __p = __first.clone().offset(0 as isize);
            (__p).write(4);
        }
        {
            let __p = __first.clone().offset(1 as isize);
            (__p).write(5);
        }
        {
            let __p = __first.clone().offset(2 as isize);
            (__p).write(6);
        }
        for __i in 3..__n {
            let __p = __first.clone().offset(__i as isize);
            (__p).write(0_i32);
        }
        (__m as *mut i32)
    };
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        ((*p).y),
        (*a.offset((2) as isize)),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut allocations_0)),
    );
    let mut memory: *mut ::libc::c_void = operator_new_1(8_usize);
    let mut function: Option<unsafe fn(usize) -> *mut ::libc::c_void> =
        Some(operator_new_1 as unsafe fn(usize) -> *mut ::libc::c_void);
    let mut other: *mut ::libc::c_void = (function).unwrap()(8_usize);
    let mut array: *mut ::libc::c_void = operator_new_1(16_usize);
    operator_delete_2(array);
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (*std::cell::LazyCell::force_mut(&mut *&raw mut allocations_0)),
    );
    operator_delete_2(memory);
    operator_delete_2(other);
    {
        let __p = p;
        if !__p.is_null() {
            operator_delete_2((__p as *mut ::libc::c_void));
        }
    };
    {
        let __p = a;
        if !__p.is_null() {
            let __m = (__p as *mut ::libc::c_void);
            operator_delete_2(__m);
        }
    };
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (*std::cell::LazyCell::force_mut(&mut *&raw mut allocations_0)),
    );
    0
}
pub static mut allocations_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn operator_new_1(mut size: usize) -> *mut ::libc::c_void {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut allocations_0)).prefix_inc();
    return c_malloc((size));
}
pub unsafe fn operator_delete_2(mut ptr: *mut ::libc::c_void) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut allocations_0)).prefix_dec();
    c_free((ptr));
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const allocations_0);
}
