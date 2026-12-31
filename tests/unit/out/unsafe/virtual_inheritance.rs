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
#[derive(CppRecord, MoveAssignable)]
pub struct A {
    pub __vptr: VPtr<A_VTable>,
    pub a: i32,
    pub s: Vec<libc::c_char>,
}
pub struct A_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut A, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut A),
    pub __destroy: unsafe fn(*mut A),
    pub f: unsafe fn(LvalueRef<Const<A>>) -> i32,
    pub g: unsafe fn(LvalueRef<A>) -> i32,
}
impl A {
    const __VTABLE_0: A_VTable = A_VTable {
        __type: TypeInfo::of::<A>(c"1A"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<A>() {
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
        f: |__this| unsafe { A::f(LvalueRef::bind((__this.as_ptr() as *const A))) },
        g: |__this| unsafe { A::g(LvalueRef::bind((__this.as_ptr() as *mut A))) },
    };
    pub unsafe fn f_virtual(this: LvalueRef<Const<A>>) -> i32 {
        let __f = (*(this.as_ptr() as *const A)).__vptr.get().f;
        __f(this)
    }
    pub unsafe fn g_virtual(this: LvalueRef<A>) -> i32 {
        let __f = (*(this.as_ptr() as *mut A)).__vptr.get().g;
        __f(this)
    }
}
impl Polymorphic for A {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut A) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut A);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl A {
    unsafe fn delete_virtual(__p: *mut A) {
        let __p = (__p as *mut A);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl A {
    unsafe fn destroy_virtual(this: LvalueRef<A>) {
        let __p = (this.as_ptr() as *mut A);
        let __p = (__p as *mut A);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl A {
    pub unsafe fn constructor_1(this: *mut Self, mut a: i32) {
        (&raw mut (*this).__vptr).write(VPtr::new(&A::__VTABLE_0));
        (&raw mut (*this).a).write(a);
        (&raw mut (*this).s).write(
            std::slice::from_raw_parts(
                (c"s".as_ptr()),
                (0..).take_while(|&i| *(c"s".as_ptr()).add(i) != 0).count() + 1,
            )
            .to_vec(),
        );
        libc::printf(c"A%d ".as_ptr() as *const libc::c_char, (a));
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<A>>) {
        let o = (o.as_ptr() as *const A);
        (&raw mut (*this).__vptr).write(VPtr::new(&A::__VTABLE_0));
        (&raw mut (*this).a).write((*o).a);
        (&raw mut (*this).s).write(((*o).s).clone());
        libc::printf(c"cA ".as_ptr() as *const libc::c_char);
    }
    pub unsafe fn f(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const A);
        return (*this).a;
    }
    pub unsafe fn g(this: LvalueRef<Self>) -> i32 {
        let this = (this.as_ptr() as *mut A);
        return ((10) * ((*this).a));
    }
}
impl CopyAssignable for A {
    unsafe fn copy_assign(this: LvalueRef<Self>, o: LvalueRef<Const<A>>) -> LvalueRef<A> {
        let this = (this.as_ptr() as *mut A);
        let o = (o.as_ptr() as *const A);
        (*this).a = (*o).a;
        libc::printf(c"=A ".as_ptr() as *const libc::c_char);
        return LvalueRef::bind(&mut (*this));
    }
}
impl Destructible for A {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut A);
        (&raw mut (*this).__vptr).write(VPtr::new(&A::__VTABLE_0));
        libc::printf(c"~A%d ".as_ptr() as *const libc::c_char, ((*this).a));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).s));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct B {
    #[not_assigned]
    pub __vbase_ptr: *mut A,
    pub __vbase: VirtualBase<A>,
    pub b: i32,
}
impl B {
    const __VTABLE_0: A_VTable = A_VTable {
        __type: TypeInfo::of::<B>(c"1B"),
        __cast: |__this, __type| unsafe {
            let __p = (VirtualBase::<A>::owner(__this as *mut _) as *mut B);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<B>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<A>() {
                return (virtual_base_ptr!(__p, __vbase_ptr) as *mut A).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (VirtualBase::<A>::owner(__this as *mut _) as *mut B);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (VirtualBase::<A>::owner(__this as *mut _) as *mut B);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        f: |__this| unsafe {
            B::f(LvalueRef::bind(
                (VirtualBase::<A>::owner((__this.as_ptr() as *const A) as *mut _) as *const B),
            ))
        },
        g: |__this| unsafe {
            A::g(LvalueRef::bind(
                (virtual_base_ptr!(
                    (VirtualBase::<A>::owner((__this.as_ptr() as *mut A) as *mut _) as *mut B),
                    __vbase_ptr
                ) as *mut A),
            ))
        },
    };
    pub unsafe fn f_virtual(this: LvalueRef<Const<B>>) -> i32 {
        A::f_virtual(LvalueRef::bind(
            (virtual_base_ptr!((this.as_ptr() as *const B), __vbase_ptr) as *const A),
        ))
    }
}
impl Upcast<A> for B {
    unsafe fn upcast(__p: *mut B) -> *mut A {
        (virtual_base_ptr!(__p, __vbase_ptr) as *mut A)
    }
}
impl Polymorphic for B {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut B) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (virtual_base_ptr!(__p, __vbase_ptr) as *mut A);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl B {
    unsafe fn delete_virtual(__p: *mut B) {
        let __p = (virtual_base_ptr!(__p, __vbase_ptr) as *mut A);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl B {
    unsafe fn destroy_virtual(this: LvalueRef<B>) {
        let __p = (this.as_ptr() as *mut B);
        let __p = (virtual_base_ptr!(__p, __vbase_ptr) as *mut A);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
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
            A::constructor_1((*this).__vbase_ptr, 20);
        }
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&B::__VTABLE_0));
        (&raw mut (*this).b).write(2);
        libc::printf(
            c"B%d%d ".as_ptr() as *const libc::c_char,
            ((*(*this).__vbase_ptr).a),
            (B::f_virtual(LvalueRef::bind((this).cast_const()))),
        );
    }
    pub unsafe fn f(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const B);
        return ((100) + ((*this).b));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<B>>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub unsafe fn constructor_3_base(this: *mut Self, __complete: bool, _a0: LvalueRef<Const<B>>) {
        let _a0 = (_a0.as_ptr() as *const B);
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            A::constructor_2((*this).__vbase_ptr, LvalueRef::bind((*_a0).__vbase_ptr));
        }
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&B::__VTABLE_0));
        (&raw mut (*this).b).write((*_a0).b);
    }
}
impl Destructible for B {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut B);
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&B::__VTABLE_0));
        libc::printf(
            c"~B%d ".as_ptr() as *const libc::c_char,
            (B::f_virtual(LvalueRef::bind((this).cast_const()))),
        );
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct C {
    #[not_assigned]
    pub __vbase_ptr: *mut A,
    pub __vbase: VirtualBase<A>,
    pub __vptr: VPtr<C_VTable>,
    pub c: i32,
}
pub struct C_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut C, ::std::any::TypeId) -> *mut (),
    pub h: unsafe fn(LvalueRef<C>) -> i32,
}
impl C {
    const __VTABLE_0: A_VTable = A_VTable {
        __type: TypeInfo::of::<C>(c"1C"),
        __cast: |__this, __type| unsafe {
            let __p = (VirtualBase::<A>::owner(__this as *mut _) as *mut C);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<C>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<A>() {
                return (virtual_base_ptr!(__p, __vbase_ptr) as *mut A).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (VirtualBase::<A>::owner(__this as *mut _) as *mut C);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (VirtualBase::<A>::owner(__this as *mut _) as *mut C);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        f: |__this| unsafe {
            A::f(LvalueRef::bind(
                (virtual_base_ptr!(
                    (VirtualBase::<A>::owner((__this.as_ptr() as *const A) as *mut _) as *const C),
                    __vbase_ptr
                ) as *const A),
            ))
        },
        g: |__this| unsafe {
            C::g(LvalueRef::bind(
                (VirtualBase::<A>::owner((__this.as_ptr() as *mut A) as *mut _) as *mut C),
            ))
        },
    };
    const __VTABLE_1: C_VTable = C_VTable {
        __type: TypeInfo::of::<C>(c"1C"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<C>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<A>() {
                return (virtual_base_ptr!(__p, __vbase_ptr) as *mut A).cast();
            }
            ::core::ptr::null_mut()
        },
        h: |__this| unsafe { C::h(LvalueRef::bind((__this.as_ptr() as *mut C))) },
    };
    pub unsafe fn g_virtual(this: LvalueRef<C>) -> i32 {
        A::g_virtual(LvalueRef::bind(
            (virtual_base_ptr!((this.as_ptr() as *mut C), __vbase_ptr) as *mut A),
        ))
    }
    pub unsafe fn h_virtual(this: LvalueRef<C>) -> i32 {
        let __f = (*(this.as_ptr() as *mut C)).__vptr.get().h;
        __f(this)
    }
}
impl Upcast<A> for C {
    unsafe fn upcast(__p: *mut C) -> *mut A {
        (virtual_base_ptr!(__p, __vbase_ptr) as *mut A)
    }
}
impl Polymorphic for C {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut C) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (virtual_base_ptr!(__p, __vbase_ptr) as *mut A);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl C {
    unsafe fn delete_virtual(__p: *mut C) {
        let __p = (virtual_base_ptr!(__p, __vbase_ptr) as *mut A);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl C {
    unsafe fn destroy_virtual(this: LvalueRef<C>) {
        let __p = (this.as_ptr() as *mut C);
        let __p = (virtual_base_ptr!(__p, __vbase_ptr) as *mut A);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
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
            A::constructor_1((*this).__vbase_ptr, 30);
        }
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&C::__VTABLE_0));
        (&raw mut (*this).__vptr).write(VPtr::new(&C::__VTABLE_1));
        (&raw mut (*this).c).write(3);
        libc::printf(
            c"C%d ".as_ptr() as *const libc::c_char,
            (A::f_virtual(LvalueRef::bind(&raw const (*(*this).__vbase_ptr)))),
        );
    }
    pub unsafe fn g(this: LvalueRef<Self>) -> i32 {
        let this = (this.as_ptr() as *mut C);
        return (((200) + ((*this).c)) + ((*(*this).__vbase_ptr).a));
    }
    pub unsafe fn h(this: LvalueRef<Self>) -> i32 {
        let this = (this.as_ptr() as *mut C);
        return (*this).c;
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<C>>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub unsafe fn constructor_3_base(this: *mut Self, __complete: bool, _a0: LvalueRef<Const<C>>) {
        let _a0 = (_a0.as_ptr() as *const C);
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            A::constructor_2((*this).__vbase_ptr, LvalueRef::bind((*_a0).__vbase_ptr));
        }
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&C::__VTABLE_0));
        (&raw mut (*this).__vptr).write(VPtr::new(&C::__VTABLE_1));
        (&raw mut (*this).c).write((*_a0).c);
    }
}
impl Destructible for C {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut C);
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&C::__VTABLE_0));
        (&raw mut (*this).__vptr).write(VPtr::new(&C::__VTABLE_1));
        libc::printf(c"~C ".as_ptr() as *const libc::c_char);
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct D {
    #[not_assigned]
    pub __vbase_ptr: *mut A,
    #[not_assigned]
    pub __vbase: VirtualBase<A>,
    pub __base: B,
    pub __base_1: C,
    pub d: i32,
}
impl D {
    const __VTABLE_0: A_VTable = A_VTable {
        __type: TypeInfo::of::<D>(c"1D"),
        __cast: |__this, __type| unsafe {
            let __p = (VirtualBase::<A>::owner(__this as *mut _) as *mut D);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<D>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<A>() {
                return (virtual_base_ptr!(__p, __vbase_ptr) as *mut A).cast();
            }
            if __type == ::std::any::TypeId::of::<B>() {
                return (base_ptr!(__p, __base) as *mut B).cast();
            }
            if __type == ::std::any::TypeId::of::<C>() {
                return (base_ptr!(__p, __base_1) as *mut C).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (VirtualBase::<A>::owner(__this as *mut _) as *mut D);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (VirtualBase::<A>::owner(__this as *mut _) as *mut D);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        f: |__this| unsafe {
            B::f(LvalueRef::bind(
                (base_ptr!(
                    (VirtualBase::<A>::owner((__this.as_ptr() as *const A) as *mut _) as *const D),
                    __base
                ) as *const B),
            ))
        },
        g: |__this| unsafe {
            C::g(LvalueRef::bind(
                (base_ptr!(
                    (VirtualBase::<A>::owner((__this.as_ptr() as *mut A) as *mut _) as *mut D),
                    __base_1
                ) as *mut C),
            ))
        },
    };
    const __VTABLE_1: C_VTable = C_VTable {
        __type: TypeInfo::of::<D>(c"1D"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, D, __base_1) as *mut D);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<D>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<A>() {
                return (virtual_base_ptr!(__p, __vbase_ptr) as *mut A).cast();
            }
            if __type == ::std::any::TypeId::of::<B>() {
                return (base_ptr!(__p, __base) as *mut B).cast();
            }
            if __type == ::std::any::TypeId::of::<C>() {
                return (base_ptr!(__p, __base_1) as *mut C).cast();
            }
            ::core::ptr::null_mut()
        },
        h: |__this| unsafe {
            D::h(LvalueRef::bind(
                (derived_ptr!((__this.as_ptr() as *mut C), D, __base_1) as *mut D),
            ))
        },
    };
    pub unsafe fn h_virtual(this: LvalueRef<D>) -> i32 {
        C::h_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *mut D), __base_1) as *mut C),
        ))
    }
}
impl Upcast<A> for D {
    unsafe fn upcast(__p: *mut D) -> *mut A {
        (virtual_base_ptr!(__p, __vbase_ptr) as *mut A)
    }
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
impl Upcast<C> for D {
    unsafe fn upcast(__p: *mut D) -> *mut C {
        (base_ptr!(__p, __base_1) as *mut C)
    }
}
impl Downcast<D> for C {
    unsafe fn downcast(__p: *mut C) -> *mut D {
        (derived_ptr!(__p, D, __base_1) as *mut D)
    }
}
impl Polymorphic for D {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut D) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (virtual_base_ptr!(__p, __vbase_ptr) as *mut A);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl D {
    unsafe fn delete_virtual(__p: *mut D) {
        let __p = (virtual_base_ptr!(__p, __vbase_ptr) as *mut A);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl D {
    unsafe fn destroy_virtual(this: LvalueRef<D>) {
        let __p = (this.as_ptr() as *mut D);
        let __p = (virtual_base_ptr!(__p, __vbase_ptr) as *mut A);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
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
            A::constructor_1((*this).__vbase_ptr, 5);
        }
        (&raw mut (*(&raw mut (*this).__base)).__vbase_ptr).write((*this).__vbase_ptr);
        B::constructor_1_base(&raw mut (*this).__base, false);
        (&raw mut (*(&raw mut (*this).__base_1)).__vbase_ptr).write((*this).__vbase_ptr);
        C::constructor_1_base(&raw mut (*this).__base_1, false);
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&D::__VTABLE_0));
        (&raw mut (*this).__base_1.__vptr).write(VPtr::new(&D::__VTABLE_1));
        (&raw mut (*this).d).write(4);
        libc::printf(
            c"D%d ".as_ptr() as *const libc::c_char,
            (B::f_virtual(LvalueRef::bind(&raw const (*this).__base))),
        );
    }
    pub unsafe fn constructor_2(this: *mut Self, mut x: i32) {
        Self::constructor_2_base(this, true, x)
    }
    pub unsafe fn constructor_2_base(this: *mut Self, __complete: bool, mut x: i32) {
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            A::constructor_1((*this).__vbase_ptr, x);
        }
        (&raw mut (*(&raw mut (*this).__base)).__vbase_ptr).write((*this).__vbase_ptr);
        B::constructor_1_base(&raw mut (*this).__base, false);
        (&raw mut (*(&raw mut (*this).__base_1)).__vbase_ptr).write((*this).__vbase_ptr);
        C::constructor_1_base(&raw mut (*this).__base_1, false);
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&D::__VTABLE_0));
        (&raw mut (*this).__base_1.__vptr).write(VPtr::new(&D::__VTABLE_1));
        (&raw mut (*this).d).write(x);
    }
    pub unsafe fn h(this: LvalueRef<Self>) -> i32 {
        let this = (this.as_ptr() as *mut D);
        return (((*this).d) + ((*this).__base.b));
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<D>>) {
        Self::constructor_4_base(this, true, _a0)
    }
    pub unsafe fn constructor_4_base(this: *mut Self, __complete: bool, _a0: LvalueRef<Const<D>>) {
        let _a0 = (_a0.as_ptr() as *const D);
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            A::constructor_2((*this).__vbase_ptr, LvalueRef::bind((*_a0).__vbase_ptr));
        }
        (&raw mut (*(&raw mut (*this).__base)).__vbase_ptr).write((*this).__vbase_ptr);
        B::constructor_3_base(
            &raw mut (*this).__base,
            false,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*(&raw mut (*this).__base_1)).__vbase_ptr).write((*this).__vbase_ptr);
        C::constructor_3_base(
            &raw mut (*this).__base_1,
            false,
            LvalueRef::bind(&(*_a0).__base_1),
        );
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&D::__VTABLE_0));
        (&raw mut (*this).__base_1.__vptr).write(VPtr::new(&D::__VTABLE_1));
        (&raw mut (*this).d).write((*_a0).d);
    }
}
impl Destructible for D {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut D);
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&D::__VTABLE_0));
        (&raw mut (*this).__base_1.__vptr).write(VPtr::new(&D::__VTABLE_1));
        libc::printf(c"~D ".as_ptr() as *const libc::c_char);
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base_1));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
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
pub struct E {
    #[not_assigned]
    pub __vbase_ptr: *mut A,
    #[not_assigned]
    pub __vbase: VirtualBase<A>,
    pub __base: D,
    pub e: i32,
}
impl E {
    const __VTABLE_0: A_VTable = A_VTable {
        __type: TypeInfo::of::<E>(c"1E"),
        __cast: |__this, __type| unsafe {
            let __p = (VirtualBase::<A>::owner(__this as *mut _) as *mut E);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<E>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<A>() {
                return (virtual_base_ptr!(__p, __vbase_ptr) as *mut A).cast();
            }
            if __type == ::std::any::TypeId::of::<D>() {
                return (base_ptr!(__p, __base) as *mut D).cast();
            }
            if __type == ::std::any::TypeId::of::<B>() {
                return (base_ptr!(__p, __base.__base) as *mut B).cast();
            }
            if __type == ::std::any::TypeId::of::<C>() {
                return (base_ptr!(__p, __base.__base_1) as *mut C).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (VirtualBase::<A>::owner(__this as *mut _) as *mut E);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (VirtualBase::<A>::owner(__this as *mut _) as *mut E);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        f: |__this| unsafe {
            E::f(LvalueRef::bind(
                (VirtualBase::<A>::owner((__this.as_ptr() as *const A) as *mut _) as *const E),
            ))
        },
        g: |__this| unsafe {
            C::g(LvalueRef::bind(
                (base_ptr!(
                    (VirtualBase::<A>::owner((__this.as_ptr() as *mut A) as *mut _) as *mut E),
                    __base.__base_1
                ) as *mut C),
            ))
        },
    };
    const __VTABLE_1: C_VTable = C_VTable {
        __type: TypeInfo::of::<E>(c"1E"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, E, __base.__base_1) as *mut E);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<E>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<A>() {
                return (virtual_base_ptr!(__p, __vbase_ptr) as *mut A).cast();
            }
            if __type == ::std::any::TypeId::of::<D>() {
                return (base_ptr!(__p, __base) as *mut D).cast();
            }
            if __type == ::std::any::TypeId::of::<B>() {
                return (base_ptr!(__p, __base.__base) as *mut B).cast();
            }
            if __type == ::std::any::TypeId::of::<C>() {
                return (base_ptr!(__p, __base.__base_1) as *mut C).cast();
            }
            ::core::ptr::null_mut()
        },
        h: |__this| unsafe {
            D::h(LvalueRef::bind(
                (derived_ptr!((__this.as_ptr() as *mut C), D, __base_1) as *mut D),
            ))
        },
    };
    pub unsafe fn f_virtual(this: LvalueRef<Const<E>>) -> i32 {
        A::f_virtual(LvalueRef::bind(
            (virtual_base_ptr!((this.as_ptr() as *const E), __vbase_ptr) as *const A),
        ))
    }
}
impl Upcast<A> for E {
    unsafe fn upcast(__p: *mut E) -> *mut A {
        (virtual_base_ptr!(__p, __vbase_ptr) as *mut A)
    }
}
impl Upcast<D> for E {
    unsafe fn upcast(__p: *mut E) -> *mut D {
        (base_ptr!(__p, __base) as *mut D)
    }
}
impl Downcast<E> for D {
    unsafe fn downcast(__p: *mut D) -> *mut E {
        (derived_ptr!(__p, E, __base) as *mut E)
    }
}
impl Upcast<B> for E {
    unsafe fn upcast(__p: *mut E) -> *mut B {
        (base_ptr!(__p, __base.__base) as *mut B)
    }
}
impl Downcast<E> for B {
    unsafe fn downcast(__p: *mut B) -> *mut E {
        (derived_ptr!(__p, E, __base.__base) as *mut E)
    }
}
impl Upcast<C> for E {
    unsafe fn upcast(__p: *mut E) -> *mut C {
        (base_ptr!(__p, __base.__base_1) as *mut C)
    }
}
impl Downcast<E> for C {
    unsafe fn downcast(__p: *mut C) -> *mut E {
        (derived_ptr!(__p, E, __base.__base_1) as *mut E)
    }
}
impl Polymorphic for E {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut E) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (virtual_base_ptr!(__p, __vbase_ptr) as *mut A);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl E {
    unsafe fn delete_virtual(__p: *mut E) {
        let __p = (virtual_base_ptr!(__p, __vbase_ptr) as *mut A);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl E {
    unsafe fn destroy_virtual(this: LvalueRef<E>) {
        let __p = (this.as_ptr() as *mut E);
        let __p = (virtual_base_ptr!(__p, __vbase_ptr) as *mut A);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl E {
    pub unsafe fn f(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const E);
        return 1000;
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<E>>) {
        Self::constructor_2_base(this, true, _a0)
    }
    pub unsafe fn constructor_2_base(this: *mut Self, __complete: bool, _a0: LvalueRef<Const<E>>) {
        let _a0 = (_a0.as_ptr() as *const E);
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            A::constructor_2((*this).__vbase_ptr, LvalueRef::bind((*_a0).__vbase_ptr));
        }
        (&raw mut (*(&raw mut (*this).__base)).__vbase_ptr).write((*this).__vbase_ptr);
        D::constructor_4_base(
            &raw mut (*this).__base,
            false,
            LvalueRef::bind(&(*_a0).__base),
        );
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&E::__VTABLE_0));
        (&raw mut (*this).__base.__base_1.__vptr).write(VPtr::new(&E::__VTABLE_1));
        (&raw mut (*this).e).write((*_a0).e);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<E>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub unsafe fn constructor_3_base(this: *mut Self, __complete: bool, _a0: RvalueRef<E>) {
        let _a0 = (_a0.as_ptr() as *mut E);
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            A::constructor_2((*this).__vbase_ptr, LvalueRef::bind((*_a0).__vbase_ptr));
        }
        (&raw mut (*(&raw mut (*this).__base)).__vbase_ptr).write((*this).__vbase_ptr);
        D::constructor_4_base(
            &raw mut (*this).__base,
            false,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&E::__VTABLE_0));
        (&raw mut (*this).__base.__base_1.__vptr).write(VPtr::new(&E::__VTABLE_1));
        (&raw mut (*this).e).write((*_a0).e);
    }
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
            A::constructor_1((*this).__vbase_ptr, 1);
        }
        (&raw mut (*(&raw mut (*this).__base)).__vbase_ptr).write((*this).__vbase_ptr);
        D::constructor_1_base(&raw mut (*this).__base, false);
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&E::__VTABLE_0));
        (&raw mut (*this).__base.__base_1.__vptr).write(VPtr::new(&E::__VTABLE_1));
        (&raw mut (*this).e).write(5);
    }
}
pub unsafe fn use_0(a: LvalueRef<A>) -> i32 {
    let a = (a.as_ptr() as *mut A);
    return ((A::f_virtual(LvalueRef::bind(&raw const (*a))))
        + (A::g_virtual(LvalueRef::bind(&raw mut (*a)))));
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
        libc::printf(
            c"\n%d %d\n".as_ptr() as *const libc::c_char,
            ((*b.__vbase_ptr).a),
            (use_0(LvalueRef::bind(&mut (*b.__vbase_ptr)))),
        );
    }
    {
        object!(d, D::constructor_1());
        (*d.__vbase_ptr).a = 7;
        let b: *mut B = &mut d.__base;
        let c: *mut C = &mut d.__base_1;
        let a: *mut A = &mut (*d.__vbase_ptr);
        libc::printf(
            c"\n%d %d %d %d %d\n".as_ptr() as *const libc::c_char,
            ((*(*b).__vbase_ptr).a),
            ((*(*c).__vbase_ptr).a),
            ((*a).a),
            (use_0(LvalueRef::bind(&mut (*d.__vbase_ptr)))),
            (C::h_virtual(LvalueRef::bind(&raw mut (*c)))),
        );
        (*(*b).__vbase_ptr).a = 9;
        libc::printf(
            c"%d %d\n".as_ptr() as *const libc::c_char,
            ((*(*c).__vbase_ptr).a),
            (((&mut (*(*c).__vbase_ptr).a as *mut i32) == (&mut (*a).a as *mut i32)) as i32),
        );
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    {
        object!(d, D::constructor_2(6));
        object!(e, D::constructor_4(LvalueRef::bind(&d)));
        libc::printf(
            c"%d %d ".as_ptr() as *const libc::c_char,
            ((*e.__vbase_ptr).a),
            (e.d),
        );
        (*e.__vbase_ptr).a = 1;
        assign!(e = d);
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            ((*e.__vbase_ptr).a),
        );
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    {
        let mut p: *mut A = (virtual_base_ptr!(
            {
                let __p: *mut E = Box::leak(Box::new(<E>::zero_init()));
                E::constructor_1(__p);
                __p
            },
            __vbase_ptr
        ) as *mut A);
        libc::printf(
            c"\n%d\n".as_ptr() as *const libc::c_char,
            (use_0(LvalueRef::bind(&mut (*p)))),
        );
        let mut c: *mut C = {
            let __p = p;
            if __p.is_null() {
                std::ptr::null_mut()
            } else {
                let __p = (__p as *mut A);
                let __f = (*__p).__vptr.get().__cast;
                (__f(__p, ::std::any::TypeId::of::<C>()) as *mut C)
            }
        };
        let mut b: *mut B = {
            let __p = c;
            if __p.is_null() {
                std::ptr::null_mut()
            } else {
                let __p = (virtual_base_ptr!(__p, __vbase_ptr) as *mut A);
                let __f = (*__p).__vptr.get().__cast;
                (__f(__p, ::std::any::TypeId::of::<B>()) as *mut B)
            }
        };
        let mut e: *mut E = {
            let __p = b;
            if __p.is_null() {
                std::ptr::null_mut()
            } else {
                let __p = (virtual_base_ptr!(__p, __vbase_ptr) as *mut A);
                let __f = (*__p).__vptr.get().__cast;
                (__f(__p, ::std::any::TypeId::of::<E>()) as *mut E)
            }
        };
        libc::printf(
            c"%d %d %d\n".as_ptr() as *const libc::c_char,
            ((*c).c),
            ((*b).b),
            ((*e).e),
        );
        {
            let __p = p;
            if !__p.is_null() {
                let __p = (__p as *mut A);
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
