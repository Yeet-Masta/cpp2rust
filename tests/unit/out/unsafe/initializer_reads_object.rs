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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct P {
    pub a: i32,
    pub b: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Q {
    pub s: Vec<libc::c_char>,
    pub n: usize,
    pub p: P,
    pub arr: [i32; 3],
}
impl Q {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Q>) {
        let _a0 = (_a0.as_ptr() as *mut Q);
        (&raw mut (*this).s).write(std::mem::replace((&mut (*_a0).s), vec![0]));
        (&raw mut (*this).n).write((*_a0).n);
        (&raw mut (*this).p).write((*_a0).p);
        (&raw mut (*this).arr).write(std::array::from_fn::<_, 3, _>(|__i: usize| {
            (*_a0).arr[(__i)]
        }));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).s).write(vec![0]);
        (&raw mut (*this).n).write(0_usize);
        (&raw mut (*this).p).write(<P>::default());
        (&raw mut (*this).arr).write([0_i32; 3]);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct N {
    pub self_: *mut N,
    pub v: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct R_std_basic_string_char__ {
    pub min: Vec<libc::c_char>,
    pub max: Vec<libc::c_char>,
}
impl R_std_basic_string_char__ {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<R_std_basic_string_char__>) {
        let _a0 = (_a0.as_ptr() as *mut R_std_basic_string_char__);
        (&raw mut (*this).min).write(std::mem::replace((&mut (*_a0).min), vec![0]));
        (&raw mut (*this).max).write(std::mem::replace((&mut (*_a0).max), vec![0]));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).min).write(vec![0]);
        (&raw mut (*this).max).write(vec![0]);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct R_int_ {
    pub min: i32,
    pub max: i32,
}
pub unsafe fn test_si1_0() {
    let mut p: P = unsafe { <P>::zero_init() };
    {
        (&raw mut (*&raw mut p).a).write({ 3 });
        (&raw mut (*&raw mut p).b).write({ ((p.a) + (1)) });
    };
    libc::printf(c"%d %d\n".as_ptr() as *const libc::c_char, (p.a), (p.b));
    let mut q: Q = unsafe { <Q>::zero_init() };
    {
        (&raw mut (*&raw mut q).s).write({
            std::slice::from_raw_parts(
                (c"hello".as_ptr()),
                (0..)
                    .take_while(|&i| *(c"hello".as_ptr()).add(i) != 0)
                    .count()
                    + 1,
            )
            .to_vec()
        });
        (&raw mut (*&raw mut q).n).write({ ((q.s).len() - 1) });
        {
            (&raw mut (*(&raw mut (*&raw mut q).p)).a).write({ 1 });
            (&raw mut (*(&raw mut (*&raw mut q).p)).b).write({ ((q.p.a) + (1)) });
        };
        {
            (&raw mut (*(&raw mut (*&raw mut q).arr))[0]).write({ 4 });
            (&raw mut (*(&raw mut (*&raw mut q).arr))[1]).write({ ((q.arr[(0) as usize]) + (1)) });
            (&raw mut (*(&raw mut (*&raw mut q).arr))[2]).write({ ((q.arr[(1) as usize]) * (2)) });
        };
    };
    let _dtor_q = DestroyGuard::new(&raw mut q);
    libc::printf(
        c"%s %zu %d %d %d %d\n".as_ptr() as *const libc::c_char,
        ((q.s).as_ptr()),
        (q.n),
        (q.p.a),
        (q.p.b),
        (q.arr[(1) as usize]),
        (q.arr[(2) as usize]),
    );
    let mut a: [i32; 4] = [0_i32; 4];
    {
        (&raw mut (*&raw mut a)[0]).write({ 1 });
        (&raw mut (*&raw mut a)[1]).write({ ((a[(0) as usize]) + (1)) });
        (&raw mut (*&raw mut a)[2]).write({ ((a[(1) as usize]) + (a[(0) as usize])) });
        for __tmp_0 in 3..4 {
            (&raw mut (*&raw mut a)[__tmp_0]).write({ 0_i32 });
        }
    };
    libc::printf(
        c"%d %d %d %d\n".as_ptr() as *const libc::c_char,
        (a[(0) as usize]),
        (a[(1) as usize]),
        (a[(2) as usize]),
        (a[(3) as usize]),
    );
    let mut n: N = <N>::default();
    n = N {
        self_: (&mut n as *mut N),
        v: 5,
    };
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, ((*n.self_).v));
    let mut r: R_std_basic_string_char__ = unsafe { <R_std_basic_string_char__>::zero_init() };
    {
        (&raw mut (*&raw mut r).min).write({
            std::slice::from_raw_parts(
                (c"x".as_ptr()),
                (0..).take_while(|&i| *(c"x".as_ptr()).add(i) != 0).count() + 1,
            )
            .to_vec()
        });
        (&raw mut (*&raw mut r).max).write({ (r.min).clone() });
    };
    let _dtor_r = DestroyGuard::new(&raw mut r);
    {
        let __s =
            ::std::slice::from_raw_parts((c"y".as_ptr()), libc::strlen((c"y".as_ptr()))).to_vec();
        (r.max).append_chars(&__s);
    };
    libc::printf(
        c"%s %s\n".as_ptr() as *const libc::c_char,
        ((r.min).as_ptr()),
        ((r.max).as_ptr()),
    );
    let mut z: i32 = 3;
    let mut k: R_int_ = unsafe { <R_int_>::zero_init() };
    {
        (&raw mut (*&raw mut k).min).write({ z });
        (&raw mut (*&raw mut k).max).write({ k.min });
    };
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, (k.max));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_si1_0();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
