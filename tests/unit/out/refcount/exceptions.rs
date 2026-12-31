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
#[derive(Clone, CppRecord, VaArg, TriviallyDefaultConstructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct G {
    #[offset(0)]
    #[byte_size(8)]
    pub n: Ptr<i8>,
}
impl Destructible for G {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        printf!(b"~%s\n", this.with(|__s| __s.n.clone()));
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct Base {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<Base_VTable>,
    #[offset(8)]
    pub v: i32,
}
pub struct Base_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<Base>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<Base>),
    pub __destroy: fn(Ptr<Base>),
    pub id: fn(LvalueRef<Const<Base>>) -> i32,
}
impl Base {
    const __VTABLE_0: Base_VTable = Base_VTable {
        __type: TypeInfo::of::<Base>(c"4Base"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Base>() {
                return Some(Box::new(__p.clone()));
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
        id: |__this| Base::id(LvalueRef::bind(__this.const_cast())),
    };
    pub fn id_virtual(this: LvalueRef<Const<Base>>) -> i32 {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().id;
        __f(this)
    }
}
impl Polymorphic for Base {
    fn dynamic_cast<__D: 'static>(__p: Ptr<Base>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl Base {
    fn delete_virtual(__p: Ptr<Base>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Base {
    fn destroy_virtual(this: LvalueRef<Base>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Base {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, __vptr).write(VPtr::new(&Base::__VTABLE_0));
        field!(this, v).write(v);
    }
    pub fn id(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return 1;
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<Base>>) {
        let o = o.const_cast();
        field!(this, __vptr).write(VPtr::new(&Base::__VTABLE_0));
        field!(this, v).write((o.with(|__s| __s.v) + 100));
        printf!(b"copy\n");
    }
}
impl Destructible for Base {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&Base::__VTABLE_0));
        printf!(b"~Base %d\n", this.with(|__s| __s.v));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct Derived {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: Base,
    #[offset(16)]
    #[byte_size(8)]
    pub g: G,
}
impl Derived {
    const __VTABLE_0: Base_VTable = Base_VTable {
        __type: TypeInfo::of::<Derived>(c"7Derived"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<Derived>(offset_of_field!(Derived, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Derived>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<Base>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<Derived>(offset_of_field!(Derived, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<Derived>(offset_of_field!(Derived, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        id: |__this| {
            Derived::id(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<Derived>(offset_of_field!(Derived, __base)),
            ))
        },
    };
    pub fn id_virtual(this: LvalueRef<Const<Derived>>) -> i32 {
        Base::id_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<Base> for Derived {
    fn upcast(__p: Ptr<Derived>) -> Ptr<Base> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<Derived> for Base {
    fn downcast(__p: Ptr<Base>) -> Ptr<Derived> {
        (__p).map_non_null(|__p| __p.derived_ptr::<Derived>(offset_of_field!(Derived, __base)))
    }
}
impl Polymorphic for Derived {
    fn dynamic_cast<__D: 'static>(__p: Ptr<Derived>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl Derived {
    fn delete_virtual(__p: Ptr<Derived>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Derived {
    fn destroy_virtual(this: LvalueRef<Derived>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Derived {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        Base::constructor_1(field_ptr!(this, __base), v);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&Derived::__VTABLE_0));
        field!(this, g).write(G {
            n: Ptr::<i8>::from_string_literal(b"Derived.g"),
        });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, g)));
            }
        });
    }
    pub fn id(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return 2;
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<Derived>>) {
        let _a0 = _a0.const_cast();
        Base::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&Derived::__VTABLE_0));
        field!(this, g).write(_a0.with(|__s| __s.g.clone()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, g)));
            }
        });
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<Derived>) {
        let _a0 = _a0.as_pointer();
        Base::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&Derived::__VTABLE_0));
        field!(this, g).write({ (*_a0.upgrade().deref()).g.clone() });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, g)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
