#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut s: [libc::c_char; 13] = std::mem::transmute(*b"usr/lib/x.so\0");
    (*libc::strchr(((s.as_mut_ptr()).cast_const()), ('/' as i32))) = ((':' as i32) as libc::c_char);
    (*libc::strrchr(((s.as_mut_ptr()).cast_const()), ('/' as i32))) =
        ((';' as i32) as libc::c_char);
    libc::printf(
        (c"%s %s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (s.as_mut_ptr()),
        (libcc2rs::unsafe_cstring::gnu_basename(
            ((c"usr/lib/y.so".as_ptr().cast_mut()).cast_const()),
        )),
    );
    libc::printf(
        (c"%s %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libcc2rs::unsafe_cstring::gnu_basename(((c"plain".as_ptr().cast_mut()).cast_const()))),
        (((libc::strchr(((s.as_mut_ptr()).cast_const()), ('q' as i32))).is_null()) as i32),
    );
    (*(rawmemchr_foreign((s.as_mut_ptr() as *const ::libc::c_void), ('x' as i32))
        as *mut libc::c_char)) = (('X' as i32) as libc::c_char);
    libc::puts(((s.as_mut_ptr()).cast_const()));
    0
}
::libcc2rs::foreign_function_unsafe!(rawmemchr_foreign = rawmemchr(a0: *const ::libc::c_void , a1: i32 , ) -> *mut ::libc::c_void );
pub unsafe fn __cpp2rust_init_globals() {}
