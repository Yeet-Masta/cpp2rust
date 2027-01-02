#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut j_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Copied {
    __empty: EmptyObject,
}
impl Copied {
    pub unsafe fn constructor_1(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut s_1))
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut j_0)).postfix_inc()) as usize] = this;
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Copied>>) {
        let _a0 = _a0.as_ptr() as *const Copied;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut s_1))
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut j_0)).postfix_inc()) as usize] = this;
    }
}
impl Destructible for Copied {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut Copied;
        {
            let mut k: i32 = 0;
            'loop_: while (k) < (*std::cell::LazyCell::force_mut(&mut *&raw mut j_0)) {
                'for_body: {
                    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut s_1))[(k) as usize])
                        == (this)
                    {
                        libc::puts(c"known".as_ptr());
                        return;
                    }
                }
                k.prefix_inc();
            }
        }
        libc::puts(c"unknown".as_ptr());
    }
}
pub static mut s_1: std::cell::LazyCell<[*mut Copied; 9]> =
    std::cell::LazyCell::new(|| unsafe { [std::ptr::null_mut(); 9] });
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
pub struct Holder {
    pub i: i32,
    pub s: Copied,
}
impl Holder {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Holder>>) {
        let _a0 = _a0.as_ptr() as *const Holder;
        (&raw mut (*this).i).write((*_a0).i);
        Copied::constructor_2(&raw mut (*this).s, LvalueRef::bind(&(*_a0).s));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).s));
            }
        });
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Holder>) {
        let _a0 = _a0.as_ptr() as *mut Holder;
        (&raw mut (*this).i).write((*_a0).i);
        Copied::constructor_2(&raw mut (*this).s, LvalueRef::bind(&(*_a0).s));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).s));
            }
        });
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).i).write(0_i32);
        Copied::constructor_1(&raw mut (*this).s);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).s));
            }
        });
    }
}
pub static mut t_2: std::cell::LazyCell<Box<Holder>> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: Box<Holder> = {
            let mut __v: Box<Holder> = Box::new(ZeroInitialization::zero_init());
            Holder::constructor_1(&raw mut *__v);
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                &mut **std::cell::LazyCell::force_mut(&mut *&raw mut t_2),
            ))
        });
        __static
    }
});
pub unsafe fn f_3(__return: *mut Holder) {
    Holder::constructor_2(
        __return,
        LvalueRef::bind(&(*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut t_2))),
    );
    return;
}
pub unsafe fn g_4(_a0: ParameterObject<Copied>) {
    let _a0 = _a0.as_ptr() as *mut Copied;
}
pub static mut c_5: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct A {
    pub a: i32,
}
impl A {
    pub unsafe fn constructor_1(this: *mut Self, mut n: i32) {
        (&raw mut (*this).a).write(n);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut c_5)).prefix_inc();
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<A>>) {
        let o = o.as_ptr() as *const A;
        (&raw mut (*this).a).write((*o).a);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut c_5)).prefix_inc();
    }
}
impl Destructible for A {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut A;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut c_5)).prefix_dec();
        if ((*this).a) == (4) {
            ::libcc2rs::throw_unsafe(
                Box::leak(Box::new((*this).a)) as *mut i32,
                "int",
                [("i", |__p| Box::new(__p))],
            );
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct B {
    pub a: [A; 2],
}
impl B {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<B>>) {
        let _a0 = _a0.as_ptr() as *const B;
        for __tmp_0 in 0..2 {
            A::constructor_2(
                &raw mut (*&raw mut (*this).a)[__tmp_0],
                LvalueRef::bind((*_a0).a.as_ptr().offset((__tmp_0) as isize) as *const A),
            );
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).a));
            }
        });
    }
}
impl Destructible for B {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut B;
        let _member = ::libcc2rs::ScopeGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).a));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct S {
    pub id: i32,
}
impl S {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).id)
            .write((*std::cell::LazyCell::force_mut(&mut *&raw mut next_6)).postfix_inc());
        libc::printf(c"S%d ".as_ptr() as *const libc::c_char, (*this).id);
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<S>>) {
        let o = o.as_ptr() as *const S;
        (&raw mut (*this).id)
            .write((*std::cell::LazyCell::force_mut(&mut *&raw mut next_6)).postfix_inc());
        libc::printf(
            c"C%d<%d ".as_ptr() as *const libc::c_char,
            (*this).id,
            (*o).id,
        );
    }
}
impl Destructible for S {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut S;
        libc::printf(c"~%d ".as_ptr() as *const libc::c_char, (*this).id);
    }
}
pub static mut next_6: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub unsafe fn make_7(__return: *mut S) {
    S::constructor_1(__return);
    return;
}
pub unsafe fn pick_8(__return: *mut S, mut b: bool) {
    object!(a, S::constructor_1());
    S::constructor_2(
        __return,
        LvalueRef::bind(if b {
            &mut a as *mut S
        } else {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut S = Box::leak(Box::new(<S>::zero_init()));
                    S::constructor_1(__p);
                    __p
                },
                "S",
                [("1S", |__p| Box::new(__p))],
            )
        }),
    );
    return;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    {
        temporary!(__tmp_2: Holder = ZeroInitialization::zero_init());
        temporary!(__tmp_1: Copied = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_1,
                Copied::constructor_2(
                    &raw mut __tmp_1,
                    LvalueRef::bind(&(*(temporary!(__tmp_2, f_3(&raw mut __tmp_2,)))).s)
                )
            );
            g_4(ParameterObject::bind(&mut __tmp_1))
        }
    };
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        *std::cell::LazyCell::force_mut(&mut *&raw mut j_0),
    );
    match ::libcc2rs::catch::<()>(&["..."], || unsafe {
        object!(b, B, |b| {
            {
                let mut _elements = ::libcc2rs::ElementsGuard::new({
                    let __first = &raw mut (*&raw mut (*b).a)[0];
                    move |__i| {
                        Destructible::destroy(ReferenceBinding::bind_lvalue(__first.add(__i)));
                    }
                });
                A::constructor_1(&raw mut (*&raw mut (*b).a)[0], 3);
                _elements.constructed();
                A::constructor_1(&raw mut (*&raw mut (*b).a)[1], 4);
                _elements.constructed();
            };
            let _unwind = ::libcc2rs::UnwindGuard::new({
                let __field = &raw mut (*b).a;
                move || {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__field.add(0)));
                }
            });
        });
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            libc::puts(c"caught".as_ptr());
        }
        _ => unreachable!(),
    };
    libc::printf(
        c"c %d\n".as_ptr() as *const libc::c_char,
        *std::cell::LazyCell::force_mut(&mut *&raw mut c_5),
    );
    match ::libcc2rs::catch::<()>(&["1S"], || unsafe {
        object!(s0, S::constructor_1());
        ::libcc2rs::throw_unsafe(
            {
                let __p: *mut S = Box::leak(Box::new(<S>::zero_init()));
                S::constructor_2(__p, LvalueRef::bind(&s0));
                __p
            },
            "S",
            [("1S", |__p| Box::new(__p))],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut S>("1S") {
                let _noexcept = ::libcc2rs::NoExcept::copying();
                object!(s2, S::constructor_2(LvalueRef::bind(__thrown)));
                drop(_noexcept);
                libc::puts(c"in".as_ptr());
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    libc::puts(c"".as_ptr());
    match ::libcc2rs::catch::<()>(&["1S"], || unsafe {
        {
            temporary!(__tmp_3: S = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_3, pick_8(&raw mut __tmp_3, false,));
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut S>("1S") {
                let s: *mut S = __thrown;
                libc::printf(c"s%d\n".as_ptr() as *const libc::c_char, (*s).id);
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    libc::puts(c"".as_ptr());
    match ::libcc2rs::catch::<()>(&["1S"], || unsafe {
        ::libcc2rs::throw_unsafe(
            {
                let __p: *mut S = Box::leak(Box::new(<S>::zero_init()));
                make_7(__p);
                __p
            },
            "S",
            [("1S", |__p| Box::new(__p))],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut S>("1S") {
                let s: *const S = __thrown;
                libc::printf(c"s%d\n".as_ptr() as *const libc::c_char, (*s).id);
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    libc::puts(c"".as_ptr());
    0
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const j_0);
    std::cell::LazyCell::force(&*&raw const s_1);
    std::cell::LazyCell::force(&*&raw const t_2);
    std::cell::LazyCell::force(&*&raw const c_5);
    std::cell::LazyCell::force(&*&raw const next_6);
}
