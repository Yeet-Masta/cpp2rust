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
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct S {
    pub s: bool,
}
impl S {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).s).write(false);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut c_0)).prefix_inc();
    }
    pub unsafe fn constructor_2(this: *mut Self, mut x: bool) {
        (&raw mut (*this).s).write(x);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut c_0)).prefix_inc();
    }
}
impl Destructible for S {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut S;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut c_0)).prefix_dec();
    }
}
pub static mut c_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn f_1(mut i: i32) {
    temporary!(__tmp_2: S = ZeroInitialization::zero_init());
    let a: *const bool = {
        temporary!(__tmp_1: S = ZeroInitialization::zero_init());
        &{
            let __tmp_0 =
                &mut (*temporary!(__tmp_1, S::constructor_2(&raw mut __tmp_1, (i) == (1)))).s
                    as *mut bool;
            *if *__tmp_0 {
                __tmp_0 as *mut bool
            } else {
                &mut (*temporary!(__tmp_2, S::constructor_2(&raw mut __tmp_2, true))).s as *mut bool
            }
        }
    };
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (*a) as i32,
        *std::cell::LazyCell::force_mut(&mut *&raw mut c_0),
    );
}
pub unsafe fn h_2(mut i: i32) {
    temporary!(__tmp_4: [ S ; 2] = ZeroInitialization::zero_init());
    temporary!(__tmp_5: [ S ; 4] = ZeroInitialization::zero_init());
    let a: *const bool = &(*if {
        temporary!(__tmp_3: [ S ; 3] = ZeroInitialization::zero_init());
        (*temporary!(__tmp_3, {
            S::constructor_2(&raw mut (*&raw mut __tmp_3)[0], false);
            S::constructor_2(&raw mut (*&raw mut __tmp_3)[1], true);
            S::constructor_2(&raw mut (*&raw mut __tmp_3)[2], false);
        }))[(i) as usize]
            .s
    } {
        &mut (*temporary!(__tmp_4, {
            S::constructor_2(&raw mut (*&raw mut __tmp_4)[0], true);
            S::constructor_2(&raw mut (*&raw mut __tmp_4)[1], false);
        }))[(i) as usize]
            .s as *mut bool
    } else {
        &mut (*temporary!(__tmp_5, {
            S::constructor_2(&raw mut (*&raw mut __tmp_5)[0], true);
            S::constructor_2(&raw mut (*&raw mut __tmp_5)[1], false);
            S::constructor_2(&raw mut (*&raw mut __tmp_5)[2], true);
            S::constructor_2(&raw mut (*&raw mut __tmp_5)[3], false);
        }))[(i) as usize]
            .s as *mut bool
    });
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (*a) as i32,
        *std::cell::LazyCell::force_mut(&mut *&raw mut c_0),
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    f_1(0);
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        *std::cell::LazyCell::force_mut(&mut *&raw mut c_0),
    );
    h_2(0);
    h_2(1);
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        *std::cell::LazyCell::force_mut(&mut *&raw mut c_0),
    );
    0
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const c_0);
}