#[byte_size(16)]
pub struct Member {
    #[offset(0)]
    #[byte_size(8)]
    pub a: G,
    #[offset(8)]
    #[byte_size(8)]
    pub b: G,
}
impl Member {
    pub fn constructor_1(this: Ptr<Self>, mut t: bool) {
        field!(this, a).write(G {
            n: Ptr::<i8>::from_string_literal(b"a"),
        });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, a)));
            }
        });
        field!(this, b).write(G {
            n: Ptr::<i8>::from_string_literal(b"b"),
        });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, b)));
            }
        });
        if t {
            ::libcc2rs::throw(Ptr::alloc(7), "int", [("i", |__p| Box::new(__p))]);
        }
        printf!(b"made\n");
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
#[byte_size(8)]
pub struct Deleg {
    #[offset(0)]
    #[byte_size(8)]
    pub a: G,
}
impl Deleg {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, a).write(G {
            n: Ptr::<i8>::from_string_literal(b"da"),
        });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, a)));
            }
        });
    }
    pub fn constructor_2(this: Ptr<Self>, mut _a0: i32) {
        Deleg::constructor_1(this.clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone()));
            }
        });
        ::libcc2rs::throw(
            Ptr::alloc(('c' as i8)),
            "char",
            [("c", |__p| Box::new(__p))],
        );
    }
}
pub fn f_0(mut k: i32) -> i32 {
    let g: Value<G> = Rc::new(RefCell::new(G {
        n: Ptr::<i8>::from_string_literal(b"f"),
    }));
    let _dtor_g = DestroyGuard::new(&g);
    switch!(match k {
        __v if __v == 0 => {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<Derived as ZeroInitialization>::zero_init());
                    Derived::constructor_1(__p.clone(), 5);
                    __p
                },
                "Derived",
                [
                    ("7Derived", |__p| Box::new(__p)),
                    ("4Base", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                ],
            );
        }
        __v if __v == 1 => {
            ::libcc2rs::throw(
                Ptr::alloc(Ptr::<i8>::from_string_literal(b"text")),
                "const char *",
                [
                    ("PKc", |__p| Box::new(__p)),
                    ("PKv", |__p| Box::new(Ptr::alloc(__p.read().to_any()))),
                ],
            );
        }
        __v if __v == 2 => {
            ::libcc2rs::throw(Ptr::alloc(2.5_f64), "double", [("d", |__p| Box::new(__p))]);
        }
        __v if __v == 3 => {
            {
                d_1_guard.init(|| {
                    let __static: Value<Derived> = Rc::new(RefCell::new({
                        let __v: Value<Derived> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        Derived::constructor_1(__v.as_pointer(), 9);
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    }));
                    libcc2rs::put_static_value(__static);
                    let _ = d_1.with(|_| ());
                });
                ::libcc2rs::throw(
                    Ptr::alloc((d_1.with(|v| v.as_pointer()))),
                    "Derived *",
                    [
                        ("P7Derived", |__p| Box::new(__p)),
                        ("PK7Derived", |__p| Box::new(Ptr::alloc(__p.read()))),
                        ("P4Base", |__p| {
                            Box::new(Ptr::alloc(
                                (__p.read()).map_non_null(|__p| field_ptr!(__p, __base)),
                            ))
                        }),
                        ("PK4Base", |__p| {
                            Box::new(Ptr::alloc(
                                (__p.read()).map_non_null(|__p| field_ptr!(__p, __base)),
                            ))
                        }),
                        ("Pv", |__p| Box::new(Ptr::alloc(__p.read().to_any()))),
                        ("PKv", |__p| Box::new(Ptr::alloc(__p.read().to_any()))),
                    ],
                );
            }
        }
        __v if __v == 4 => {
            {
                object!(m, Member::constructor_1(true));
                break;
            }
        }
        __v if __v == 5 => {
            {
                object!(d, Deleg::constructor_2(1));
                break;
            }
        }
        __v if __v == 6 => {
            {
                object!(m, Member::constructor_1(false));
                break;
            }
        }
        _ => {}
    });
    return k;
}
thread_local!(
    static d_1: Value<Derived> = {
        let __static: Value<Derived> = libcc2rs::take_static_value();
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                d_1.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
static d_1_guard: libcc2rs::StaticGuard = libcc2rs::StaticGuard::new();
pub fn g_2(mut k: i32) -> i32 {
    {
        let mut i: i32 = 0;
        'loop_: while (i < 3) {
            'for_body: {
                match ::libcc2rs::catch::<i32>(&["i"], || {
                    if (i == k) {
                        return ::libcc2rs::Flow::Return((i * 10));
                    }
                    if (i == 0) {
                        return ::libcc2rs::Flow::Continue;
                    }
                    if (k == 9) && (i == 1) {
                        return ::libcc2rs::Flow::Break;
                    }
                    if (k == 8) {
                        ::libcc2rs::throw(Ptr::alloc(i), "int", [("i", |__p| Box::new(__p))]);
                    };
                    ::libcc2rs::Flow::Next
                }) {
                    Ok(::libcc2rs::Flow::Next) => {}
                    Ok(::libcc2rs::Flow::Return(__value)) => {
                        return __value;
                    }
                    Ok(::libcc2rs::Flow::Break) => {
                        break 'loop_;
                    }
                    Ok(::libcc2rs::Flow::Continue) => {
                        break 'for_body;
                    }
                    Err(__caught) => {
                        if let Some(__thrown) = __caught.get::<Ptr<i32>>("i") {
                            let mut e: i32 = (__thrown.read());
                            printf!(b"loop %d\n", e);
                            if (e == 2) {
                                return -2_i32;
                            }
                        } else {
                            unreachable!()
                        }
                    }
                    _ => unreachable!(),
                };
            }
            i.postfix_inc();
        }
    }
    return -1_i32;
}
pub fn nested_3() {
    match ::libcc2rs::catch::<()>(&["4Base"], || {
        match ::libcc2rs::catch::<()>(&["7Derived"], || {
            ({ f_0(0) });
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                if let Some(__thrown) = __caught.get::<Ptr<Derived>>("7Derived") {
                    let d: Ptr<Derived> = (__thrown).clone();
                    printf!(
                        b"inner %d\n",
                        ({ Derived::id_virtual(LvalueRef::bind((d).clone()),) })
                    );
                    ::libcc2rs::rethrow();
                } else {
                    unreachable!()
                }
            }
            _ => unreachable!(),
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<Base>>("4Base") {
                let b: Ptr<Base> = (__thrown).clone();
                printf!(
                    b"outer %d %d\n",
                    ({ Base::id_virtual(LvalueRef::bind((b).clone()),) }),
                    b.with(|__s| __s.v)
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["..."], || {
        match ::libcc2rs::catch::<()>(&["i"], || {
            ({ f_0(2) });
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                if let Some(__thrown) = __caught.get::<Ptr<i32>>("i") {
                    printf!(b"no\n");
                } else {
                    unreachable!()
                }
            }
            _ => unreachable!(),
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            printf!(b"any\n");
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["i"], || {
        match ::libcc2rs::catch::<()>(&["i"], || {
            ::libcc2rs::throw(Ptr::alloc(1), "int", [("i", |__p| Box::new(__p))]);
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                if let Some(__thrown) = __caught.get::<Ptr<i32>>("i") {
                    let mut a: i32 = (__thrown.read());
                    ::libcc2rs::throw(Ptr::alloc((a + 1)), "int", [("i", |__p| Box::new(__p))]);
                } else {
                    unreachable!()
                }
            }
            _ => unreachable!(),
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<i32>>("i") {
                let mut b: i32 = (__thrown.read());
                printf!(b"%d\n", b);
            } else {
                unreachable!()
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
    {
        let mut k: i32 = 0;
        'loop_: while (k < 8) {
            'for_body: {
                match ::libcc2rs::catch::<()>(&["4Base", "PKc", "d", "PK4Base", "i", "..."], || {
                    printf!(b"f %d\n", ({ f_0(k,) }));
                    ::libcc2rs::Flow::Next
                }) {
                    Ok(::libcc2rs::Flow::Next) => {}
                    Err(__caught) => {
                        if let Some(__thrown) = __caught.get::<Ptr<Base>>("4Base") {
                            let b: Ptr<Base> = (__thrown).clone();
                            printf!(
                                b"base %d %d\n",
                                ({ Base::id_virtual(LvalueRef::bind((b).clone()),) }),
                                b.with(|__s| __s.v)
                            );
                        } else if let Some(__thrown) = __caught.get::<Ptr<Ptr<i8>>>("PKc") {
                            let mut s: Ptr<i8> = (__thrown.read());
                            printf!(b"str %s\n", (s).clone());
                        } else if let Some(__thrown) = __caught.get::<Ptr<f64>>("d") {
                            let mut d: f64 = (__thrown.read());
                            printf!(b"dbl %g\n", d);
                        } else if let Some(__thrown) = __caught.get::<Ptr<Ptr<Base>>>("PK4Base") {
                            let mut p: Ptr<Base> = (__thrown.read());
                            printf!(
                                b"ptr %d %d\n",
                                ({ Base::id_virtual(LvalueRef::bind((p).clone()),) }),
                                p.with(|__s| __s.v)
                            );
                        } else if let Some(__thrown) = __caught.get::<Ptr<i32>>("i") {
                            let mut i: i32 = (__thrown.read());
                            printf!(b"int %d\n", i);
                        } else {
                            printf!(b"...\n");
                        }
                    }
                    _ => unreachable!(),
                };
            }
            k.postfix_inc();
        }
    }
    match ::libcc2rs::catch::<()>(&["4Base"], || {
        ({ f_0(0) });
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<Base>>("4Base") {
                object!(b, Base::constructor_2(LvalueRef::bind((__thrown).clone())));
                printf!(
                    b"sliced %d %d\n",
                    ({ Base::id_virtual(LvalueRef::bind(b.as_pointer()),) }),
                    { (*b.borrow()).v }
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    {
        temporary!(__tmp_1: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..5).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_0: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1: Ptr<CxxInitializerList<i32>> = temporary!(
            __tmp_0 = Rc::new(RefCell::new(CxxInitializerList::new(
                (temporary!(__tmp_1 = Rc::new(RefCell::new(Box::<[_]>::from([0, 1, 2, 8, 9,]))))
                    .decay()),
                5
            )))
        );
        let __begin1: Value<Ptr<i32>> =
            Rc::new(RefCell::new(({ (*__range1.upgrade().deref()).begin() })));
        let __end1: Value<Ptr<i32>> =
            Rc::new(RefCell::new(({ (*__range1.upgrade().deref()).end() })));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut k: i32 = ((*__begin1.borrow()).read());
            printf!(b"g %d\n", ({ g_2(k,) }));
        }
    }
    ({ nested_3() });
    0
}
pub fn __cpp2rust_init_globals() {}
