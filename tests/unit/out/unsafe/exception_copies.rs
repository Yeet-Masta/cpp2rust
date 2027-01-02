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
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct S {
    pub i: i32,
}
impl S {
    pub unsafe fn constructor_1(this: *mut Self, mut i: i32) {
        (&raw mut (*this).i).write(i);
        libc::printf(c"S %d\n".as_ptr() as *const libc::c_char, i);
    }
    pub unsafe fn constructor_2(this: *mut Self, s: LvalueRef<Const<S>>) {
        let s = s.as_ptr() as *const S;
        (&raw mut (*this).i).write((*s).i);
        libc::printf(c"copy %d\n".as_ptr() as *const libc::c_char, (*this).i);
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const S;
        return ((*this).i) != (0);
    }
}
impl Destructible for S {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut S;
        libc::printf(c"~S %d\n".as_ptr() as *const libc::c_char, (*this).i);
    }
}
pub unsafe fn pick_0(__return: *mut S, mut a: i32, mut b: i32) {
    __return.write({
        temporary!(__tmp_1: S = ZeroInitialization::zero_init());
        {
            let __tmp_0 = temporary!(__tmp_1, S::constructor_1(&raw mut __tmp_1, a)) as *mut S;
            if S::to_bool(LvalueRef::bind(&raw const (*__tmp_0))) {
                {
                    let mut __v: S = ZeroInitialization::zero_init();
                    S::constructor_2(&raw mut __v, LvalueRef::bind(&(*__tmp_0)));
                    __v
                }
            } else {
                {
                    let mut __v: S = ZeroInitialization::zero_init();
                    S::constructor_1(&raw mut __v, b);
                    __v
                }
            }
        }
    });
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Tracked {
    pub id: i32,
}
impl Tracked {
    pub unsafe fn constructor_1(this: *mut Self, mut id: i32) {
        (&raw mut (*this).id).write(id);
        libc::printf(
            c"T %d %d\n".as_ptr() as *const libc::c_char,
            id,
            libcc2rs::uncaught_exceptions(),
        );
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<Tracked>>) {
        let o = o.as_ptr() as *const Tracked;
        (&raw mut (*this).id).write(((*o).id) + (1));
        libc::printf(
            c"copy %d %d\n".as_ptr() as *const libc::c_char,
            (*this).id,
            libcc2rs::uncaught_exceptions(),
        );
    }
}
impl Destructible for Tracked {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut Tracked;
        libc::printf(
            c"~T %d %d\n".as_ptr() as *const libc::c_char,
            (*this).id,
            libcc2rs::uncaught_exceptions(),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Thrower {
    __empty: EmptyObject,
}
impl Thrower {
    pub unsafe fn constructor_1(this: *mut Self) {
        _ = <Self as Default>::default();
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Thrower>>) {
        let _a0 = _a0.as_ptr() as *const Thrower;
        ::libcc2rs::throw_unsafe(
            Box::leak(Box::new(1)) as *mut i32,
            "int",
            [("i", |__p| Box::new(__p))],
        );
    }
}
impl Default for Thrower {
    fn default() -> Self {
        unsafe {
            Thrower {
                __empty: EmptyObject::new(),
            }
        }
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
        temporary!(__tmp_2: S = ZeroInitialization::zero_init());
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            (*temporary!(__tmp_2, pick_0(&raw mut __tmp_2, 1, 2,))).i,
        )
    };
    {
        temporary!(__tmp_3: S = ZeroInitialization::zero_init());
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            (*temporary!(__tmp_3, pick_0(&raw mut __tmp_3, 0, 2,))).i,
        )
    };
    match ::libcc2rs::catch::<()>(&["7Tracked"], || unsafe {
        object!(t, Tracked::constructor_1(1));
        ::libcc2rs::throw_unsafe(
            {
                let __p: *mut Tracked = Box::leak(Box::new(<Tracked>::zero_init()));
                Tracked::constructor_2(__p, LvalueRef::bind(&t));
                __p
            },
            "Tracked",
            [("7Tracked", |__p| Box::new(__p))],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut Tracked>("7Tracked") {
                let _noexcept = ::libcc2rs::NoExcept::copying();
                object!(t, Tracked::constructor_2(LvalueRef::bind(__thrown)));
                drop(_noexcept);
                libc::printf(
                    c"caught %d %d\n".as_ptr() as *const libc::c_char,
                    t.id,
                    libcc2rs::uncaught_exceptions(),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["7Tracked"], || unsafe {
        ::libcc2rs::throw_unsafe(
            {
                let __p: *mut Tracked = Box::leak(Box::new(<Tracked>::zero_init()));
                Tracked::constructor_1(__p, 5);
                __p
            },
            "Tracked",
            [("7Tracked", |__p| Box::new(__p))],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut Tracked>("7Tracked") {
                let t: *const Tracked = __thrown;
                libc::printf(c"caught %d\n".as_ptr() as *const libc::c_char, (*t).id);
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["i"], || unsafe {
        object!(t, Two_1, |t| {
            Tracked::constructor_1(&raw mut (*t).a, 30);
            let _unwind = ::libcc2rs::UnwindGuard::new({
                let __field = &raw mut (*t).a;
                move || {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__field.add(0)));
                }
            });
            (&raw mut (*t).x).write(<Thrower>::default());
            Tracked::constructor_1(&raw mut (*t).b, 40);
            let _unwind = ::libcc2rs::UnwindGuard::new({
                let __field = &raw mut (*t).b;
                move || {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__field.add(0)));
                }
            });
        });
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut i32>("i") {
                libc::puts(c"member".as_ptr());
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    0
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
pub struct Two_1 {
    pub a: Tracked,
    pub x: Thrower,
    pub b: Tracked,
}
impl Two_1 {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Two_1>>) {
        let _a0 = _a0.as_ptr() as *const Two_1;
        Tracked::constructor_2(&raw mut (*this).a, LvalueRef::bind(&(*_a0).a));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).a));
            }
        });
        Thrower::constructor_2(&raw mut (*this).x, LvalueRef::bind(&(*_a0).x));
        Tracked::constructor_2(&raw mut (*this).b, LvalueRef::bind(&(*_a0).b));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).b));
            }
        });
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Two_1>) {
        let _a0 = _a0.as_ptr() as *mut Two_1;
        Tracked::constructor_2(&raw mut (*this).a, LvalueRef::bind(&(*_a0).a));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).a));
            }
        });
        Thrower::constructor_2(&raw mut (*this).x, LvalueRef::bind(&(*_a0).x));
        Tracked::constructor_2(&raw mut (*this).b, LvalueRef::bind(&(*_a0).b));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).b));
            }
        });
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
