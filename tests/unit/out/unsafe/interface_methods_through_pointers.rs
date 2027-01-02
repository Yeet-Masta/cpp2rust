#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe trait Shape {
    unsafe fn scale(&mut self, k: i32);
    unsafe fn area(&self) -> i32;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Copy,
    Clone,
    VaArg,
    CppRecord,
    Destructible,
    TriviallyDestructible,
    CopyAssignable,
    MoveAssignable,
)]
pub struct Square {
    pub s: i32,
}
impl Square {
    pub unsafe fn twice(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Square;
        (*this).scale(2);
        (*this).scale(2);
    }
    pub unsafe fn self_(this: LvalueRef<Self>) -> *mut Square {
        let this = this.as_ptr() as *mut Square;
        return this;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).s).write(1);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Copy,
    Clone,
    VaArg,
    CppRecord,
    Destructible,
    TriviallyDestructible,
    CopyAssignable,
    MoveAssignable,
)]
pub struct Counter {
    pub n: i32,
}
impl Counter {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).n).write(0);
    }
}
pub unsafe fn grow_0(mut s: *mut Square, mut k: i32) -> i32 {
    (*s).scale(k);
    return (k) + (1);
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    (*({
        let __p: *mut Square = Box::leak(Box::new(<Square>::zero_init()));
        Square::constructor_1(__p);
        __p
    }))
    .scale(2);
    let mut b: *mut Square = {
        let __p: *mut Square = Box::leak(Box::new(<Square>::zero_init()));
        Square::constructor_1(__p);
        __p
    };
    (*b).scale(3);
    (*b).scale(2);
    Square::twice(LvalueRef::bind(&raw mut (*b)));
    {
        let _k: i32 = grow_0(b, 2);
        (*Square::self_(LvalueRef::bind(&raw mut (*b)))).scale(_k)
    };
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (*b).s,
        (*(b).cast_const()).area(),
    );
    object!(l, Square::constructor_1());
    l.scale(2);
    grow_0(&mut l as *mut Square, 3);
    (*(&mut l as *mut Square)).scale(1);
    let mut shape: *mut dyn Shape = &mut l as *mut Square;
    (*shape).scale(2);
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        l.area(),
        (*(shape).cast_const()).area(),
    );
    let mut counters: [Counter; 2] = ZeroInitialization::zero_init();
    for __tmp_0 in 0..2 {
        Counter::constructor_1(&raw mut (*&raw mut counters)[__tmp_0]);
    }
    counters[(1) as usize].scale(1);
    let mut c: *mut Counter = counters.as_mut_ptr();
    (*c.offset((1) as isize)).scale(1);
    (*(*c.prefix_inc())).scale(1);
    (*(c.offset(-((1) as isize)))).scale(1);
    {
        temporary!(__tmp_1: Counter = ZeroInitialization::zero_init());
        (*temporary!(__tmp_1, Counter::constructor_1(&raw mut __tmp_1))).scale(2)
    };
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        counters[(0) as usize].n,
        counters[(1) as usize].n,
    );
    0
}
unsafe impl Shape for Counter {
    unsafe fn scale(&mut self, _a0: i32) {
        self.n.prefix_inc();
        self.area();
    }
    unsafe fn area(&self) -> i32 {
        return self.n;
    }
}
unsafe impl Shape for Square {
    unsafe fn scale(&mut self, k: i32) {
        self.s *= k;
    }
    unsafe fn area(&self) -> i32 {
        return (self.s) * (self.s);
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
