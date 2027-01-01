#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn present_2(mut x: i32) -> i32 {
    return ((x) + (1));
}
pub static mut present_var_3: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 4 });
pub unsafe fn call_4(mut f: Option<unsafe fn(i32) -> i32>, mut x: i32) -> i32 {
    return if !(f).is_none() {
        (f).unwrap()(x)
    } else {
        -1_i32
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    {
        libc::printf((c"no missing\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char);
    }
    {}
    {
        libc::printf((c"no missing2\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char);
    }
    {
        libc::printf((c"no var\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char);
    }
    {
        libc::printf((c"no arr\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char);
    }
    if ((Some(present_2 as unsafe fn(i32) -> i32)) != (None)) {
        libc::printf(
            (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (present_2(1)),
        );
    }
    if (!((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut present_var_3)) as *mut i32)
        .is_null()))
    {
        libc::printf(
            (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (*std::cell::LazyCell::force_mut(&mut *&raw mut present_var_3)),
        );
    }
    {
        libc::puts(((c"puts".as_ptr().cast_mut()).cast_const()));
    }
    {
        libc::printf((c"no pragma\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char);
    }
    let mut f: Option<unsafe fn(i32) -> i32> = (None as Option<unsafe fn(i32) -> i32>);
    libc::printf(
        (c"%d %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((f).is_none()) as i32),
        (call_4((None as Option<unsafe fn(i32) -> i32>), 3)),
        (call_4(Some(present_2 as unsafe fn(i32) -> i32), 3)),
    );
    f = if !(None as Option<unsafe fn(i32) -> i32>).is_none() {
        (None as Option<unsafe fn(i32) -> i32>)
    } else {
        Some(present_2 as unsafe fn(i32) -> i32)
    };
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((f).unwrap()(5)),
    );
    return if (((None as Option<unsafe fn(*const libc::c_char) -> *mut ::libc::c_void>) == (None))
        && (!((f).is_none())))
    {
        0
    } else {
        1
    };
}
pub unsafe fn puts_pointer_5(mut arg0: *const libc::c_char) -> i32 {
    return libc::puts((arg0));
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const present_var_3);
}
