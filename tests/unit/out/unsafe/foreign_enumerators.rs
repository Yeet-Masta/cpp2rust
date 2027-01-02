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
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct A {
    pub key: i32,
}
impl A {
    pub unsafe fn constructor_1(this: *mut Self, mut i: i32) {
        (&raw mut (*this).key).write(i);
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut obj: std_numeric_limits_A_ = <std_numeric_limits_A_>::default();
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        (*std::cell::LazyCell::force_mut(&mut *&raw mut is_specialized_0)) as i32,
        *std::cell::LazyCell::force_mut(&mut *&raw mut has_denorm_1),
        *std::cell::LazyCell::force_mut(&mut *&raw mut round_style_2),
    );
    let mut q: *const i32 =
        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut has_denorm_1)) as *const i32;
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        *q,
        std_numeric_limits_A_::max().key,
    );
    0
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_numeric_limits_A_ {
    pub __base: EmptyBase<std___numeric_limits_base>,
    __empty: EmptyObject,
}
impl std_numeric_limits_A_ {
    pub unsafe fn max() -> A {
        return {
            let mut __v: A = ZeroInitialization::zero_init();
            A::constructor_1(&raw mut __v, 0);
            __v
        };
    }
}
pub static mut is_specialized_0: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut digits_3: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut digits10_4: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut max_digits10_5: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut is_signed_6: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut is_integer_7: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut is_exact_8: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut radix_9: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut min_exponent_10: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut min_exponent10_11: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut max_exponent_12: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut max_exponent10_13: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut has_infinity_14: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut has_quiet_NaN_15: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut has_signaling_NaN_16: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut has_denorm_1: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut has_denorm_loss_17: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut is_iec559_18: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut is_bounded_19: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut is_modulo_20: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut traps_21: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { false });
pub static mut tinyness_before_22: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut round_style_2: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___numeric_limits_base {
    __empty: EmptyObject,
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const is_specialized_0);
    std::cell::LazyCell::force(&*&raw const digits_3);
    std::cell::LazyCell::force(&*&raw const digits10_4);
    std::cell::LazyCell::force(&*&raw const max_digits10_5);
    std::cell::LazyCell::force(&*&raw const is_signed_6);
    std::cell::LazyCell::force(&*&raw const is_integer_7);
    std::cell::LazyCell::force(&*&raw const is_exact_8);
    std::cell::LazyCell::force(&*&raw const radix_9);
    std::cell::LazyCell::force(&*&raw const min_exponent_10);
    std::cell::LazyCell::force(&*&raw const min_exponent10_11);
    std::cell::LazyCell::force(&*&raw const max_exponent_12);
    std::cell::LazyCell::force(&*&raw const max_exponent10_13);
    std::cell::LazyCell::force(&*&raw const has_infinity_14);
    std::cell::LazyCell::force(&*&raw const has_quiet_NaN_15);
    std::cell::LazyCell::force(&*&raw const has_signaling_NaN_16);
    std::cell::LazyCell::force(&*&raw const has_denorm_1);
    std::cell::LazyCell::force(&*&raw const has_denorm_loss_17);
    std::cell::LazyCell::force(&*&raw const is_iec559_18);
    std::cell::LazyCell::force(&*&raw const is_bounded_19);
    std::cell::LazyCell::force(&*&raw const is_modulo_20);
    std::cell::LazyCell::force(&*&raw const traps_21);
    std::cell::LazyCell::force(&*&raw const tinyness_before_22);
    std::cell::LazyCell::force(&*&raw const round_style_2);
}
