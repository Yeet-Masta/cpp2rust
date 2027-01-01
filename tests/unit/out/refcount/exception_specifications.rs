extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct std_exception {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std_exception_VTable>,
}
pub struct std_exception_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<std_exception>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std_exception>),
    pub __destroy: fn(Ptr<std_exception>),
    pub what: fn(LvalueRef<Const<std_exception>>) -> Ptr<i8>,
}
impl std_exception {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_exception>(c"St9exception"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| std_exception::what(LvalueRef::bind(__this.const_cast())),
    };
    pub fn what_virtual(this: LvalueRef<Const<std_exception>>) -> Ptr<i8> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().what;
        __f(this)
    }
}
impl std_exception {
    fn delete_virtual(__p: Ptr<std_exception>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_exception {
    fn destroy_virtual(this: LvalueRef<std_exception>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_exception {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_exception>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"std::exception");
    }
}
impl Destructible for std_exception {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct std_bad_exception {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_exception,
}
impl std_bad_exception {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_exception>(c"St13bad_exception"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_bad_exception>(offset_of_field!(std_bad_exception, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_bad_exception>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std_bad_exception>(offset_of_field!(std_bad_exception, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_bad_exception>(offset_of_field!(std_bad_exception, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_bad_exception::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_bad_exception>(offset_of_field!(std_bad_exception, __base)),
            ))
        },
    };
    pub fn what_virtual(this: LvalueRef<Const<std_bad_exception>>) -> Ptr<i8> {
        std_exception::what_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std_bad_exception {
    fn delete_virtual(__p: Ptr<std_bad_exception>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_bad_exception {
    fn destroy_virtual(this: LvalueRef<std_bad_exception>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_bad_exception {
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"std::bad_exception");
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_bad_exception>>) {
        let _a0 = _a0.const_cast();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_exception::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std_bad_exception>) {
        let _a0 = _a0.as_pointer();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_exception::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_exception::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_exception::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct One {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Two {
    #[offset(0)]
    pub v: i32,
}
impl Two {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, v).write(v);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Three {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: Two,
}
impl Three {
    pub fn constructor_1(this: Ptr<Self>) {
        Two::constructor_1(field_ptr!(this, __base), 3);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyDefaultConstructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct Guard {
    #[offset(0)]
    #[byte_size(8)]
    pub n: Ptr<i8>,
}
impl Destructible for Guard {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        printf!(b"~%s\n", field!(this, n).cloned());
    }
}
pub fn one_0() {
    match ::libcc2rs::catch::<()>(&["3Two", "..."], || {
        let g: Value<Guard> = Rc::new(RefCell::new(Guard {
            n: Ptr::<i8>::from_string_literal(b"one"),
        }));
        let _dtor_g = DestroyGuard::new(&g);
        ::libcc2rs::throw(
            Ptr::alloc(<One>::default()),
            "One",
            [("3One", |__p| Box::new(__p))],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<Two>>("3Two") {
                ::libcc2rs::rethrow();
            } else {
                match ::libcc2rs::catch::<()>(&["3Two", "..."], || {
                    libcc2rs::unexpected();
                    ::libcc2rs::Flow::Next
                }) {
                    Ok(::libcc2rs::Flow::Next) => {}
                    Err(__caught) => {
                        if let Some(__thrown) = __caught.get::<Ptr<Two>>("3Two") {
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
pub fn three_1() {
    match ::libcc2rs::catch::<()>(&["3Two", "i", "..."], || {
        ::libcc2rs::throw(
            {
                let __p = Ptr::alloc(<Three as ZeroInitialization>::zero_init());
                Three::constructor_1(__p.clone());
                __p
            },
            "Three",
            [
                ("5Three", |__p| Box::new(__p)),
                ("3Two", |__p| {
                    Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                }),
            ],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<Two>>("3Two") {
                ::libcc2rs::rethrow();
            } else if let Some(__thrown) = __caught.get::<Ptr<i32>>("i") {
                ::libcc2rs::rethrow();
            } else {
                match ::libcc2rs::catch::<()>(&["3Two", "i", "..."], || {
                    libcc2rs::unexpected();
                    ::libcc2rs::Flow::Next
                }) {
                    Ok(::libcc2rs::Flow::Next) => {}
                    Err(__caught) => {
                        if let Some(__thrown) = __caught.get::<Ptr<Two>>("3Two") {
                            ::libcc2rs::rethrow();
                        } else if let Some(__thrown) = __caught.get::<Ptr<i32>>("i") {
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
pub fn bad_2() {
    match ::libcc2rs::catch::<()>(&["St13bad_exception", "..."], || {
        ::libcc2rs::throw(Ptr::alloc(1), "int", [("i", |__p| Box::new(__p))]);
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_bad_exception>>("St13bad_exception") {
                ::libcc2rs::rethrow();
            } else {
                match ::libcc2rs::catch::<()>(&["St13bad_exception", "..."], || {
                    libcc2rs::unexpected();
                    ::libcc2rs::Flow::Next
                }) {
                    Ok(::libcc2rs::Flow::Next) => {}
                    Err(__caught) => {
                        if let Some(__thrown) =
                            __caught.get::<Ptr<std_bad_exception>>("St13bad_exception")
                        {
                            ::libcc2rs::rethrow();
                        } else {
                            ::libcc2rs::throw(
                                {
                                    let __p = Ptr::alloc(
                                        <std_bad_exception as ZeroInitialization>::zero_init(),
                                    );
                                    std_bad_exception::constructor_1(__p.clone());
                                    __p
                                },
                                "std::bad_exception",
                                [
                                    ("St13bad_exception", |__p| Box::new(__p)),
                                    ("St9exception", |__p| {
                                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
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
pub fn value_3(mut x: i32) -> i32 {
    match ::libcc2rs::catch::<i32>(&["i", "..."], || {
        if x != 0 {
            ::libcc2rs::throw(Ptr::alloc(x), "int", [("i", |__p| Box::new(__p))]);
        }
        return ::libcc2rs::Flow::Return(5);
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Ok(::libcc2rs::Flow::Return(__value)) => {
            return __value;
        }
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<i32>>("i") {
                ::libcc2rs::rethrow();
            } else {
                match ::libcc2rs::catch::<()>(&["i", "..."], || {
                    libcc2rs::unexpected();
                    ::libcc2rs::Flow::Next
                }) {
                    Ok(::libcc2rs::Flow::Next) => {}
                    Err(__caught) => {
                        if let Some(__thrown) = __caught.get::<Ptr<i32>>("i") {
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
pub fn str_4(__return: Ptr<Vec<i8>>, mut t: bool) {
    match ::libcc2rs::catch::<()>(&["PKc", "..."], || {
        if t {
            ::libcc2rs::throw(
                Ptr::alloc(Ptr::<i8>::from_string_literal(b"text")),
                "const char *",
                [
                    ("PKc", |__p| Box::new(__p)),
                    ("PKv", |__p| Box::new(Ptr::alloc(__p.read().to_any()))),
                ],
            );
        }
        __return.write({
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"ok")).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
        return ::libcc2rs::Flow::Return(());
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Ok(::libcc2rs::Flow::Return(__value)) => {
            return __value;
        }
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<Ptr<i8>>>("PKc") {
                ::libcc2rs::rethrow();
            } else {
                match ::libcc2rs::catch::<()>(&["PKc", "..."], || {
                    libcc2rs::unexpected();
                    ::libcc2rs::Flow::Next
                }) {
                    Ok(::libcc2rs::Flow::Next) => {}
                    Err(__caught) => {
                        if let Some(__thrown) = __caught.get::<Ptr<Ptr<i8>>>("PKc") {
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct M {}
impl M {
    pub fn constructor_1(this: Ptr<Self>, mut i: i32) {
        if i != 0 {
            ::libcc2rs::throw(Ptr::alloc(i), "int", [("i", |__p| Box::new(__p))]);
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct C {
    #[offset(0)]
    #[byte_size(1)]
    pub m: M,
}
impl C {
    pub fn constructor_1(this: Ptr<Self>, mut i: i32) {
        match ::libcc2rs::catch::<()>(&["i", "..."], || {
            M::constructor_1(field_ptr!(this, m), i);
            printf!(b"C\n");
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                if let Some(__thrown) = __caught.get::<Ptr<i32>>("i") {
                    ::libcc2rs::rethrow();
                    ::libcc2rs::rethrow();
                } else {
                    match ::libcc2rs::catch::<()>(&["i", "..."], || {
                        libcc2rs::unexpected();
                        ::libcc2rs::Flow::Next
                    }) {
                        Ok(::libcc2rs::Flow::Next) => {}
                        Err(__caught) => {
                            if let Some(__thrown) = __caught.get::<Ptr<i32>>("i") {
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
    pub fn none(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        match ::libcc2rs::catch::<()>(&["..."], || {
            ::libcc2rs::throw(Ptr::alloc(2), "int", [("i", |__p| Box::new(__p))]);
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                match ::libcc2rs::catch::<()>(&["..."], || {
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
pub fn to_two_5() {
    match ::libcc2rs::catch::<()>(&["3One"], || {
        ::libcc2rs::rethrow();
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<One>>("3One") {
                ::libcc2rs::throw(
                    {
                        let __p = Ptr::alloc(<Two as ZeroInitialization>::zero_init());
                        Two::constructor_1(__p.clone(), 7);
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
pub fn to_str_6() {
    ::libcc2rs::throw(
        Ptr::alloc(Ptr::<i8>::from_string_literal(b"other")),
        "const char *",
        [
            ("PKc", |__p| Box::new(__p)),
            ("PKv", |__p| Box::new(Ptr::alloc(__p.read().to_any()))),
        ],
    );
}
pub fn tmpl_7(mut t: f64) {
    match ::libcc2rs::catch::<()>(&["d", "..."], || {
        ::libcc2rs::throw(Ptr::alloc(t), "double", [("d", |__p| Box::new(__p))]);
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<f64>>("d") {
                ::libcc2rs::rethrow();
            } else {
                match ::libcc2rs::catch::<()>(&["d", "..."], || {
                    libcc2rs::unexpected();
                    ::libcc2rs::Flow::Next
                }) {
                    Ok(::libcc2rs::Flow::Next) => {}
                    Err(__caught) => {
                        if let Some(__thrown) = __caught.get::<Ptr<f64>>("d") {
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
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut old: FnPtr<fn()> = libcc2rs::set_unexpected(FnPtr::<fn()>::new(to_two_5));
    match ::libcc2rs::catch::<()>(&["3Two"], || {
        {
            one_0()
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<Two>>("3Two") {
                let t: Ptr<Two> = (__thrown).clone();
                printf!(b"two %d\n", field!(t, v).read());
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["3Two"], || {
        {
            three_1()
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<Two>>("3Two") {
                let t: Ptr<Two> = (__thrown).clone();
                printf!(b"two %d\n", field!(t, v).read());
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["i"], || {
        {
            value_3(3)
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<i32>>("i") {
                let mut i: i32 = __thrown.read();
                printf!(b"int %d\n", i);
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    {
        temporary!(__tmp_0: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d %s\n",
            { value_3(0,) },
            temporary!(__tmp_0, { str_4(__tmp_0.as_pointer(), false,) }).decay()
        )
    };
    match ::libcc2rs::catch::<()>(&["PKc"], || {
        {
            temporary!(__tmp_1: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_1, { str_4(__tmp_1.as_pointer(), true,) });
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<Ptr<i8>>>("PKc") {
                let mut s: Ptr<i8> = __thrown.read();
                printf!(b"%s\n", (s).clone());
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["i"], || {
        object!(c, C::constructor_1(0));
        object!(d, C::constructor_1(4));
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<i32>>("i") {
                let mut i: i32 = __thrown.read();
                printf!(b"int %d\n", i);
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["d"], || {
        {
            tmpl_7(2.5_f64)
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<f64>>("d") {
                let mut d: f64 = __thrown.read();
                printf!(b"%g\n", d);
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    libcc2rs::set_unexpected(FnPtr::<fn()>::new(to_str_6));
    match ::libcc2rs::catch::<()>(&["St13bad_exception"], || {
        {
            bad_2()
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_bad_exception>>("St13bad_exception") {
                printf!(b"bad\n");
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    printf!(
        b"%d\n",
        (libcc2rs::get_unexpected::<FnPtr<fn()>>() == FnPtr::<fn()>::new(to_str_6)) as i32
    );
    libcc2rs::set_terminate(FnPtr::<fn()>::new(|| {
        printf!(b"terminate\n");
        libcc2rs::c_fflush(libcc2rs::c_stdout());
        libcc2rs::cpp2rust_quick_exit(0);
    }));
    {
        temporary!(__tmp_2: Value<C > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            C::none(LvalueRef::bind(temporary!(
                __tmp_2,
                C::constructor_1(__tmp_2.as_pointer(), 0)
            )))
        }
    };
    0
}
pub fn __cpp2rust_init_globals() {}
