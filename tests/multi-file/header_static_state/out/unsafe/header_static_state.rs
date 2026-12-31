#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut counter_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn next_1() -> i32 {
    return (*(*std::cell::LazyCell::force_mut(&mut *&raw mut counter_0)).prefix_inc());
}
pub unsafe fn twice_2() -> i32 {
    return ((next_1()) + (next_1()));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Local_3 {
    pub v: i32,
}
impl Local_3 {
    pub unsafe fn bump(this: LvalueRef<Self>) -> i32 {
        let this = (this.as_ptr() as *mut Local_3);
        return (*(*this).v.prefix_inc());
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Local_3 {
    fn default() -> Self {
        unsafe { Local_3 { v: 0 } }
    }
}
pub static mut local_4: std::cell::LazyCell<Local_3> =
    std::cell::LazyCell::new(|| unsafe { <Local_3>::default() });
pub unsafe fn tcount_5() -> i32 {
    return (*(*std::cell::LazyCell::force_mut(&mut *&raw mut n_6)).prefix_inc());
}
static mut n_6: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn shared_7() -> i32 {
    return (*(*std::cell::LazyCell::force_mut(&mut *&raw mut n_8)).prefix_inc());
}
static mut n_8: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut limit_9: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 10 });
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    next_1();
    twice_2();
    shared_7();
    Local_3::bump(LvalueRef::bind(
        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut local_4)),
    ));
    tcount_5();
    let mut b: i32 = b_run_10();
    libc::printf(
        c"%d %d %d %d %d %d %d\n".as_ptr() as *const libc::c_char,
        (next_1()),
        (twice_2()),
        (b),
        (shared_7()),
        (Local_3::bump(LvalueRef::bind(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut local_4)),
        ))),
        (tcount_5()),
        (((&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut limit_9)) as *const i32)
            == (b_limit_11())) as i32),
    );
    return 0;
}
pub static mut counter_12: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn next_13() -> i32 {
    return (*(*std::cell::LazyCell::force_mut(&mut *&raw mut counter_12)).prefix_inc());
}
pub unsafe fn twice_14() -> i32 {
    return ((next_13()) + (next_13()));
}
pub static mut local_15: std::cell::LazyCell<Local_3> =
    std::cell::LazyCell::new(|| unsafe { <Local_3>::default() });
pub unsafe fn tcount_16() -> i32 {
    return (*(*std::cell::LazyCell::force_mut(&mut *&raw mut n_17)).prefix_inc());
}
static mut n_17: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut limit_18: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 10 });
pub unsafe fn b_run_10() -> i32 {
    libc::printf(
        c"%d %d %d %d %d\n".as_ptr() as *const libc::c_char,
        (next_13()),
        (twice_14()),
        (shared_7()),
        (Local_3::bump(LvalueRef::bind(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut local_15)),
        ))),
        (tcount_16()),
    );
    return next_13();
}
pub unsafe fn b_limit_11() -> *const i32 {
    return (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut limit_18)) as *const i32);
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const counter_0);
    std::cell::LazyCell::force(&*&raw const local_4);
    std::cell::LazyCell::force(&*&raw const limit_9);
    std::cell::LazyCell::force(&*&raw const counter_12);
    std::cell::LazyCell::force(&*&raw const local_15);
    std::cell::LazyCell::force(&*&raw const limit_18);
}
