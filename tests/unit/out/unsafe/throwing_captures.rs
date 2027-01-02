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
pub struct T {
    pub id: i32,
}
impl T {
    pub unsafe fn constructor_1(this: *mut Self, mut i: i32) {
        (&raw mut (*this).id).write(i);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut live_0)).prefix_inc();
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<T>>) {
        let o = o.as_ptr() as *const T;
        (&raw mut (*this).id).write(((*o).id) + (10));
        if ((*o).id) == (3) {
            ::libcc2rs::throw_unsafe(
                Box::leak(Box::new(1)) as *mut i32,
                "int",
                [("i", |__p| Box::new(__p))],
            );
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut live_0)).prefix_inc();
        libc::printf(c"c%d ".as_ptr() as *const libc::c_char, (*this).id);
    }
}
impl Destructible for T {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut T;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut live_0)).prefix_dec();
        libc::printf(c"d%d ".as_ptr() as *const libc::c_char, (*this).id);
    }
}
pub static mut live_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
pub struct H {
    pub a: T,
    pub b: T,
}
impl H {
    pub unsafe fn constructor_1(this: *mut Self, x: LvalueRef<Const<T>>, y: LvalueRef<Const<T>>) {
        let x = x.as_ptr() as *const T;
        let y = y.as_ptr() as *const T;
        T::constructor_2(&raw mut (*this).a, LvalueRef::bind(x));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).a));
            }
        });
        T::constructor_2(&raw mut (*this).b, LvalueRef::bind(y));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).b));
            }
        });
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<H>>) {
        let _a0 = _a0.as_ptr() as *const H;
        T::constructor_2(&raw mut (*this).a, LvalueRef::bind(&(*_a0).a));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).a));
            }
        });
        T::constructor_2(&raw mut (*this).b, LvalueRef::bind(&(*_a0).b));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).b));
            }
        });
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<H>) {
        let _a0 = _a0.as_ptr() as *mut H;
        T::constructor_2(&raw mut (*this).a, LvalueRef::bind(&(*_a0).a));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).a));
            }
        });
        T::constructor_2(&raw mut (*this).b, LvalueRef::bind(&(*_a0).b));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).b));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
