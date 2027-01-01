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
    libc::printf(
        c"%d %d %s\n".as_ptr() as *const libc::c_char,
        (hook_2(1)),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut level_0)),
        (name_3()),
    );
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (new_impl_4(4)),
        (*(*std::cell::LazyCell::force_mut(&mut *&raw mut counter_1)).prefix_inc()),
    );
    if !(Some(plugin_5 as unsafe fn(i32) -> i32)).is_none() {
        libc::printf(
            c"plugin %d\n".as_ptr() as *const libc::c_char,
            (plugin_5(1)),
        );
    }
    {
        libc::puts((c"no plugin2".as_ptr()));
    }
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (((fast_6(3)) > (0)) as i32),
    );
    if !(Some(in_b_7 as unsafe fn(i32) -> i32)).is_none() {
        libc::printf(c"late %d\n".as_ptr() as *const libc::c_char, (in_b_7(1)));
    }
    0
}
pub unsafe fn hook_2(mut x: i32) -> i32 {
    return ((x) * (10));
}
pub static mut level_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 7 });
pub unsafe fn name_3() -> *const libc::c_char {
    return c"strong".as_ptr();
}
pub unsafe fn new_impl_4(mut x: i32) -> i32 {
    return ((x) + (1000));
}
pub unsafe fn in_b_7(mut x: i32) -> i32 {
    return ((x) + (5));
}
pub static mut counter_1: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 41 });
pub unsafe fn plugin_5(mut x: i32) -> i32 {
    return ((x) - (1));
}
pub unsafe fn fast_6(mut x: i32) -> i32 {
    if ((::std::arch::is_x86_feature_detected!("avx2")) as bool) {
        return fast_avx2_8(x);
    }
    {
        return x;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn fast_avx2_8(mut x: i32) -> i32 {
    return ((x) + (*std::cell::LazyCell::force_mut(&mut *&raw mut counter_1)));
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const level_0);
    std::cell::LazyCell::force(&*&raw const counter_1);
}
