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
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std_exception {
    pub __vptr: VPtr<std_exception_VTable>,
}
pub struct std_exception_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std_exception, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std_exception),
    pub __destroy: unsafe fn(*mut std_exception),
    pub what: unsafe fn(LvalueRef<Const<std_exception>>) -> *const libc::c_char,
}
impl std_exception {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_exception>(c"St9exception"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_exception::what(LvalueRef::bind(__this.as_ptr() as *const std_exception))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_exception>>) -> *const libc::c_char {
        let __f = (*(this.as_ptr() as *const std_exception)).__vptr.get().what;
        __f(this)
    }
}
impl std_exception {
    unsafe fn delete_virtual(__p: *mut std_exception) {
        let __p = __p as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_exception {
    unsafe fn destroy_virtual(this: LvalueRef<std_exception>) {
        let __p = this.as_ptr() as *mut std_exception;
        let __p = __p as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_exception {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_exception>>) {
        let _a0 = _a0.as_ptr() as *const std_exception;
        (&raw mut (*this).__vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_exception;
        return c"std::exception".as_ptr();
    }
}
impl Destructible for std_exception {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_exception;
        (&raw mut (*this).__vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_bad_exception {
    pub __base: std_exception,
}
impl std_bad_exception {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_exception>(c"St13bad_exception"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_bad_exception, __base) as *mut std_bad_exception;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_bad_exception>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_bad_exception, __base) as *mut std_bad_exception;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_bad_exception, __base) as *mut std_bad_exception;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_bad_exception::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_bad_exception,
                __base
            ) as *const std_bad_exception))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_bad_exception>>) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std_bad_exception,
            __base
        ) as *const std_exception))
    }
}
impl std_bad_exception {
    unsafe fn delete_virtual(__p: *mut std_bad_exception) {
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_bad_exception {
    unsafe fn destroy_virtual(this: LvalueRef<std_bad_exception>) {
        let __p = this.as_ptr() as *mut std_bad_exception;
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_bad_exception {
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_bad_exception;
        return c"std::bad_exception".as_ptr();
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_bad_exception>>) {
        let _a0 = _a0.as_ptr() as *const std_bad_exception;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_exception::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std_bad_exception>) {
        let _a0 = _a0.as_ptr() as *mut std_bad_exception;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_exception::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_exception::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_exception::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct One {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Two {
    pub v: i32,
}
impl Two {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Three {
    pub __base: Two,
}
impl Three {
    pub unsafe fn constructor_1(this: *mut Self) {
        Two::constructor_1(&raw mut (*this).__base, 3);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyDefaultConstructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Guard {
    pub n: *const libc::c_char,
}
impl Destructible for Guard {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut Guard;
        libc::printf(c"~%s\n".as_ptr() as *const libc::c_char, (*this).n);
    }
}
pub unsafe fn one_0() {
    match ::libcc2rs::catch::<()>(&["3Two", "..."], || unsafe {
        let mut g: Guard = Guard { n: c"one".as_ptr() };
        let _dtor_g = DestroyGuard::new(&raw mut g);
        ::libcc2rs::throw_unsafe(
            Box::leak(Box::new(<One>::default())) as *mut One,
            "One",
            [("3One", |__p| Box::new(__p))],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut Two>("3Two") {
                ::libcc2rs::rethrow();
            } else {
                match ::libcc2rs::catch::<()>(&["3Two", "..."], || unsafe {
                    libcc2rs::unexpected();
                    ::libcc2rs::Flow::Next
                }) {
                    Ok(::libcc2rs::Flow::Next) => {}
                    Err(__caught) => {
                        if let Some(__thrown) = __caught.get::<*mut Two>("3Two") {
                            ::libcc2rs::rethrow();
                        } else {
                            libcc2rs::terminate();
                        }
                    }
                    _ => unreachable!(),
                };
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn three_1() {
    match ::libcc2rs::catch::<()>(&["3Two", "i", "..."], || unsafe {
        ::libcc2rs::throw_unsafe(
            {
                let __p: *mut Three = Box::leak(Box::new(<Three>::zero_init()));
                Three::constructor_1(__p);
                __p
            },
            "Three",
            [
                ("5Three", |__p| Box::new(__p)),
                ("3Two", |__p| Box::new(base_ptr!(__p, __base) as *mut Two)),
            ],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut Two>("3Two") {
                ::libcc2rs::rethrow();
            } else if let Some(__thrown) = __caught.get::<*mut i32>("i") {
                ::libcc2rs::rethrow();
            } else {
                match ::libcc2rs::catch::<()>(&["3Two", "i", "..."], || unsafe {
                    libcc2rs::unexpected();
                    ::libcc2rs::Flow::Next
                }) {
                    Ok(::libcc2rs::Flow::Next) => {}
                    Err(__caught) => {
                        if let Some(__thrown) = __caught.get::<*mut Two>("3Two") {
                            ::libcc2rs::rethrow();
                        } else if let Some(__thrown) = __caught.get::<*mut i32>("i") {
                            ::libcc2rs::rethrow();
                        } else {
                            libcc2rs::terminate();
                        }
                    }
                    _ => unreachable!(),
                };
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn bad_2() {
    match ::libcc2rs::catch::<()>(&["St13bad_exception", "..."], || unsafe {
        ::libcc2rs::throw_unsafe(
            Box::leak(Box::new(1)) as *mut i32,
            "int",
            [("i", |__p| Box::new(__p))],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_bad_exception>("St13bad_exception") {
                ::libcc2rs::rethrow();
            } else {
                match ::libcc2rs::catch::<()>(&["St13bad_exception", "..."], || unsafe {
                    libcc2rs::unexpected();
                    ::libcc2rs::Flow::Next
                }) {
                    Ok(::libcc2rs::Flow::Next) => {}
                    Err(__caught) => {
                        if let Some(__thrown) =
                            __caught.get::<*mut std_bad_exception>("St13bad_exception")
                        {
                            ::libcc2rs::rethrow();
                        } else {
                            ::libcc2rs::throw_unsafe(
                                {
                                    let __p: *mut std_bad_exception =
                                        Box::leak(Box::new(<std_bad_exception>::zero_init()));
                                    std_bad_exception::constructor_1(__p);
                                    __p
                                },
                                "std::bad_exception",
                                [
                                    ("St13bad_exception", |__p| Box::new(__p)),
                                    ("St9exception", |__p| {
                                        Box::new(base_ptr!(__p, __base) as *mut std_exception)
                                    }),
                                ],
                            );
                            libcc2rs::terminate();
                        }
                    }
                    _ => unreachable!(),
                };
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn value_3(mut x: i32) -> i32 {
    match ::libcc2rs::catch::<i32>(&["i", "..."], || unsafe {
        if x != 0 {
            ::libcc2rs::throw_unsafe(
                Box::leak(Box::new(x)) as *mut i32,
                "int",
                [("i", |__p| Box::new(__p))],
            );
        }
        return ::libcc2rs::Flow::Return(5);
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Ok(::libcc2rs::Flow::Return(__value)) => {
            return __value;
        }
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut i32>("i") {
                ::libcc2rs::rethrow();
            } else {
                match ::libcc2rs::catch::<()>(&["i", "..."], || unsafe {
                    libcc2rs::unexpected();
                    ::libcc2rs::Flow::Next
                }) {
                    Ok(::libcc2rs::Flow::Next) => {}
                    Err(__caught) => {
                        if let Some(__thrown) = __caught.get::<*mut i32>("i") {
                            ::libcc2rs::rethrow();
                        } else {
                            libcc2rs::terminate();
                        }
                    }
                    _ => unreachable!(),
                };
            }
        }
        _ => unreachable!(),
    };
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn str_4(__return: *mut Vec<libc::c_char>, mut t: bool) {
    match ::libcc2rs::catch::<()>(&["PKc", "..."], || unsafe {
        if t {
            ::libcc2rs::throw_unsafe(
                Box::leak(Box::new(c"text".as_ptr())) as *mut *const libc::c_char,
                "const char *",
                [
                    ("PKc", |__p| Box::new(__p)),
                    ("PKv", |__p| {
                        Box::new(Box::into_raw(Box::new((*__p) as *const ::libc::c_void)))
                    }),
                ],
            );
        }
        __return.write(
            std::slice::from_raw_parts(
                c"ok".as_ptr(),
                (0..).take_while(|&i| *(c"ok".as_ptr()).add(i) != 0).count() + 1,
            )
            .to_vec(),
        );
        return ::libcc2rs::Flow::Return(());
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Ok(::libcc2rs::Flow::Return(__value)) => {
            return __value;
        }
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut *const libc::c_char>("PKc") {
                ::libcc2rs::rethrow();
            } else {
                match ::libcc2rs::catch::<()>(&["PKc", "..."], || unsafe {
                    libcc2rs::unexpected();
                    ::libcc2rs::Flow::Next
                }) {
                    Ok(::libcc2rs::Flow::Next) => {}
                    Err(__caught) => {
                        if let Some(__thrown) = __caught.get::<*mut *const libc::c_char>("PKc") {
                            ::libcc2rs::rethrow();
                        } else {
                            libcc2rs::terminate();
                        }
                    }
                    _ => unreachable!(),
                };
            }
        }
        _ => unreachable!(),
    };
    panic!("ub: non-void function does not return a value")
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct M {
    __empty: EmptyObject,
}
impl M {
    pub unsafe fn constructor_1(this: *mut Self, mut i: i32) {
        if i != 0 {
            ::libcc2rs::throw_unsafe(
                Box::leak(Box::new(i)) as *mut i32,
                "int",
                [("i", |__p| Box::new(__p))],
            );
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct C {
    pub m: M,
}
impl C {
    pub unsafe fn constructor_1(this: *mut Self, mut i: i32) {
        match ::libcc2rs::catch::<()>(&["i", "..."], || unsafe {
            M::constructor_1(&raw mut (*this).m, i);
            libc::printf(c"C\n".as_ptr() as *const libc::c_char);
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                if let Some(__thrown) = __caught.get::<*mut i32>("i") {
                    ::libcc2rs::rethrow();
                    ::libcc2rs::rethrow();
                } else {
                    match ::libcc2rs::catch::<()>(&["i", "..."], || unsafe {
                        libcc2rs::unexpected();
                        ::libcc2rs::Flow::Next
                    }) {
                        Ok(::libcc2rs::Flow::Next) => {}
                        Err(__caught) => {
                            if let Some(__thrown) = __caught.get::<*mut i32>("i") {
                                ::libcc2rs::rethrow();
                            } else {
                                libcc2rs::terminate();
                            }
                        }
                        _ => unreachable!(),
                    };
                    ::libcc2rs::rethrow();
                }
            }
            _ => unreachable!(),
        }
    }
    pub unsafe fn none(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut C;
        match ::libcc2rs::catch::<()>(&["..."], || unsafe {
            ::libcc2rs::throw_unsafe(
                Box::leak(Box::new(2)) as *mut i32,
                "int",
                [("i", |__p| Box::new(__p))],
            );
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                match ::libcc2rs::catch::<()>(&["..."], || unsafe {
                    libcc2rs::unexpected();
                    ::libcc2rs::Flow::Next
                }) {
                    Ok(::libcc2rs::Flow::Next) => {}
                    Err(__caught) => {
                        libcc2rs::terminate();
                    }
                    _ => unreachable!(),
                };
            }
            _ => unreachable!(),
        };
    }
}
pub unsafe fn to_two_5() {
    match ::libcc2rs::catch::<()>(&["3One"], || unsafe {
        ::libcc2rs::rethrow();
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut One>("3One") {
                ::libcc2rs::throw_unsafe(
                    {
                        let __p: *mut Two = Box::leak(Box::new(<Two>::zero_init()));
                        Two::constructor_1(__p, 7);
                        __p
                    },
                    "Two",
                    [("3Two", |__p| Box::new(__p))],
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn to_str_6() {
    ::libcc2rs::throw_unsafe(
        Box::leak(Box::new(c"other".as_ptr())) as *mut *const libc::c_char,
        "const char *",
        [
            ("PKc", |__p| Box::new(__p)),
            ("PKv", |__p| {
                Box::new(Box::into_raw(Box::new((*__p) as *const ::libc::c_void)))
            }),
        ],
    );
}
pub unsafe fn tmpl_7(mut t: f64) {
    match ::libcc2rs::catch::<()>(&["d", "..."], || unsafe {
        ::libcc2rs::throw_unsafe(
            Box::leak(Box::new(t)) as *mut f64,
            "double",
            [("d", |__p| Box::new(__p))],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut f64>("d") {
                ::libcc2rs::rethrow();
            } else {
                match ::libcc2rs::catch::<()>(&["d", "..."], || unsafe {
                    libcc2rs::unexpected();
                    ::libcc2rs::Flow::Next
                }) {
                    Ok(::libcc2rs::Flow::Next) => {}
                    Err(__caught) => {
                        if let Some(__thrown) = __caught.get::<*mut f64>("d") {
                            ::libcc2rs::rethrow();
                        } else {
                            libcc2rs::terminate();
                        }
                    }
                    _ => unreachable!(),
                };
            }
        }
        _ => unreachable!(),
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut old: Option<unsafe fn()> =
        libcc2rs::set_unexpected::<Option<unsafe fn()>>(Some(to_two_5 as unsafe fn()));
    match ::libcc2rs::catch::<()>(&["3Two"], || unsafe {
        one_0();
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut Two>("3Two") {
                let t: *mut Two = __thrown;
                libc::printf(c"two %d\n".as_ptr() as *const libc::c_char, (*t).v);
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["3Two"], || unsafe {
        three_1();
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut Two>("3Two") {
                let t: *mut Two = __thrown;
                libc::printf(c"two %d\n".as_ptr() as *const libc::c_char, (*t).v);
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["i"], || unsafe {
        value_3(3);
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut i32>("i") {
                let mut i: i32 = *__thrown;
                libc::printf(c"int %d\n".as_ptr() as *const libc::c_char, i);
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    {
        temporary!(__tmp_0: Vec<libc::c_char> = ZeroInitialization::zero_init());
        libc::printf(
            c"%d %s\n".as_ptr() as *const libc::c_char,
            value_3(0),
            (*temporary!(__tmp_0, str_4(&raw mut __tmp_0, false,))).as_ptr(),
        )
    };
    match ::libcc2rs::catch::<()>(&["PKc"], || unsafe {
        {
            temporary!(__tmp_1: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_1, str_4(&raw mut __tmp_1, true,));
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut *const libc::c_char>("PKc") {
                let mut s: *const libc::c_char = *__thrown;
                libc::printf(c"%s\n".as_ptr() as *const libc::c_char, s);
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["i"], || unsafe {
        object!(c, C::constructor_1(0));
        object!(d, C::constructor_1(4));
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut i32>("i") {
                let mut i: i32 = *__thrown;
                libc::printf(c"int %d\n".as_ptr() as *const libc::c_char, i);
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["d"], || unsafe {
        tmpl_7(2.5_f64);
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut f64>("d") {
                let mut d: f64 = *__thrown;
                libc::printf(c"%g\n".as_ptr() as *const libc::c_char, d);
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    libcc2rs::set_unexpected::<Option<unsafe fn()>>(Some(to_str_6 as unsafe fn()));
    match ::libcc2rs::catch::<()>(&["St13bad_exception"], || unsafe {
        bad_2();
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_bad_exception>("St13bad_exception") {
                libc::printf(c"bad\n".as_ptr() as *const libc::c_char);
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        ((libcc2rs::get_unexpected::<Option<unsafe fn()>>()) == (Some(to_str_6 as unsafe fn())))
            as i32,
    );
    libcc2rs::set_terminate::<Option<unsafe fn()>>(Some(|| unsafe {
        libc::printf(c"terminate\n".as_ptr() as *const libc::c_char);
        libc::fflush(c_stdout());
        libcc2rs::cpp2rust_quick_exit(0);
    }));
    {
        temporary!(__tmp_2: C = ZeroInitialization::zero_init());
        C::none(LvalueRef::bind(
            &mut (*(temporary!(__tmp_2, C::constructor_1(&raw mut __tmp_2, 0)))),
        ))
    };
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
