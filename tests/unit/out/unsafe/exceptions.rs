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
#[derive(Clone, VaArg, CppRecord, TriviallyDefaultConstructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct G {
    pub n: *const libc::c_char,
}
impl Destructible for G {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut G);
        libc::printf(c"~%s\n".as_ptr() as *const libc::c_char, ((*this).n));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Base {
    pub __vptr: VPtr<Base_VTable>,
    pub v: i32,
}
pub struct Base_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut Base, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut Base),
    pub __destroy: unsafe fn(*mut Base),
    pub id: unsafe fn(LvalueRef<Const<Base>>) -> i32,
}
impl Base {
    const __VTABLE_0: Base_VTable = Base_VTable {
        __type: TypeInfo::of::<Base>(c"4Base"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Base>() {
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
        id: |__this| unsafe { Base::id(LvalueRef::bind((__this.as_ptr() as *const Base))) },
    };
    pub unsafe fn id_virtual(this: LvalueRef<Const<Base>>) -> i32 {
        let __f = (*(this.as_ptr() as *const Base)).__vptr.get().id;
        __f(this)
    }
}
impl Polymorphic for Base {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut Base) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut Base);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl Base {
    unsafe fn delete_virtual(__p: *mut Base) {
        let __p = (__p as *mut Base);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Base {
    unsafe fn destroy_virtual(this: LvalueRef<Base>) {
        let __p = (this.as_ptr() as *mut Base);
        let __p = (__p as *mut Base);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Base {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).__vptr).write(VPtr::new(&Base::__VTABLE_0));
        (&raw mut (*this).v).write(v);
    }
    pub unsafe fn id(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const Base);
        return 1;
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<Base>>) {
        let o = (o.as_ptr() as *const Base);
        (&raw mut (*this).__vptr).write(VPtr::new(&Base::__VTABLE_0));
        (&raw mut (*this).v).write((((*o).v) + (100)));
        libc::printf(c"copy\n".as_ptr() as *const libc::c_char);
    }
}
impl Destructible for Base {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut Base);
        (&raw mut (*this).__vptr).write(VPtr::new(&Base::__VTABLE_0));
        libc::printf(c"~Base %d\n".as_ptr() as *const libc::c_char, ((*this).v));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct Derived {
    pub __base: Base,
    pub g: G,
}
impl Derived {
    const __VTABLE_0: Base_VTable = Base_VTable {
        __type: TypeInfo::of::<Derived>(c"7Derived"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, Derived, __base) as *mut Derived);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Derived>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Base>() {
                return (base_ptr!(__p, __base) as *mut Base).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, Derived, __base) as *mut Derived);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, Derived, __base) as *mut Derived);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        id: |__this| unsafe {
            Derived::id(LvalueRef::bind(
                (derived_ptr!((__this.as_ptr() as *const Base), Derived, __base) as *const Derived),
            ))
        },
    };
    pub unsafe fn id_virtual(this: LvalueRef<Const<Derived>>) -> i32 {
        Base::id_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *const Derived), __base) as *const Base),
        ))
    }
}
impl Upcast<Base> for Derived {
    unsafe fn upcast(__p: *mut Derived) -> *mut Base {
        (base_ptr!(__p, __base) as *mut Base)
    }
}
impl Downcast<Derived> for Base {
    unsafe fn downcast(__p: *mut Base) -> *mut Derived {
        (derived_ptr!(__p, Derived, __base) as *mut Derived)
    }
}
impl Polymorphic for Derived {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut Derived) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut Base);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl Derived {
    unsafe fn delete_virtual(__p: *mut Derived) {
        let __p = (base_ptr!(__p, __base) as *mut Base);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Derived {
    unsafe fn destroy_virtual(this: LvalueRef<Derived>) {
        let __p = (this.as_ptr() as *mut Derived);
        let __p = (base_ptr!(__p, __base) as *mut Base);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Derived {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        Base::constructor_1(&raw mut (*this).__base, v);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Derived::__VTABLE_0));
        (&raw mut (*this).g).write(G {
            n: c"Derived.g".as_ptr(),
        });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).g));
            }
        });
    }
    pub unsafe fn id(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const Derived);
        return 2;
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<Derived>>) {
        let _a0 = (_a0.as_ptr() as *const Derived);
        Base::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Derived::__VTABLE_0));
        (&raw mut (*this).g).write((*_a0).g.clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).g));
            }
        });
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<Derived>) {
        let _a0 = (_a0.as_ptr() as *mut Derived);
        Base::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Derived::__VTABLE_0));
        (&raw mut (*this).g).write((*_a0).g.clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).g));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
pub struct Member {
    pub a: G,
    pub b: G,
}
impl Member {
    pub unsafe fn constructor_1(this: *mut Self, mut t: bool) {
        (&raw mut (*this).a).write(G { n: c"a".as_ptr() });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).a));
            }
        });
        (&raw mut (*this).b).write(G { n: c"b".as_ptr() });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).b));
            }
        });
        if t {
            ::libcc2rs::throw_unsafe(
                (Box::leak(Box::new(7)) as *mut i32),
                "int",
                [("i", |__p| Box::new(__p))],
            );
        }
        libc::printf(c"made\n".as_ptr() as *const libc::c_char);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
