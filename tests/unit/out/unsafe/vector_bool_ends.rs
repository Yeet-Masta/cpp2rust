#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut in_place_index_0: std::cell::LazyCell<std_in_place_index_t_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_0_>::default() });
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(x, CxxVector<bool>, |x| Constructor::construct(
        x,
        (3_usize,)
    ));
    {
        temporary!(__tmp_1: *mut bool = ZeroInitialization::zero_init());
        match (temporary!(__tmp_1 = (x).front()) as *mut *mut bool,) {
            (__tmp_0,) => {
                *(*__tmp_0) = true;
                *__tmp_0
            }
        }
    };
    {
        temporary!(__tmp_3: *mut bool = ZeroInitialization::zero_init());
        match (temporary!(__tmp_3 = (x).back()) as *mut *mut bool,) {
            (__tmp_2,) => {
                *(*__tmp_2) = true;
                *__tmp_2
            }
        }
    };
    let mut r: *mut bool = (x).back();
    let mut q: *mut bool = (x).front();
    {
        *(q) = false;
        q
    };
    let c: *const CxxVector<bool> = &x;
    libc::printf(
        c"%d%d%d %d %d %d\n".as_ptr() as *const libc::c_char,
        (*((x).element(0_usize))) as i32,
        (*((x).element(1_usize))) as i32,
        (*((x).element(2_usize))) as i32,
        if *(*c).front() { 1 } else { 0 },
        if *(*c).back() { 1 } else { 0 },
        if *(r) { 1 } else { 0 },
    );
    if *((x).back()) {
        libc::puts(c"yes".as_ptr());
    }
    let mut b: bool = *((x).front());
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        ((b) || (!(*((x).back())))) as i32,
    );
    0
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_index_0);
}
