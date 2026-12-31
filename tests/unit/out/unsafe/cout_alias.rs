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
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut cond: bool = true;
    let mut os1: *mut Stream = if cond {
        (&raw mut (*libcc2rs::cout_unsafe()) as *mut Stream)
    } else {
        (&raw mut (*libcc2rs::cerr_unsafe()) as *mut Stream)
    };
    {
        (*os1).put_str(
            ::std::ffi::CStr::from_ptr((c"hello\n".as_ptr()) as *const libc::c_char).to_bytes(),
        );
    };
    let os2: *mut Stream = if cond {
        (&raw mut (*libcc2rs::cout_unsafe()) as *mut Stream)
    } else {
        (&raw mut (*libcc2rs::cerr_unsafe()) as *mut Stream)
    };
    {
        (*os2).put_str(
            ::std::ffi::CStr::from_ptr((c"hello\n".as_ptr()) as *const libc::c_char).to_bytes(),
        );
    };
    let is: *mut Stream = &mut (*libcc2rs::cin_unsafe());
    assert!((((*is).get()) == (-1_i32)));
    let mut is_ptr: *mut Stream = (&raw mut (*libcc2rs::cin_unsafe()) as *mut Stream);
    assert!((((*is_ptr).get()) == (-1_i32)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