pub struct Deleg {
    pub a: G,
}
impl Deleg {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).a).write(G { n: c"da".as_ptr() });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).a));
            }
        });
    }
    pub unsafe fn constructor_2(this: *mut Self, mut _a0: i32) {
        Deleg::constructor_1(this);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
        ::libcc2rs::throw_unsafe(
            (Box::leak(Box::new(('c' as libc::c_char))) as *mut libc::c_char),
            "char",
            [("c", |__p| Box::new(__p))],
        );
    }
}
pub unsafe fn f_0(mut k: i32) -> i32 {
    let mut g: G = G { n: c"f".as_ptr() };
    let _dtor_g = DestroyGuard::new(&raw mut g);
    switch!(match k {
        __v if __v == 0 => {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut Derived = Box::leak(Box::new(<Derived>::zero_init()));
                    Derived::constructor_1(__p, 5);
                    __p
                },
                "Derived",
                [
                    ("7Derived", |__p| Box::new(__p)),
                    ("4Base", |__p| {
                        Box::new((base_ptr!(__p, __base) as *mut Base))
                    }),
                ],
            );
        }
        __v if __v == 1 => {
            ::libcc2rs::throw_unsafe(
                (Box::leak(Box::new(c"text".as_ptr())) as *mut *const libc::c_char),
                "const char *",
                [
                    ("PKc", |__p| Box::new(__p)),
                    ("PKv", |__p| {
                        Box::new(Box::into_raw(Box::new((*__p) as *const ::libc::c_void)))
                    }),
                ],
            );
        }
        __v if __v == 2 => {
            ::libcc2rs::throw_unsafe(
                (Box::leak(Box::new(2.5_f64)) as *mut f64),
                "double",
                [("d", |__p| Box::new(__p))],
            );
        }
        __v if __v == 3 => {
            {
                d_1_guard.init_unsafe(|| unsafe {
                    let __static: Derived = {
                        let mut __v: Derived = ZeroInitialization::zero_init();
                        Derived::constructor_1(&raw mut __v, 9);
                        __v
                    };
                    libcc2rs::put_static_value(__static);
                    std::cell::LazyCell::force(&*&raw const d_1);
                });
                ::libcc2rs::throw_unsafe(
                    (Box::leak(Box::new(
                        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut d_1))
                            as *mut Derived),
                    )) as *mut *mut Derived),
                    "Derived *",
                    [
                        ("P7Derived", |__p| Box::new(__p)),
                        ("PK7Derived", |__p| {
                            Box::new(Box::into_raw(Box::new((*__p) as *const Derived)))
                        }),
                        ("P4Base", |__p| {
                            Box::new(Box::into_raw(Box::new(
                                (base_ptr!((*__p), __base) as *mut Base) as *mut Base,
                            )))
                        }),
                        ("PK4Base", |__p| {
                            Box::new(Box::into_raw(Box::new(
                                (base_ptr!((*__p), __base) as *mut Base) as *const Base,
                            )))
                        }),
                        ("Pv", |__p| {
                            Box::new(Box::into_raw(Box::new((*__p) as *mut ::libc::c_void)))
                        }),
                        ("PKv", |__p| {
                            Box::new(Box::into_raw(Box::new((*__p) as *const ::libc::c_void)))
                        }),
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
static mut d_1: std::cell::LazyCell<Derived> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: Derived = libcc2rs::take_static_value();
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                std::cell::LazyCell::force_mut(&mut *&raw mut d_1),
            ))
        });
        __static
    }
});
static d_1_guard: libcc2rs::StaticGuard = libcc2rs::StaticGuard::new();
pub unsafe fn g_2(mut k: i32) -> i32 {
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (3)) {
            'for_body: {
                match ::libcc2rs::catch::<i32>(&["i"], || unsafe {
                    if ((i) == (k)) {
                        return ::libcc2rs::Flow::Return(((i) * (10)));
                    }
                    if ((i) == (0)) {
                        return ::libcc2rs::Flow::Continue;
                    }
                    if ((k) == (9)) && ((i) == (1)) {
                        return ::libcc2rs::Flow::Break;
                    }
                    if ((k) == (8)) {
                        ::libcc2rs::throw_unsafe(
                            (Box::leak(Box::new(i)) as *mut i32),
                            "int",
                            [("i", |__p| Box::new(__p))],
                        );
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
                        if let Some(__thrown) = __caught.get::<*mut i32>("i") {
                            let mut e: i32 = (*__thrown);
                            libc::printf(c"loop %d\n".as_ptr() as *const libc::c_char, (e));
                            if ((e) == (2)) {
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
pub unsafe fn nested_3() {
    match ::libcc2rs::catch::<()>(&["4Base"], || unsafe {
        match ::libcc2rs::catch::<()>(&["7Derived"], || unsafe {
            f_0(0);
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                if let Some(__thrown) = __caught.get::<*mut Derived>("7Derived") {
                    let d: *const Derived = __thrown;
                    libc::printf(
                        c"inner %d\n".as_ptr() as *const libc::c_char,
                        (Derived::id_virtual(LvalueRef::bind(&raw const (*d)))),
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
            if let Some(__thrown) = __caught.get::<*mut Base>("4Base") {
                let b: *mut Base = __thrown;
                libc::printf(
                    c"outer %d %d\n".as_ptr() as *const libc::c_char,
                    (Base::id_virtual(LvalueRef::bind(&raw const (*b)))),
                    ((*b).v),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["..."], || unsafe {
        match ::libcc2rs::catch::<()>(&["i"], || unsafe {
            f_0(2);
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                if let Some(__thrown) = __caught.get::<*mut i32>("i") {
                    libc::printf(c"no\n".as_ptr() as *const libc::c_char);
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
            libc::printf(c"any\n".as_ptr() as *const libc::c_char);
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["i"], || unsafe {
        match ::libcc2rs::catch::<()>(&["i"], || unsafe {
            ::libcc2rs::throw_unsafe(
                (Box::leak(Box::new(1)) as *mut i32),
                "int",
                [("i", |__p| Box::new(__p))],
            );
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                if let Some(__thrown) = __caught.get::<*mut i32>("i") {
                    let mut a: i32 = (*__thrown);
                    ::libcc2rs::throw_unsafe(
                        (Box::leak(Box::new(((a) + (1)))) as *mut i32),
                        "int",
                        [("i", |__p| Box::new(__p))],
                    );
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
            if let Some(__thrown) = __caught.get::<*mut i32>("i") {
                let mut b: i32 = (*__thrown);
                libc::printf(c"%d\n".as_ptr() as *const libc::c_char, (b));
            } else {
                unreachable!()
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
    {
        let mut k: i32 = 0;
        'loop_: while ((k) < (8)) {
            'for_body: {
                match ::libcc2rs::catch::<()>(
                    &["4Base", "PKc", "d", "PK4Base", "i", "..."],
                    || unsafe {
                        libc::printf(c"f %d\n".as_ptr() as *const libc::c_char, (f_0(k)));
                        ::libcc2rs::Flow::Next
                    },
                ) {
                    Ok(::libcc2rs::Flow::Next) => {}
                    Err(__caught) => {
                        if let Some(__thrown) = __caught.get::<*mut Base>("4Base") {
                            let b: *const Base = __thrown;
                            libc::printf(
                                c"base %d %d\n".as_ptr() as *const libc::c_char,
                                (Base::id_virtual(LvalueRef::bind(&raw const (*b)))),
                                ((*b).v),
                            );
                        } else if let Some(__thrown) =
                            __caught.get::<*mut *const libc::c_char>("PKc")
                        {
                            let mut s: *const libc::c_char = (*__thrown);
                            libc::printf(c"str %s\n".as_ptr() as *const libc::c_char, (s));
                        } else if let Some(__thrown) = __caught.get::<*mut f64>("d") {
                            let mut d: f64 = (*__thrown);
                            libc::printf(c"dbl %g\n".as_ptr() as *const libc::c_char, (d));
                        } else if let Some(__thrown) = __caught.get::<*mut *const Base>("PK4Base") {
                            let mut p: *const Base = (*__thrown);
                            libc::printf(
                                c"ptr %d %d\n".as_ptr() as *const libc::c_char,
                                (Base::id_virtual(LvalueRef::bind(&raw const (*p)))),
                                ((*p).v),
                            );
                        } else if let Some(__thrown) = __caught.get::<*mut i32>("i") {
                            let mut i: i32 = (*__thrown);
                            libc::printf(c"int %d\n".as_ptr() as *const libc::c_char, (i));
                        } else {
                            libc::printf(c"...\n".as_ptr() as *const libc::c_char);
                        }
                    }
                    _ => unreachable!(),
                };
            }
            k.postfix_inc();
        }
    }
    match ::libcc2rs::catch::<()>(&["4Base"], || unsafe {
        f_0(0);
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut Base>("4Base") {
                object!(b, Base::constructor_2(LvalueRef::bind(__thrown)));
                libc::printf(
                    c"sliced %d %d\n".as_ptr() as *const libc::c_char,
                    (Base::id_virtual(LvalueRef::bind(&raw const b))),
                    (b.v),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    {
        temporary!(__tmp_1: [ i32 ; 5] = ZeroInitialization::zero_init());
        temporary!(__tmp_0: CxxInitializerList<i32> = ZeroInitialization::zero_init());
        let __range1: *mut CxxInitializerList<i32> = temporary!(
            __tmp_0 =
                CxxInitializerList::new((temporary!(__tmp_1 = [0, 1, 2, 8, 9,]) as *const i32), 5)
        );
        let mut __begin1: *const i32 = (*__range1).begin();
        let mut __end1: *const i32 = (*__range1).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut k: i32 = (*__begin1);
            libc::printf(c"g %d\n".as_ptr() as *const libc::c_char, (g_2(k)));
        }
    }
    nested_3();
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
