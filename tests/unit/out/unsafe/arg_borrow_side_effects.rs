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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct C {
    pub v: i32,
}
impl C {
    pub unsafe fn bump(this: LvalueRef<Self>) -> i32 {
        let this = (this.as_ptr() as *mut C);
        return (*(*this).v.prefix_inc());
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for C {
    fn default() -> Self {
        unsafe { C { v: 1 } }
    }
}
pub unsafe fn inc_0(r: LvalueRef<i32>) -> i32 {
    let r = (r.as_ptr() as *mut i32);
    return (*(*r).prefix_inc());
}
pub unsafe fn sum_1(mut a: i32, mut b: i32) -> i32 {
    return ((a) + (b));
}
pub unsafe fn twice_2(mut p: *mut i32) -> i32 {
    (*p) *= 2;
    return (*p);
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut x: i32 = 1;
    let mut a: i32 = ({
        let _a: i32 = x;
        let _b: i32 = inc_0(LvalueRef::bind(&mut x));
        sum_1(_a, _b)
    });
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, (a));
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (x),
        (inc_0(LvalueRef::bind(&mut x))),
    );
    let mut c: C = <C>::default();
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (c.v),
        (C::bump(LvalueRef::bind(&raw mut c))),
    );
    let mut s: i32 = ({
        let _a: i32 = c.v;
        let _b: i32 = C::bump(LvalueRef::bind(&raw mut c));
        sum_1(_a, _b)
    });
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, (s));
    let mut arr: [i32; 2] = [1, 2];
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (arr[(0) as usize]),
        (twice_2((&mut arr[(0) as usize] as *mut i32))),
    );
    let mut f: FnPtr<fn() -> i32> = lambda!(
        {
            let x: *mut i32 = &mut x;
        },
        || -> i32 {
            return (*(*x).prefix_inc());
        }
    );
    libc::printf(c"%d %d\n".as_ptr() as *const libc::c_char, (x), (f.call()));
    let mut t: Vec<libc::c_char> = std::slice::from_raw_parts(
        (c"ab".as_ptr()),
        (0..).take_while(|&i| *(c"ab".as_ptr()).add(i) != 0).count() + 1,
    )
    .to_vec();
    let _dtor_t = DestroyGuard::new(&raw mut t);
    libc::printf(
        c"%zu %zu\n".as_ptr() as *const libc::c_char,
        ((t).len() - 1),
        ((*{
            let __s = ::std::slice::from_raw_parts((c"c".as_ptr()), libc::strlen((c"c".as_ptr())))
                .to_vec();
            (t).append_chars(&__s);
            &mut (t)
        })
        .len()
            - 1),
    );
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
