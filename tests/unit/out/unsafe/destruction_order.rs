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
pub struct A {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct B {
    #[not_assigned]
    pub __vbase_ptr: *mut A,
    pub __vbase: VirtualBase<A>,
}
impl B {
    pub unsafe fn constructor_1(this: *mut Self) {
        Self::constructor_1_base(this, true)
    }
    pub unsafe fn constructor_1_base(this: *mut Self, __complete: bool) {
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            ((*this).__vbase_ptr).write(<A>::default());
        }
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<B>>) {
        Self::constructor_2_base(this, true, _a0)
    }
    pub unsafe fn constructor_2_base(this: *mut Self, __complete: bool, _a0: LvalueRef<Const<B>>) {
        let _a0 = _a0.as_ptr() as *const B;
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            ((*this).__vbase_ptr).write(*(*_a0).__vbase_ptr);
        }
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<B>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub unsafe fn constructor_3_base(this: *mut Self, __complete: bool, _a0: RvalueRef<B>) {
        let _a0 = _a0.as_ptr() as *mut B;
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            ((*this).__vbase_ptr).write(*(*_a0).__vbase_ptr);
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct C {
    #[not_assigned]
    pub __vbase_ptr: *mut A,
    pub __vbase: VirtualBase<A>,
}
impl C {
    pub unsafe fn constructor_1(this: *mut Self) {
        Self::constructor_1_base(this, true)
    }
    pub unsafe fn constructor_1_base(this: *mut Self, __complete: bool) {
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            ((*this).__vbase_ptr).write(<A>::default());
        }
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<C>>) {
        Self::constructor_2_base(this, true, _a0)
    }
    pub unsafe fn constructor_2_base(this: *mut Self, __complete: bool, _a0: LvalueRef<Const<C>>) {
        let _a0 = _a0.as_ptr() as *const C;
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            ((*this).__vbase_ptr).write(*(*_a0).__vbase_ptr);
        }
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<C>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub unsafe fn constructor_3_base(this: *mut Self, __complete: bool, _a0: RvalueRef<C>) {
        let _a0 = _a0.as_ptr() as *mut C;
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            ((*this).__vbase_ptr).write(*(*_a0).__vbase_ptr);
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct D {
    #[not_assigned]
    pub __vbase_ptr: *mut A,
    pub __vbase: VirtualBase<A>,
}
impl D {
    pub unsafe fn constructor_1(this: *mut Self) {
        Self::constructor_1_base(this, true)
    }
    pub unsafe fn constructor_1_base(this: *mut Self, __complete: bool) {
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            ((*this).__vbase_ptr).write(<A>::default());
        }
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<D>>) {
        Self::constructor_2_base(this, true, _a0)
    }
    pub unsafe fn constructor_2_base(this: *mut Self, __complete: bool, _a0: LvalueRef<Const<D>>) {
        let _a0 = _a0.as_ptr() as *const D;
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            ((*this).__vbase_ptr).write(*(*_a0).__vbase_ptr);
        }
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<D>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub unsafe fn constructor_3_base(this: *mut Self, __complete: bool, _a0: RvalueRef<D>) {
        let _a0 = _a0.as_ptr() as *mut D;
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            ((*this).__vbase_ptr).write(*(*_a0).__vbase_ptr);
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct E {
    #[not_assigned]
    pub __vbase_ptr: *mut A,
    #[not_assigned]
    pub __vbase: VirtualBase<A>,
    pub __base: B,
    pub __base_1: C,
    pub __base_2: D,
}
impl E {
    pub unsafe fn constructor_1(this: *mut Self) {
        Self::constructor_1_base(this, true)
    }
    pub unsafe fn constructor_1_base(this: *mut Self, __complete: bool) {
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            ((*this).__vbase_ptr).write(<A>::default());
        }
        (&raw mut (*(&raw mut (*this).__base)).__vbase_ptr).write((*this).__vbase_ptr);
        B::constructor_1_base(&raw mut (*this).__base, false);
        (&raw mut (*(&raw mut (*this).__base_1)).__vbase_ptr).write((*this).__vbase_ptr);
        C::constructor_1_base(&raw mut (*this).__base_1, false);
        (&raw mut (*(&raw mut (*this).__base_2)).__vbase_ptr).write((*this).__vbase_ptr);
        D::constructor_1_base(&raw mut (*this).__base_2, false);
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<E>>) {
        Self::constructor_2_base(this, true, _a0)
    }
    pub unsafe fn constructor_2_base(this: *mut Self, __complete: bool, _a0: LvalueRef<Const<E>>) {
        let _a0 = _a0.as_ptr() as *const E;
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            ((*this).__vbase_ptr).write(*(*_a0).__vbase_ptr);
        }
        (&raw mut (*(&raw mut (*this).__base)).__vbase_ptr).write((*this).__vbase_ptr);
        B::constructor_2_base(
            &raw mut (*this).__base,
            false,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*(&raw mut (*this).__base_1)).__vbase_ptr).write((*this).__vbase_ptr);
        C::constructor_2_base(
            &raw mut (*this).__base_1,
            false,
            LvalueRef::bind(&(*_a0).__base_1),
        );
        (&raw mut (*(&raw mut (*this).__base_2)).__vbase_ptr).write((*this).__vbase_ptr);
        D::constructor_2_base(
            &raw mut (*this).__base_2,
            false,
            LvalueRef::bind(&(*_a0).__base_2),
        );
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<E>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub unsafe fn constructor_3_base(this: *mut Self, __complete: bool, _a0: RvalueRef<E>) {
        let _a0 = _a0.as_ptr() as *mut E;
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            ((*this).__vbase_ptr).write(*(*_a0).__vbase_ptr);
        }
        (&raw mut (*(&raw mut (*this).__base)).__vbase_ptr).write((*this).__vbase_ptr);
        B::constructor_3_base(
            &raw mut (*this).__base,
            false,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*(&raw mut (*this).__base_1)).__vbase_ptr).write((*this).__vbase_ptr);
        C::constructor_3_base(
            &raw mut (*this).__base_1,
            false,
            RvalueRef::bind(&mut (*_a0).__base_1),
        );
        (&raw mut (*(&raw mut (*this).__base_2)).__vbase_ptr).write((*this).__vbase_ptr);
        D::constructor_3_base(
            &raw mut (*this).__base_2,
            false,
            RvalueRef::bind(&mut (*_a0).__base_2),
        );
    }
}
pub unsafe fn catches_0(mut e: *mut E) {
    match ::libcc2rs::catch::<()>(&["P1B", "P1A"], || unsafe {
        ::libcc2rs::throw_unsafe(
            Box::leak(Box::new(e)) as *mut *mut E,
            "E *",
            [
                ("P1E", |__p| Box::new(__p)),
                ("PK1E", |__p| {
                    Box::new(Box::into_raw(Box::new((*__p) as *const E)))
                }),
                ("P1C", |__p| {
                    Box::new(Box::into_raw(Box::new(
                        (base_ptr!(*__p, __base_1) as *mut C) as *mut C,
                    )))
                }),
                ("PK1C", |__p| {
                    Box::new(Box::into_raw(Box::new(
                        (base_ptr!(*__p, __base_1) as *mut C) as *const C,
                    )))
                }),
                ("P1A", |__p| {
                    Box::new(Box::into_raw(Box::new(
                        (virtual_base_ptr!(*__p, __vbase_ptr) as *mut A) as *mut A,
                    )))
                }),
                ("PK1A", |__p| {
                    Box::new(Box::into_raw(Box::new(
                        (virtual_base_ptr!(*__p, __vbase_ptr) as *mut A) as *const A,
                    )))
                }),
                ("P1A", |__p| {
                    Box::new(Box::into_raw(Box::new(
                        (virtual_base_ptr!(*__p, __vbase_ptr) as *mut A) as *mut A,
                    )))
                }),
                ("PK1A", |__p| {
                    Box::new(Box::into_raw(Box::new(
                        (virtual_base_ptr!(*__p, __vbase_ptr) as *mut A) as *const A,
                    )))
                }),
                ("P1A", |__p| {
                    Box::new(Box::into_raw(Box::new(
                        (virtual_base_ptr!(*__p, __vbase_ptr) as *mut A) as *mut A,
                    )))
                }),
                ("PK1A", |__p| {
                    Box::new(Box::into_raw(Box::new(
                        (virtual_base_ptr!(*__p, __vbase_ptr) as *mut A) as *const A,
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
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut *mut B>("P1B") {
                libc::puts(c"B".as_ptr());
            } else if let Some(__thrown) = __caught.get::<*mut *mut A>("P1A") {
                let mut p: *mut A = *__thrown;
                libc::printf(
                    c"A %d\n".as_ptr() as *const libc::c_char,
                    ((p) == (virtual_base_ptr!(e, __vbase_ptr) as *mut A)) as i32,
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["P1B", "P1D", "P1C"], || unsafe {
        ::libcc2rs::throw_unsafe(
            Box::leak(Box::new(e)) as *mut *mut E,
            "E *",
            [
                ("P1E", |__p| Box::new(__p)),
                ("PK1E", |__p| {
                    Box::new(Box::into_raw(Box::new((*__p) as *const E)))
                }),
                ("P1C", |__p| {
                    Box::new(Box::into_raw(Box::new(
                        (base_ptr!(*__p, __base_1) as *mut C) as *mut C,
                    )))
                }),
                ("PK1C", |__p| {
                    Box::new(Box::into_raw(Box::new(
                        (base_ptr!(*__p, __base_1) as *mut C) as *const C,
                    )))
                }),
                ("P1A", |__p| {
                    Box::new(Box::into_raw(Box::new(
                        (virtual_base_ptr!(*__p, __vbase_ptr) as *mut A) as *mut A,
                    )))
                }),
                ("PK1A", |__p| {
                    Box::new(Box::into_raw(Box::new(
                        (virtual_base_ptr!(*__p, __vbase_ptr) as *mut A) as *const A,
                    )))
                }),
                ("P1A", |__p| {
                    Box::new(Box::into_raw(Box::new(
                        (virtual_base_ptr!(*__p, __vbase_ptr) as *mut A) as *mut A,
                    )))
                }),
                ("PK1A", |__p| {
                    Box::new(Box::into_raw(Box::new(
                        (virtual_base_ptr!(*__p, __vbase_ptr) as *mut A) as *const A,
                    )))
                }),
                ("P1A", |__p| {
                    Box::new(Box::into_raw(Box::new(
                        (virtual_base_ptr!(*__p, __vbase_ptr) as *mut A) as *mut A,
                    )))
                }),
                ("PK1A", |__p| {
                    Box::new(Box::into_raw(Box::new(
                        (virtual_base_ptr!(*__p, __vbase_ptr) as *mut A) as *const A,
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
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut *mut B>("P1B") {
                libc::puts(c"B".as_ptr());
            } else if let Some(__thrown) = __caught.get::<*mut *mut D>("P1D") {
                libc::puts(c"D".as_ptr());
            } else if let Some(__thrown) = __caught.get::<*mut *mut C>("P1C") {
                let mut p: *mut C = *__thrown;
                libc::printf(
                    c"C %d\n".as_ptr() as *const libc::c_char,
                    ((p) == (base_ptr!(e, __base_1) as *mut C)) as i32,
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn g_1() {}
pub unsafe fn f_2() {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct M {
    __empty: EmptyObject,
}
impl M {
    pub unsafe fn m(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut M;
    }
    pub unsafe fn n(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut M;
    }
}
pub unsafe fn functions_3() {
    match ::libcc2rs::catch::<()>(&["PFvvE"], || unsafe {
        ::libcc2rs::throw_unsafe(
            Box::leak(Box::new(Some(g_1 as unsafe fn()))) as *mut Option<unsafe fn()>,
            "void (*)() noexcept",
            [
                ("PDoFvvE", |__p| Box::new(__p)),
                ("PFvvE", |__p| Box::new(__p)),
            ],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut Option<unsafe fn()>>("PFvvE") {
                libc::puts(c"g".as_ptr());
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["PDoFvvE"], || unsafe {
        ::libcc2rs::throw_unsafe(
            Box::leak(Box::new(Some(g_1 as unsafe fn()))) as *mut Option<unsafe fn()>,
            "void (*)() noexcept",
            [
                ("PDoFvvE", |__p| Box::new(__p)),
                ("PFvvE", |__p| Box::new(__p)),
            ],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut Option<unsafe fn()>>("PDoFvvE") {
                libc::puts(c"gn".as_ptr());
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["PDoFvvE", "PFvvE"], || unsafe {
        ::libcc2rs::throw_unsafe(
            Box::leak(Box::new(Some(f_2 as unsafe fn()))) as *mut Option<unsafe fn()>,
            "void (*)()",
            [("PFvvE", |__p| Box::new(__p))],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut Option<unsafe fn()>>("PDoFvvE") {
                libc::puts(c"fn".as_ptr());
            } else if let Some(__thrown) = __caught.get::<*mut Option<unsafe fn()>>("PFvvE") {
                libc::puts(c"f".as_ptr());
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["M1MFvvE", "..."], || unsafe {
        ::libcc2rs::throw_unsafe(
            Box::leak(Box::new(MemberFunctionPointer::new(Some(
                M::m as unsafe fn(LvalueRef<M>),
            )))) as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<M>)>>,
            "void (M::*)() noexcept",
            [
                ("M1MDoFvvE", |__p| Box::new(__p)),
                ("M1MFvvE", |__p| Box::new(__p)),
            ],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught
                .get::<*mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<M>)>>>("M1MFvvE")
            {
                libc::puts(c"m".as_ptr());
            } else {
                libc::puts(c"...".as_ptr());
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["M1MDoFvvE", "M1MFvvE"], || unsafe {
        ::libcc2rs::throw_unsafe(
            Box::leak(Box::new(MemberFunctionPointer::new(Some(
                M::n as unsafe fn(LvalueRef<M>),
            )))) as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<M>)>>,
            "void (M::*)()",
            [("M1MFvvE", |__p| Box::new(__p))],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught
                .get::<*mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<M>)>>>("M1MDoFvvE")
            {
                libc::puts(c"nn".as_ptr());
            } else if let Some(__thrown) = __caught
                .get::<*mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<M>)>>>("M1MFvvE")
            {
                libc::puts(c"n".as_ptr());
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Member {
    pub b: *mut Base,
}
impl Member {
    pub unsafe fn constructor_1(this: *mut Self, mut b: *mut Base) {
        (&raw mut (*this).b).write(b);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Base {
    pub __vptr: VPtr<Base_VTable>,
    pub s: Member,
}
pub struct Base_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut Base, ::std::any::TypeId) -> *mut (),
    pub f: unsafe fn(LvalueRef<Base>),
}
impl Base {
    const __VTABLE_0: Base_VTable = Base_VTable {
        __type: TypeInfo::of::<Base>(c"4Base"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        f: |__this| unsafe { Base::f(LvalueRef::bind(__this.as_ptr() as *mut Base)) },
    };
    pub unsafe fn f_virtual(this: LvalueRef<Base>) {
        let __f = (*(this.as_ptr() as *mut Base)).__vptr.get().f;
        __f(this)
    }
}
impl Base {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&Base::__VTABLE_0));
        Member::constructor_1(&raw mut (*this).s, this);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).s));
            }
        });
    }
    pub unsafe fn f(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Base;
        libc::puts(c"Base::f".as_ptr());
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<Base>>) {
        let _a0 = _a0.as_ptr() as *const Base;
        (&raw mut (*this).__vptr).write(VPtr::new(&Base::__VTABLE_0));
        (&raw mut (*this).s).write((*_a0).s.clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).s));
            }
        });
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<Base>) {
        let _a0 = _a0.as_ptr() as *mut Base;
        (&raw mut (*this).__vptr).write(VPtr::new(&Base::__VTABLE_0));
        (&raw mut (*this).s).write(unsafe { (*&mut (*_a0).s).clone() });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).s));
            }
        });
    }
}
impl Destructible for Base {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Base;
        (&raw mut (*this).__vptr).write(VPtr::new(&Base::__VTABLE_0));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).s));
    }
}
impl Destructible for Member {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut Member;
        Base::f_virtual(LvalueRef::bind(&raw mut (*(*this).b)));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Derived {
    pub __base: Base,
}
impl Derived {
    const __VTABLE_0: Base_VTable = Base_VTable {
        __type: TypeInfo::of::<Derived>(c"7Derived"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, Derived, __base) as *mut Derived;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Derived>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        f: |__this| unsafe {
            Derived::f(LvalueRef::bind(
                derived_ptr!(__this.as_ptr() as *mut Base, Derived, __base) as *mut Derived,
            ))
        },
    };
    pub unsafe fn f_virtual(this: LvalueRef<Derived>) {
        Base::f_virtual(LvalueRef::bind(
            base_ptr!(this.as_ptr() as *mut Derived, __base) as *mut Base,
        ))
    }
}
impl Derived {
    pub unsafe fn f(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Derived;
        libc::puts(c"Derived::f".as_ptr());
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Base::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Derived::__VTABLE_0));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Derived>>) {
        let _a0 = _a0.as_ptr() as *const Derived;
        Base::constructor_3(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Derived::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Derived>) {
        let _a0 = _a0.as_ptr() as *mut Derived;
        Base::constructor_4(&raw mut (*this).__base, RvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Derived::__VTABLE_0));
    }
}
pub static mut ad_4: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyDefaultConstructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct F1 {
    __empty: EmptyObject,
}
impl Destructible for F1 {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut F1;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ad_4)).prefix_inc();
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyDefaultConstructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct F2 {
    pub __base: EmptyBase<F1>,
    __empty: EmptyObject,
}
impl Destructible for F2 {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut F2;
        match ::libcc2rs::catch::<()>(&["..."], || unsafe {
            let _member = ::libcc2rs::ScopeGuard::new({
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
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                libc::printf(
                    c"ad %d\n".as_ptr() as *const libc::c_char,
                    *std::cell::LazyCell::force_mut(&mut *&raw mut ad_4),
                );
                return;
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
    }
}
pub static mut j_5: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct TL {
    pub i: i32,
}
impl TL {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for TL {
    fn default() -> Self {
        unsafe {
            TL {
                i: (*std::cell::LazyCell::force_mut(&mut *&raw mut j_5)),
            }
        }
    }
}
pub static mut tl_6: std::cell::LazyCell<TL> =
    std::cell::LazyCell::new(|| unsafe { <TL>::default() });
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut s_7))
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut j_5)).postfix_inc()) as usize] = this;
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Copied>>) {
        let _a0 = _a0.as_ptr() as *const Copied;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut s_7))
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut j_5)).postfix_inc()) as usize] = this;
    }
}
impl Destructible for Copied {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut Copied;
        {
            let mut k: i32 = 0;
            'loop_: while (k) < (*std::cell::LazyCell::force_mut(&mut *&raw mut j_5)) {
                'for_body: {
                    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut s_7))[(k) as usize])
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
pub static mut s_7: std::cell::LazyCell<[*mut Copied; 5]> =
    std::cell::LazyCell::new(|| unsafe { [std::ptr::null_mut(); 5] });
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
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Self_ {
    __empty: EmptyObject,
}
impl Self_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut p_8)) = this;
    }
}
impl Destructible for Self_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut Self_;
        libc::puts(
            if (this) == (*std::cell::LazyCell::force_mut(&mut *&raw mut p_8)) {
                c"same".as_ptr()
            } else {
                c"other".as_ptr()
            },
        );
    }
}
pub static mut p_8: std::cell::LazyCell<*mut Self_> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
pub struct Agg {
    pub a: Self_,
}
impl Agg {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Agg>>) {
        let _a0 = _a0.as_ptr() as *const Agg;
        Self_::constructor_2(&raw mut (*this).a, LvalueRef::bind(&(*_a0).a));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).a));
            }
        });
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Agg>) {
        let _a0 = _a0.as_ptr() as *mut Agg;
        Self_::constructor_2(&raw mut (*this).a, LvalueRef::bind(&(*_a0).a));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).a));
            }
        });
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Self_::constructor_1(&raw mut (*this).a);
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
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Throws {
    __empty: EmptyObject,
}
impl Throws {
    pub unsafe fn constructor_1(this: *mut Self) {
        _ = <Self as Default>::default();
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Throws>>) {
        let _a0 = _a0.as_ptr() as *const Throws;
        ::libcc2rs::throw_unsafe(
            Box::leak(Box::new(1)) as *mut i32,
            "int",
            [("i", |__p| Box::new(__p))],
        );
    }
}
impl Default for Throws {
    fn default() -> Self {
        unsafe {
            Throws {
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
    object!(e, E::constructor_1());
    catches_0(&mut e as *mut E);
    catches_0(std::ptr::null_mut());
    functions_3();
    {
        object!(d, Derived::constructor_1());
        Derived::f(LvalueRef::bind(&raw mut d));
    }
    {
        let mut b: F2 = <F2>::default();
        let _dtor_b = DestroyGuard::new(&raw mut b);
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut j_5)) = 42;
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (*std::cell::LazyCell::force_mut(&mut *&raw mut tl_6)).i,
    );
    (*std::cell::LazyCell::force_mut(&mut *&raw mut j_5)) = 0;
    {
        object!(a, Agg, |a| {
            Self_::constructor_1(&raw mut (*a).a);
            let _unwind = ::libcc2rs::UnwindGuard::new({
                let __field = &raw mut (*a).a;
                move || {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__field.add(0)));
                }
            });
        });
    }
    {
        object!(h, Holder::constructor_1());
        object!(h2, Holder::constructor_2(LvalueRef::bind(&h)));
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            *std::cell::LazyCell::force_mut(&mut *&raw mut j_5),
        );
    }
    libcc2rs::set_terminate::<Option<unsafe fn()>>(Some(|| unsafe {
        libc::puts(c"terminate".as_ptr());
        libcc2rs::cpp2rust_exit(0);
    }));
    match ::libcc2rs::catch::<()>(&["6Throws"], || unsafe {
        ::libcc2rs::throw_unsafe(
            Box::leak(Box::<Throws>::new(<Throws>::default())) as *mut Throws,
            "Throws",
            [("6Throws", |__p| Box::new(__p))],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut Throws>("6Throws") {
                let _noexcept = ::libcc2rs::NoExcept::copying();
                object!(_copy, Throws::constructor_2(LvalueRef::bind(__thrown)));
                drop(_noexcept);
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    0
}
impl Self_ {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Self_>>) {
        unreachable!("Self::Self is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const ad_4);
    std::cell::LazyCell::force(&*&raw const j_5);
    std::cell::LazyCell::force(&*&raw const s_7);
    std::cell::LazyCell::force(&*&raw const p_8);
}
