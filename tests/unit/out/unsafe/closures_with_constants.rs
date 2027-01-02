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
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct T {
    pub n: i32,
}
impl T {
    pub unsafe fn constructor_1(this: *mut Self, mut n: i32) {
        (&raw mut (*this).n).write(n);
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<T>>) {
        let o = o.as_ptr() as *const T;
        (&raw mut (*this).n).write((*o).n);
        libc::printf(c"copy ".as_ptr() as *const libc::c_char);
    }
    pub unsafe fn constructor_3(this: *mut Self, o: RvalueRef<T>) {
        let o = o.as_ptr() as *mut T;
        (&raw mut (*this).n).write((*o).n);
        (*o).n = 0;
        libc::printf(c"move ".as_ptr() as *const libc::c_char);
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(c, T::constructor_1(4));
    object!(m, T::constructor_1(5));
    let mut f: FnPtr<fn()> = lambda!(
        {
            #[copy_constructor(T::constructor_2)]
            let c: T = {
                let mut __v: T = ZeroInitialization::zero_init();
                T::constructor_2(&raw mut __v, LvalueRef::bind(&c));
                __v
            };
            #[copy_constructor(T::constructor_2)]
            #[move_constructor(T::constructor_3)]
            let m: T = {
                let mut __v: T = ZeroInitialization::zero_init();
                T::constructor_2(&raw mut __v, LvalueRef::bind(&m));
                __v
            };
        },
        || {
            libc::printf(c"%d %d\n".as_ptr() as *const libc::c_char, c.n, m.n);
        }
    );
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    f.call();
    let mut g: FnPtr<fn()> = f.move_from();
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    f.call();
    g.call();
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