pub struct Ag {
    pub a: T,
    pub b: T,
    pub c: T,
}
impl Ag {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Ag>>) {
        let _a0 = _a0.as_ptr() as *const Ag;
        T::constructor_2(&raw mut (*this).a, LvalueRef::bind(&(*_a0).a));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).a));
            }
        });
        T::constructor_2(&raw mut (*this).b, LvalueRef::bind(&(*_a0).b));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).b));
            }
        });
        T::constructor_2(&raw mut (*this).c, LvalueRef::bind(&(*_a0).c));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).c));
            }
        });
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Ag>) {
        let _a0 = _a0.as_ptr() as *mut Ag;
        T::constructor_2(&raw mut (*this).a, LvalueRef::bind(&(*_a0).a));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).a));
            }
        });
        T::constructor_2(&raw mut (*this).b, LvalueRef::bind(&(*_a0).b));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).b));
            }
        });
        T::constructor_2(&raw mut (*this).c, LvalueRef::bind(&(*_a0).c));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).c));
            }
        });
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(x, T::constructor_1(1));
    object!(y, T::constructor_1(2));
    object!(z, T::constructor_1(3));
    match ::libcc2rs::catch::<()>(&["i"], || unsafe {
        let mut l: FnPtr<fn() -> i32> = lambda!(
            {
                #[guarded]
                #[copy_constructor(T::constructor_2)]
                let x: T = {
                    let mut __v: T = ZeroInitialization::zero_init();
                    T::constructor_2(&raw mut __v, LvalueRef::bind(&x));
                    __v
                };
                #[guarded]
                #[copy_constructor(T::constructor_2)]
                let y: T = {
                    let mut __v: T = ZeroInitialization::zero_init();
                    T::constructor_2(&raw mut __v, LvalueRef::bind(&y));
                    __v
                };
                #[copy_constructor(T::constructor_2)]
                let z: T = {
                    let mut __v: T = ZeroInitialization::zero_init();
                    T::constructor_2(&raw mut __v, LvalueRef::bind(&z));
                    __v
                };
            },
            || -> i32 {
                return ((x.id) + (y.id)) + (z.id);
            }
        );
        let _dtor_l = DestroyGuard::new(&raw mut l);
        l.call();
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut i32>("i") {
                libc::printf(
                    c"| %d\n".as_ptr() as *const libc::c_char,
                    *std::cell::LazyCell::force_mut(&mut *&raw mut live_0),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["i"], || unsafe {
        let mut l: FnPtr<fn() -> i32> = lambda!(
            {
                #[guarded]
                #[copy_constructor(T::constructor_2)]
                let x: T = {
                    let mut __v: T = ZeroInitialization::zero_init();
                    T::constructor_2(&raw mut __v, LvalueRef::bind(&x));
                    __v
                };
                #[guarded]
                let p: Vec<libc::c_char> = std::slice::from_raw_parts(
                    c"s".as_ptr(),
                    (0..).take_while(|&i| *(c"s".as_ptr()).add(i) != 0).count() + 1,
                )
                .to_vec();
                #[copy_constructor(T::constructor_2)]
                let y: T = {
                    let mut __v: T = ZeroInitialization::zero_init();
                    T::constructor_2(&raw mut __v, LvalueRef::bind(&y));
                    __v
                };
            },
            || -> i32 {
                return (x.id) + (y.id);
            }
        );
        let _dtor_l = DestroyGuard::new(&raw mut l);
        libc::printf(c"%d ".as_ptr() as *const libc::c_char, l.call());
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut i32>("i") {
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    libc::printf(
        c"| %d\n".as_ptr() as *const libc::c_char,
        *std::cell::LazyCell::force_mut(&mut *&raw mut live_0),
    );
    match ::libcc2rs::catch::<()>(&["i"], || unsafe {
        object!(
            h,
            H::constructor_1(LvalueRef::bind(&x), LvalueRef::bind(&z))
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut i32>("i") {
                libc::printf(
                    c"| %d\n".as_ptr() as *const libc::c_char,
                    *std::cell::LazyCell::force_mut(&mut *&raw mut live_0),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["i"], || unsafe {
        object!(g, Ag, |g| {
            T::constructor_2(&raw mut (*g).a, LvalueRef::bind(&x));
            let _unwind = ::libcc2rs::UnwindGuard::new({
                let __field = &raw mut (*g).a;
                move || {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__field.add(0)));
                }
            });
            T::constructor_2(&raw mut (*g).b, LvalueRef::bind(&y));
            let _unwind = ::libcc2rs::UnwindGuard::new({
                let __field = &raw mut (*g).b;
                move || {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__field.add(0)));
                }
            });
            T::constructor_2(&raw mut (*g).c, LvalueRef::bind(&z));
            let _unwind = ::libcc2rs::UnwindGuard::new({
                let __field = &raw mut (*g).c;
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
                libc::printf(
                    c"| %d\n".as_ptr() as *const libc::c_char,
                    *std::cell::LazyCell::force_mut(&mut *&raw mut live_0),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["i"], || unsafe {
        let mut arr: [T; 3] = ZeroInitialization::zero_init();
        {
            let mut _elements = ::libcc2rs::ElementsGuard::new({
                let __first = &raw mut (*&raw mut arr)[0];
                move |__i| {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__first.add(__i)));
                }
            });
            T::constructor_2(&raw mut (*&raw mut arr)[0], LvalueRef::bind(&x));
            _elements.constructed();
            T::constructor_2(&raw mut (*&raw mut arr)[1], LvalueRef::bind(&y));
            _elements.constructed();
            T::constructor_2(&raw mut (*&raw mut arr)[2], LvalueRef::bind(&z));
            _elements.constructed();
        };
        let _dtor_arr = DestroyGuard::new(&raw mut arr);
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut i32>("i") {
                libc::printf(
                    c"| %d\n".as_ptr() as *const libc::c_char,
                    *std::cell::LazyCell::force_mut(&mut *&raw mut live_0),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["i"], || unsafe {
        {
            temporary!(__tmp_0: FnPtr<fn()> = ZeroInitialization::zero_init());
            (*temporary!(
                __tmp_0 = lambda!(
                    {
                        #[guarded]
                        #[copy_constructor(T::constructor_2)]
                        let x: T = {
                            let mut __v: T = ZeroInitialization::zero_init();
                            T::constructor_2(&raw mut __v, LvalueRef::bind(&x));
                            __v
                        };
                        #[copy_constructor(T::constructor_2)]
                        let z: T = {
                            let mut __v: T = ZeroInitialization::zero_init();
                            T::constructor_2(&raw mut __v, LvalueRef::bind(&z));
                            __v
                        };
                    },
                    || {
                        libc::printf(c"%d".as_ptr() as *const libc::c_char, (x.id) + (z.id));
                    }
                )
            ))
            .call()
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut i32>("i") {
                libc::printf(
                    c"| %d\n".as_ptr() as *const libc::c_char,
                    *std::cell::LazyCell::force_mut(&mut *&raw mut live_0),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    0
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const live_0);
}
