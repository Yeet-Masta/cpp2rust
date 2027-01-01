#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut d_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct A {
    pub i: i32,
}
impl A {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Destructible for A {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut A;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut d_0)).prefix_inc();
    }
}
impl Default for A {
    fn default() -> Self {
        unsafe { A { i: 0_i32 } }
    }
}
pub unsafe fn f_1(__return: *mut A) {
    __return.write(<A>::default());
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
pub struct B {
    pub a: A,
}
impl B {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).a).write({
            temporary!(__tmp_0: A = ZeroInitialization::zero_init());
            unsafe { (*temporary!(__tmp_0, f_1(&raw mut __tmp_0,))).clone() }
        });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).a));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyDefaultConstructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct E {
    __empty: EmptyObject,
}
impl Destructible for E {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut E;
        libc::puts(c"~E".as_ptr());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyDefaultConstructible, Destructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
pub struct C1 {
    pub b: E,
    pub n: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyDefaultConstructible, Destructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
pub struct C2 {
    pub i: i32,
    pub b: E,
    pub n: i32,
}
pub unsafe fn thrower_2() -> i32 {
    ::libcc2rs::throw_unsafe(
        Box::leak(Box::new(24)) as *mut i32,
        "int",
        [("i", |__p| Box::new(__p))],
    );
    return 42;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
pub struct D {
    pub __base: EmptyBase<E>,
    __empty: EmptyObject,
}
impl D {
    pub unsafe fn constructor_1(this: *mut Self) {
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        ::libcc2rs::throw_unsafe(
            Box::leak(Box::new(1)) as *mut i32,
            "int",
            [("i", |__p| Box::new(__p))],
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
pub struct F {
    pub e: E,
}
impl F {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).e).write(<E>::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).e));
            }
        });
        ::libcc2rs::throw_unsafe(
            Box::leak(Box::new(2)) as *mut i32,
            "int",
            [("i", |__p| Box::new(__p))],
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
pub struct G {
    pub __base: E,
    pub e: E,
    pub n: i32,
}
impl G {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__base).write(<E>::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).e).write(<E>::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).e));
            }
        });
        (&raw mut (*this).n).write(thrower_2());
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    {
        object!(b, B::constructor_1());
    }
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        *std::cell::LazyCell::force_mut(&mut *&raw mut d_0),
    );
    match ::libcc2rs::catch::<()>(&["..."], || unsafe {
        object!(c, C1, |c| {
            (&raw mut (*c).b).write(<E>::default());
            let _unwind = ::libcc2rs::UnwindGuard::new({
                let __field = &raw mut (*c).b;
                move || {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__field.add(0)));
                }
            });
            (&raw mut (*c).n).write(thrower_2());
        });
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            libc::puts(c"c1".as_ptr());
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["..."], || unsafe {
        object!(c, C2, |c| {
            (&raw mut (*c).i).write(1);
            (&raw mut (*c).b).write(<E>::default());
            let _unwind = ::libcc2rs::UnwindGuard::new({
                let __field = &raw mut (*c).b;
                move || {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__field.add(0)));
                }
            });
            (&raw mut (*c).n).write(thrower_2());
        });
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            libc::puts(c"c2".as_ptr());
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["..."], || unsafe {
        object!(x, D::constructor_1());
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            libc::puts(c"d".as_ptr());
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["..."], || unsafe {
        object!(x, F::constructor_1());
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            libc::puts(c"f".as_ptr());
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["..."], || unsafe {
        object!(x, G::constructor_1());
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            libc::puts(c"g".as_ptr());
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["..."], || unsafe {
        let mut x: *mut D = {
            let __p: *mut D = Box::leak(Box::new(<D>::zero_init()));
            D::constructor_1(__p);
            __p
        };
        {
            let __p = x;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            libc::puts(c"new".as_ptr());
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["..."], || unsafe {
        let mut es: [E; 2] = ZeroInitialization::zero_init();
        {
            let mut _elements = ::libcc2rs::ElementsGuard::new({
                let __first = &raw mut (*&raw mut es)[0];
                move |__i| {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__first.add(__i)));
                }
            });
            (&raw mut (*&raw mut es)[0]).write(<E>::default());
            _elements.constructed();
            (&raw mut (*&raw mut es)[1]).write({
                thrower_2();
                <E>::default()
            });
            _elements.constructed();
        };
        let _dtor_es = DestroyGuard::new(&raw mut es);
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            libc::puts(c"array".as_ptr());
        }
        _ => unreachable!(),
    };
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const d_0);
}
