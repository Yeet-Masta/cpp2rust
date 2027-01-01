#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn operator_delete_0(mut p: *mut ::libc::c_void) {
    libc::printf(c"delete\n".as_ptr() as *const libc::c_char);
    c_free(p);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct S {
    pub a: i32,
}
impl S {
    pub unsafe fn operator_new(mut n: u64) -> *mut ::libc::c_void {
        return c_malloc(n as usize);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for S {
    fn default() -> Self {
        unsafe { S { a: 3 } }
    }
}
pub unsafe fn move_1(mut a: i32) -> i32 {
    return (a) + (1);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct string {
    pub s: i32,
}
pub fn main() {
    let mut args: Vec<Vec<u8>> = std::env::args()
        .map(|arg| arg.as_bytes().to_vec())
        .collect();
    args.iter_mut().for_each(|v| v.push(0));
    let mut argv: Vec<*mut libc::c_char> = args
        .iter()
        .map(|arg| arg.as_ptr() as *mut libc::c_char)
        .collect();
    argv.push(::std::ptr::null_mut());
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0(
            (argv.len() - 1) as i32,
            argv.as_mut_ptr(),
            *libcc2rs::environ_unsafe(),
        ) as i32)
    }
}
unsafe fn main_0(
    mut argc: i32,
    mut argv: *mut *mut libc::c_char,
    mut envp: *mut *mut libc::c_char,
) -> i32 {
    let mut p: *mut i32 = {
        let __m = c_malloc((4_usize) as usize);
        let __p = __m as *mut i32;
        (__p).write(4);
        __p
    };
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        *p,
        (!((envp).is_null())) as i32,
    );
    {
        let __p = p;
        if !__p.is_null() {
            operator_delete_0(__p as *mut ::libc::c_void);
        }
    };
    let mut s: *mut S = {
        let __m = S::operator_new((4_usize) as u64);
        let __p = __m as *mut S;
        (__p).write(<S>::default());
        __p
    };
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (*s).a,
        move_1(1),
    );
    {
        let __p = s;
        if !__p.is_null() {
            operator_delete_0(__p as *mut ::libc::c_void);
        }
    };
    let mut q: *mut ::libc::c_void = c_malloc(8_usize);
    operator_delete_0(q);
    let mut t: string = string { s: 5 };
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        t.s,
        false as i32,
        true as i32,
    );
    let mut b: bool = true;
    if !(b) {
        std::process::abort();
    }
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
