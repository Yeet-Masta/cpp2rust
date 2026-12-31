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
#[derive(CppRecord, Destructible)]
pub struct M {
    pub s: Vec<libc::c_char>,
    pub moves: i32,
}
impl M {
    pub unsafe fn constructor_1(this: *mut Self, mut c: *const libc::c_char) {
        (&raw mut (*this).s).write(
            std::slice::from_raw_parts((c), (0..).take_while(|&i| *(c).add(i) != 0).count() + 1)
                .to_vec(),
        );
        (&raw mut (*this).moves).write(0);
    }
    pub unsafe fn constructor_2(this: *mut Self, o: RvalueRef<M>) {
        let o = (o.as_ptr() as *mut M);
        (&raw mut (*this).s).write(std::mem::replace((&mut (*o).s), vec![0]));
        (&raw mut (*this).moves).write((((*o).moves) + (1)));
    }
    pub unsafe fn constructor_3(this: *mut Self, o: LvalueRef<Const<M>>) {
        let o = (o.as_ptr() as *const M);
        (&raw mut (*this).s).write(((*o).s).clone());
        (&raw mut (*this).moves).write((((*o).moves) + (100)));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct B {
    pub s: Vec<libc::c_char>,
    pub m: i32,
}
impl B {
    pub unsafe fn constructor_1(this: *mut Self, x: ParameterObject<M>) {
        let x = (x.as_ptr() as *mut M);
        (&raw mut (*this).s).write(((*x).s).clone());
        (&raw mut (*this).m).write((*x).moves);
    }
    pub unsafe fn constructor_2(this: *mut Self, mut a: i32, y: ParameterObject<M>) {
        let y = (y.as_ptr() as *mut M);
        (&raw mut (*this).s).write(((*y).s).clone());
        (&raw mut (*this).m).write((((*y).moves) + (a)));
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<B>) {
        let _a0 = (_a0.as_ptr() as *mut B);
        (&raw mut (*this).s).write(std::mem::replace((&mut (*_a0).s), vec![0]));
        (&raw mut (*this).m).write((*_a0).m);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct D {
    pub __base: B,
    pub e: i32,
}
impl Upcast<B> for D {
    unsafe fn upcast(__p: *mut D) -> *mut B {
        (base_ptr!(__p, __base) as *mut B)
    }
}
impl Downcast<D> for B {
    unsafe fn downcast(__p: *mut B) -> *mut D {
        (derived_ptr!(__p, D, __base) as *mut D)
    }
}
impl D {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<D>) {
        let _a0 = (_a0.as_ptr() as *mut D);
        B::constructor_5(&raw mut (*this).__base, RvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).e).write((*_a0).e);
    }
    pub unsafe fn constructor_4(this: *mut Self, __a0: ParameterObject<M>) {
        let __a0 = (__a0.as_ptr() as *mut M);
        B::constructor_1(&raw mut (*this).__base, ParameterObject::bind(__a0));
        (&raw mut (*this).e).write(5);
    }
    pub unsafe fn constructor_5(this: *mut Self, mut __a0: i32, __a1: ParameterObject<M>) {
        let __a1 = (__a1.as_ptr() as *mut M);
        B::constructor_2(&raw mut (*this).__base, __a0, ParameterObject::bind(__a1));
        (&raw mut (*this).e).write(5);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Swap {
    pub a: i32,
    pub b: i32,
}
pub unsafe fn sw_0(x: LvalueRef<i32>, y: LvalueRef<i32>) {
    let x = (x.as_ptr() as *mut i32);
    let y = (y.as_ptr() as *mut i32);
    let mut t: i32 = (*x);
    (*x) = (*y);
    (*y) = t;
}
pub unsafe fn acc_1(p: LvalueRef<Swap>, q: LvalueRef<i32>) {
    let p = (p.as_ptr() as *mut Swap);
    let q = (q.as_ptr() as *mut i32);
    (*p).a += (*q);
    (*p).a += (*q);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct T {
    pub n: i32,
}
impl T {
    pub unsafe fn constructor_1(this: *mut Self, mut n: i32) {
        (&raw mut (*this).n).write(n);
        libc::printf(c"T%d ".as_ptr() as *const libc::c_char, (n));
    }
    pub unsafe fn me(this: LvalueRef<Self>) -> *mut T {
        let this = (this.as_ptr() as *mut T);
        return this;
    }
}
impl Destructible for T {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut T);
        libc::printf(c"~T%d ".as_ptr() as *const libc::c_char, ((*this).n));
    }
}
pub unsafe fn go_2(mut k: i32) -> i32 {
    let mut i: i32 = 0_i32;
    let mut t: T = unsafe { <T>::zero_init() };
    let mut _dtor_t = None;
    let mut p: *mut T = std::ptr::null_mut();
    goto_block!({
        '__entry: {
            i = 0;
        }
        'again: {
            t = {
                let mut __v: T = ZeroInitialization::zero_init();
                T::constructor_1(&raw mut __v, i);
                __v
            };
            _dtor_t = Some(DestroyGuard::new(&raw mut t));
            p = T::me(LvalueRef::bind(&raw mut t));
            if ((i.postfix_inc()) < (k)) {
                {
                    _dtor_t = None;
                    goto!('again);
                };
            }
            if ((p) != (&mut t as *mut T)) {
                libc::printf(c"moved! ".as_ptr() as *const libc::c_char);
            }
            if ((i) > (5)) {
                goto!('end);
            }
            {
                object!(u, T::constructor_1(100));
                if ((i) == (2)) {
                    goto!('end);
                }
            }
        }
        'end: {
            libc::printf(c"end\n".as_ptr() as *const libc::c_char);
            return i;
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
    object!(d, (D), |d| {
        temporary!(__tmp_0: M = ZeroInitialization::zero_init());
        D::constructor_4(
            d,
            ParameterObject::bind(temporary!(
                __tmp_0,
                M::constructor_1(&raw mut __tmp_0, c"x".as_ptr())
            )),
        )
    });
    libc::printf(
        c"%s %d %d\n".as_ptr() as *const libc::c_char,
        ((d.__base.s).as_ptr()),
        (d.__base.m),
        (d.e),
    );
    object!(f, (D), |f| {
        temporary!(__tmp_1: M = ZeroInitialization::zero_init());
        D::constructor_5(
            f,
            10,
            ParameterObject::bind(temporary!(
                __tmp_1,
                M::constructor_1(&raw mut __tmp_1, c"y".as_ptr())
            )),
        )
    });
    libc::printf(
        c"%s %d\n".as_ptr() as *const libc::c_char,
        ((f.__base.s).as_ptr()),
        (f.__base.m),
    );
    let mut x: i32 = 4;
    ({
        let _x: *mut i32 = &mut x;
        let _y: *mut i32 = &mut x;
        sw_0(LvalueRef::bind(_x), LvalueRef::bind(_y))
    });
    let mut s: Swap = Swap { a: 2, b: 3 };
    ({
        let _p: *mut Swap = &mut s;
        let _q: *mut i32 = &mut s.a;
        acc_1(LvalueRef::bind(_p), LvalueRef::bind(_q))
    });
    libc::printf(c"%d %d\n".as_ptr() as *const libc::c_char, (x), (s.a));
    go_2(1);
    go_2(2);
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
