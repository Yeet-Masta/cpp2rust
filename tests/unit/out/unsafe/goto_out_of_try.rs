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
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct T {
    pub v: i32,
}
impl T {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
        libc::printf(c"+%d ".as_ptr() as *const libc::c_char, (v));
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<T>>) {
        let o = (o.as_ptr() as *const T);
        (&raw mut (*this).v).write((*o).v);
        libc::printf(c"c%d ".as_ptr() as *const libc::c_char, ((*this).v));
    }
}
impl Destructible for T {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut T);
        libc::printf(c"-%d ".as_ptr() as *const libc::c_char, ((*this).v));
    }
}
pub unsafe fn f_0(mut x: i32) -> i32 {
    goto_block!({
        '__entry: {
            {
                let mut i: i32 = 0;
                'loop_: while ((i) < (3)) {
                    'for_body: {
                        goto_block!({
                            '__entry: {
                                match ::libcc2rs::catch::<()>(&["i"], || unsafe {
                                    object!(t, T::constructor_1(i));
                                    if ((i) == (x)) {
                                        return ::libcc2rs::Flow::Goto(0);
                                    }
                                    if ((x) == (7)) {
                                        return ::libcc2rs::Flow::Goto(1);
                                    }
                                    if ((x) == (8)) {
                                        ::libcc2rs::throw_unsafe(
                                            (Box::leak(Box::new(1)) as *mut i32),
                                            "int",
                                            [("i", |__p| Box::new(__p))],
                                        );
                                    };
                                    ::libcc2rs::Flow::Next
                                }) {
                                    Ok(::libcc2rs::Flow::Next) => {}
                                    Ok(::libcc2rs::Flow::Goto(0)) => {
                                        goto!('out);
                                    }
                                    Ok(::libcc2rs::Flow::Goto(1)) => {
                                        goto!('next);
                                    }
                                    Err(__caught) => {
                                        if let Some(__thrown) = __caught.get::<*mut i32>("i") {
                                            if (i != 0) {
                                                goto!('out);
                                            }
                                        } else {
                                            unreachable!()
                                        }
                                    }
                                    _ => unreachable!(),
                                };
                                libc::printf(c"s ".as_ptr() as *const libc::c_char);
                            }
                            'next: {
                                libc::printf(c"n ".as_ptr() as *const libc::c_char);
                            }
                        });
                    }
                    i.postfix_inc();
                }
            }
            return 1;
        }
        'out: {
            return 3;
        }
    });
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn g_1(mut n: i32) -> i32 {
    let mut k: i32 = 0_i32;
    goto_block!({
        '__entry: {
            k = 0;
        }
        'again: {
            {
                object!(a, T::constructor_1(k));
                let mut s: Vec<libc::c_char> = std::slice::from_raw_parts(
                    (c"x".as_ptr()),
                    (0..).take_while(|&i| *(c"x".as_ptr()).add(i) != 0).count() + 1,
                )
                .to_vec();
                let _dtor_s = DestroyGuard::new(&raw mut s);
                {
                    let __s = ::std::slice::from_raw_parts(
                        (c"y".as_ptr()),
                        libc::strlen((c"y".as_ptr())),
                    )
                    .to_vec();
                    (s).append_chars(&__s);
                };
                if ((*k.prefix_inc()) < (n)) {
                    goto!('again);
                }
                libc::printf(c"%s ".as_ptr() as *const libc::c_char, ((s).as_ptr()));
            }
            return k;
        }
    });
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn h_2(mut n: i32) -> i32 {
    let mut k: i32 = 0_i32;
    let mut a: T = unsafe { <T>::zero_init() };
    let mut _dtor_a = None;
    let mut s: Vec<libc::c_char> = vec![0];
    let mut _dtor_s = None;
    goto_block!({
        '__entry: {
            k = 0;
        }
        'again: {
            a = {
                let mut __v: T = ZeroInitialization::zero_init();
                T::constructor_1(&raw mut __v, k);
                __v
            };
            _dtor_a = Some(DestroyGuard::new(&raw mut a));
            s = std::slice::from_raw_parts(
                (c"x".as_ptr()),
                (0..).take_while(|&i| *(c"x".as_ptr()).add(i) != 0).count() + 1,
            )
            .to_vec();
            _dtor_s = Some(DestroyGuard::new(&raw mut s));
            {
                let __s =
                    ::std::slice::from_raw_parts((c"y".as_ptr()), libc::strlen((c"y".as_ptr())))
                        .to_vec();
                (s).append_chars(&__s);
            };
            if ((*k.prefix_inc()) < (n)) {
                {
                    _dtor_s = None;
                    _dtor_a = None;
                    goto!('again);
                };
            }
            libc::printf(c"%s ".as_ptr() as *const libc::c_char, ((s).as_ptr()));
            return k;
        }
    });
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn two_3(mut n: i32) -> i32 {
    goto_block!({
        '__entry: {
            match ::libcc2rs::catch::<()>(&["..."], || unsafe {
                goto_block!({
                    '__entry: {
                        match ::libcc2rs::catch::<()>(&["i"], || unsafe {
                            if ((n) == (1)) {
                                return ::libcc2rs::Flow::Goto(0);
                            }
                            if ((n) == (2)) {
                                return ::libcc2rs::Flow::Goto(1);
                            };
                            ::libcc2rs::Flow::Next
                        }) {
                            Ok(::libcc2rs::Flow::Next) => {}
                            Ok(::libcc2rs::Flow::Goto(0)) => {
                                goto!('a);
                            }
                            Ok(::libcc2rs::Flow::Goto(1)) => {
                                return ::libcc2rs::Flow::Goto(0);
                            }
                            Err(__caught) => {
                                if let Some(__thrown) = __caught.get::<*mut i32>("i") {
                                } else {
                                    unreachable!()
                                }
                            }
                            _ => unreachable!(),
                        };
                        libc::printf(c"in ".as_ptr() as *const libc::c_char);
                    }
                    'a: {
                        libc::printf(c"a ".as_ptr() as *const libc::c_char);
                    }
                });
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Ok(::libcc2rs::Flow::Goto(0)) => {
                    goto!('b);
                }
                Err(__caught) => {}
                _ => unreachable!(),
            };
            return 0;
        }
        'b: {
            return 2;
        }
    });
    panic!("ub: non-void function does not return a value")
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        (f_0(1)),
        (f_0(7)),
        (f_0(8)),
    );
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, (g_1(3)));
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, (h_2(3)));
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        (two_3(0)),
        (two_3(1)),
        (two_3(2)),
    );
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
