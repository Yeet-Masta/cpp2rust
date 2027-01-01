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
pub struct Alloc {
    pub take: Option<unsafe fn(usize) -> *mut ::libc::c_void>,
    pub give: Option<unsafe fn(*mut ::libc::c_void)>,
}
pub static mut take_0: std::cell::LazyCell<Option<unsafe fn(usize) -> *mut ::libc::c_void>> =
    std::cell::LazyCell::new(|| unsafe {
        Some(c_malloc as unsafe fn(usize) -> *mut ::libc::c_void)
    });
pub static mut give_2: std::cell::LazyCell<Option<unsafe fn(*mut ::libc::c_void)>> =
    std::cell::LazyCell::new(|| unsafe {
        Some(c_free as unsafe fn(*mut ::libc::c_void)) as Option<unsafe fn(*mut ::libc::c_void)>
    });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct S_int_ {
    __empty: EmptyObject,
}
pub unsafe fn mine_4(mut n: usize) -> *mut ::libc::c_void {
    libc::printf(c"mine %zu\n".as_ptr() as *const libc::c_char, n);
    return c_malloc(n);
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: Alloc = Alloc {
        take: Some(c_malloc as unsafe fn(usize) -> *mut ::libc::c_void),
        give: (Some(c_free as unsafe fn(*mut ::libc::c_void))
            as Option<unsafe fn(*mut ::libc::c_void)>),
    };
    let mut p: *mut i32 = (a.take).unwrap()(8_usize) as *mut i32;
    (*p.offset((1) as isize)) = 4;
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        *p.offset((1) as isize),
    );
    (a.give).unwrap()(p as *mut ::libc::c_void);
    let mut q: *mut i32 =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut take_0)).unwrap()(4_usize) as *mut i32;
    (*q) = 5;
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, *q);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut give_2)).unwrap()(q as *mut ::libc::c_void);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut take_0)) =
        Some(mine_4 as unsafe fn(usize) -> *mut ::libc::c_void);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut give_2)) =
        Some(c_free as unsafe fn(*mut ::libc::c_void)) as Option<unsafe fn(*mut ::libc::c_void)>;
    q = (*std::cell::LazyCell::force_mut(&mut *&raw mut take_0)).unwrap()(4_usize) as *mut i32;
    (*q) = 6;
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, *q);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut give_2)).unwrap()(q as *mut ::libc::c_void);
    (a.take) = Some(c_malloc as unsafe fn(usize) -> *mut ::libc::c_void);
    (a.give) =
        Some(c_free as unsafe fn(*mut ::libc::c_void)) as Option<unsafe fn(*mut ::libc::c_void)>;
    {
        let __callee = a.give;
        let _arg0: *mut ::libc::c_void = (a.take).unwrap()(3_usize);
        __callee.unwrap()(_arg0)
    };
    0
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const take_0);
    std::cell::LazyCell::force(&*&raw const give_2);
}
