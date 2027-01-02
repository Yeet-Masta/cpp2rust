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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct P {
    pub v: i32,
}
impl P {
    pub unsafe fn operator_assign_1(this: LvalueRef<Self>, mut n: i32) -> LvalueRef<P> {
        let this = this.as_ptr() as *mut P;
        (*this).v = n;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_add_assign(this: LvalueRef<Self>, mut n: i32) -> LvalueRef<P> {
        let this = this.as_ptr() as *mut P;
        (*this).v += n;
        return LvalueRef::bind(&mut (*this));
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: i32 = 1;
    let mut b: i32 = 2;
    let mut p: P = P { v: 1 };
    let mut q: P = P { v: 2 };
    let mut s: Vec<libc::c_char> = std::slice::from_raw_parts(
        c"x".as_ptr(),
        (0..).take_while(|&i| *(c"x".as_ptr()).add(i) != 0).count() + 1,
    )
    .to_vec();
    let _dtor_s = DestroyGuard::new(&raw mut s);
    let mut t: Vec<libc::c_char> = std::slice::from_raw_parts(
        c"y".as_ptr(),
        (0..).take_while(|&i| *(c"y".as_ptr()).add(i) != 0).count() + 1,
    )
    .to_vec();
    let _dtor_t = DestroyGuard::new(&raw mut t);
    if a != 0 {
        P::operator_assign_1(LvalueRef::bind(&raw mut p), 5);
    } else {
        P::operator_assign_1(LvalueRef::bind(&raw mut q), 6);
    };
    if a != 0 {
        P::operator_add_assign(LvalueRef::bind(&raw mut p), 1);
    } else {
        P::operator_add_assign(LvalueRef::bind(&raw mut q), 2);
    };
    if a != 0 {
        &({
            P::operator_assign_1(LvalueRef::bind(&raw mut p), 9);
            b
        });
    } else {
    };
    libc::printf(c"%d %d %d\n".as_ptr() as *const libc::c_char, p.v, q.v, b);
    if a != 0 {
        {
            let mut __s =
                ::std::slice::from_raw_parts(c"abc".as_ptr(), libc::strlen(c"abc".as_ptr()))
                    .to_vec();
            __s.push(0);
            (s) = __s;
        };
    } else {
        {
            let mut __s =
                ::std::slice::from_raw_parts(c"def".as_ptr(), libc::strlen(c"def".as_ptr()))
                    .to_vec();
            __s.push(0);
            (t) = __s;
        };
    };
    if a != 0 {
        {
            let __s =
                ::std::slice::from_raw_parts(c"z".as_ptr(), libc::strlen(c"z".as_ptr())).to_vec();
            (s).append_chars(&__s);
        };
    } else {
    };
    if !(a != 0) {
    } else {
        {
            let __s =
                ::std::slice::from_raw_parts(c"w".as_ptr(), libc::strlen(c"w".as_ptr())).to_vec();
            (t).append_chars(&__s);
        };
    };
    libc::printf(
        c"%s %s\n".as_ptr() as *const libc::c_char,
        (s).as_ptr(),
        (t).as_ptr(),
    );
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (4) {
            'for_body: {
                b += i;
            }
            if ((i) & (1)) != 0 {
                i += 1;
            } else {
                i += 2;
            };
        }
    }
    (*if a != 0 {
        &mut b as *mut i32
    } else {
        &mut a as *mut i32
    }) = 40;
    if a != 0 {
        {
            b.postfix_inc();
            b = (b) * (2)
        };
    } else {
    };
    libc::printf(c"%d %d\n".as_ptr() as *const libc::c_char, a, b);
    P::operator_assign_1(
        LvalueRef::bind(
            &raw mut (*if a != 0 {
                &mut p as *mut P
            } else {
                &mut q as *mut P
            }),
        ),
        77,
    );
    (*if a != 0 {
        &mut (*(match ({ 3 }, &mut b as *mut i32) {
            (__tmp_1, __tmp_0) => {
                __tmp_0.write(__tmp_1);
                __tmp_0
            }
        })) as *mut i32
    } else {
        &mut (*(match ({ 4 }, &mut a as *mut i32) {
            (__tmp_3, __tmp_2) => {
                __tmp_2.write(__tmp_3);
                __tmp_2
            }
        })) as *mut i32
    }) += 2;
    libc::printf(c"%d %d %d\n".as_ptr() as *const libc::c_char, p.v, a, b);
    0
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_index_0);
}
