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
pub struct A {
    pub __vptr: VPtr<A_VTable>,
}
pub struct A_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut A, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut A),
    pub __destroy: unsafe fn(*mut A),
}
impl A {
    const __VTABLE_0: A_VTable = A_VTable {
        __type: TypeInfo::of::<A>(c"1A"),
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
    };
}
impl A {
    unsafe fn delete_virtual(__p: *mut A) {
        let __p = __p as *mut A;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl A {
    unsafe fn destroy_virtual(this: LvalueRef<A>) {
        let __p = this.as_ptr() as *mut A;
        let __p = __p as *mut A;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl A {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<A>>) {
        let _a0 = _a0.as_ptr() as *const A;
        (&raw mut (*this).__vptr).write(VPtr::new(&A::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&A::__VTABLE_0));
    }
}
impl Destructible for A {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut A;
        (&raw mut (*this).__vptr).write(VPtr::new(&A::__VTABLE_0));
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
pub struct B {
    pub __base: A,
}
impl B {
    const __VTABLE_0: A_VTable = A_VTable {
        __type: TypeInfo::of::<B>(c"1B"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, B, __base) as *mut B;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, B, __base) as *mut B;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, B, __base) as *mut B;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl B {
    unsafe fn delete_virtual(__p: *mut B) {
        let __p = base_ptr!(__p, __base) as *mut A;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl B {
    unsafe fn destroy_virtual(this: LvalueRef<B>) {
        let __p = this.as_ptr() as *mut B;
        let __p = base_ptr!(__p, __base) as *mut A;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl B {
    pub unsafe fn self_(this: LvalueRef<Self>, mut p: *mut A) -> *mut B {
        let this = this.as_ptr() as *mut B;
        return {
            let __p = p;
            if __p.is_null() {
                std::ptr::null_mut()
            } else {
                let __p = __p as *mut A;
                let __f = (*__p).__vptr.get().__cast;
                __f(__p, ::std::any::TypeId::of::<B>()) as *mut B
            }
        };
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<B>>) {
        let _a0 = _a0.as_ptr() as *const B;
        A::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&B::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<B>) {
        let _a0 = _a0.as_ptr() as *mut B;
        A::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&B::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        A::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&B::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct C {
    pub __base: A,
}
impl C {
    const __VTABLE_0: A_VTable = A_VTable {
        __type: TypeInfo::of::<C>(c"1C"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, C, __base) as *mut C;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<C>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, C, __base) as *mut C;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, C, __base) as *mut C;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl C {
    unsafe fn delete_virtual(__p: *mut C) {
        let __p = base_ptr!(__p, __base) as *mut A;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl C {
    unsafe fn destroy_virtual(this: LvalueRef<C>) {
        let __p = this.as_ptr() as *mut C;
        let __p = base_ptr!(__p, __base) as *mut A;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl C {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<C>>) {
        let _a0 = _a0.as_ptr() as *const C;
        A::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&C::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<C>) {
        let _a0 = _a0.as_ptr() as *mut C;
        A::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&C::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        A::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&C::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct D {
    pub __base: C,
}
impl D {
    const __VTABLE_0: A_VTable = A_VTable {
        __type: TypeInfo::of::<D>(c"1D"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, D, __base.__base) as *mut D;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<C>() {
                return (base_ptr!(__p, __base) as *mut C).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, D, __base.__base) as *mut D;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, D, __base.__base) as *mut D;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl D {
    unsafe fn delete_virtual(__p: *mut D) {
        let __p = base_ptr!(__p, __base.__base) as *mut A;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl D {
    unsafe fn destroy_virtual(this: LvalueRef<D>) {
        let __p = this.as_ptr() as *mut D;
        let __p = base_ptr!(__p, __base.__base) as *mut A;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl D {
    pub unsafe fn constructor_1(this: *mut Self) {
        C::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&D::__VTABLE_0));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<D>>) {
        let _a0 = _a0.as_ptr() as *const D;
        C::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&D::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<D>) {
        let _a0 = _a0.as_ptr() as *mut D;
        C::constructor_3(&raw mut (*this).__base, RvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&D::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct L {
    #[not_assigned]
    pub __vbase_ptr: *mut A,
    pub __vbase: VirtualBase<A>,
}
impl L {
    const __VTABLE_0: A_VTable = A_VTable {
        __type: TypeInfo::of::<L>(c"1L"),
        __cast: |__this, __type| unsafe {
            let __p = VirtualBase::<A>::owner(__this as *mut _) as *mut L;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<L>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = VirtualBase::<A>::owner(__this as *mut _) as *mut L;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = VirtualBase::<A>::owner(__this as *mut _) as *mut L;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl L {
    unsafe fn delete_virtual(__p: *mut L) {
        let __p = virtual_base_ptr!(__p, __vbase_ptr) as *mut A;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl L {
    unsafe fn destroy_virtual(this: LvalueRef<L>) {
        let __p = this.as_ptr() as *mut L;
        let __p = virtual_base_ptr!(__p, __vbase_ptr) as *mut A;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl L {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<L>>) {
        Self::constructor_2_base(this, true, _a0)
    }
    pub unsafe fn constructor_2_base(this: *mut Self, __complete: bool, _a0: LvalueRef<Const<L>>) {
        let _a0 = _a0.as_ptr() as *const L;
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            A::constructor_2((*this).__vbase_ptr, LvalueRef::bind((*_a0).__vbase_ptr));
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
            }
        });
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&L::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<L>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub unsafe fn constructor_3_base(this: *mut Self, __complete: bool, _a0: RvalueRef<L>) {
        let _a0 = _a0.as_ptr() as *mut L;
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            A::constructor_2((*this).__vbase_ptr, LvalueRef::bind((*_a0).__vbase_ptr));
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
            }
        });
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&L::__VTABLE_0));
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
            A::constructor_1((*this).__vbase_ptr);
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
            }
        });
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&L::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct M {
    #[not_assigned]
    pub __vbase_ptr: *mut A,
    pub __vbase: VirtualBase<A>,
}
impl M {
    const __VTABLE_0: A_VTable = A_VTable {
        __type: TypeInfo::of::<M>(c"1M"),
        __cast: |__this, __type| unsafe {
            let __p = VirtualBase::<A>::owner(__this as *mut _) as *mut M;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<M>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = VirtualBase::<A>::owner(__this as *mut _) as *mut M;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = VirtualBase::<A>::owner(__this as *mut _) as *mut M;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl M {
    unsafe fn delete_virtual(__p: *mut M) {
        let __p = virtual_base_ptr!(__p, __vbase_ptr) as *mut A;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl M {
    unsafe fn destroy_virtual(this: LvalueRef<M>) {
        let __p = this.as_ptr() as *mut M;
        let __p = virtual_base_ptr!(__p, __vbase_ptr) as *mut A;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl M {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<M>>) {
        Self::constructor_2_base(this, true, _a0)
    }
    pub unsafe fn constructor_2_base(this: *mut Self, __complete: bool, _a0: LvalueRef<Const<M>>) {
        let _a0 = _a0.as_ptr() as *const M;
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            A::constructor_2((*this).__vbase_ptr, LvalueRef::bind((*_a0).__vbase_ptr));
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
            }
        });
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&M::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<M>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub unsafe fn constructor_3_base(this: *mut Self, __complete: bool, _a0: RvalueRef<M>) {
        let _a0 = _a0.as_ptr() as *mut M;
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            A::constructor_2((*this).__vbase_ptr, LvalueRef::bind((*_a0).__vbase_ptr));
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
            }
        });
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&M::__VTABLE_0));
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
            A::constructor_1((*this).__vbase_ptr);
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
            }
        });
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&M::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct E {
    #[not_assigned]
    pub __vbase_ptr: *mut A,
    #[not_assigned]
    pub __vbase: VirtualBase<A>,
    pub __base: L,
    pub __base_1: M,
}
impl E {
    const __VTABLE_0: A_VTable = A_VTable {
        __type: TypeInfo::of::<E>(c"1E"),
        __cast: |__this, __type| unsafe {
            let __p = VirtualBase::<A>::owner(__this as *mut _) as *mut E;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<E>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<L>() {
                return (base_ptr!(__p, __base) as *mut L).cast();
            }
            if __type == ::std::any::TypeId::of::<M>() {
                return (base_ptr!(__p, __base_1) as *mut M).cast();
            }
            if __type == ::std::any::TypeId::of::<(M, E)>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = VirtualBase::<A>::owner(__this as *mut _) as *mut E;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = VirtualBase::<A>::owner(__this as *mut _) as *mut E;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl E {
    unsafe fn delete_virtual(__p: *mut E) {
        let __p = virtual_base_ptr!(__p, __vbase_ptr) as *mut A;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl E {
    unsafe fn destroy_virtual(this: LvalueRef<E>) {
        let __p = this.as_ptr() as *mut E;
        let __p = virtual_base_ptr!(__p, __vbase_ptr) as *mut A;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl E {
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
            A::constructor_2((*this).__vbase_ptr, LvalueRef::bind((*_a0).__vbase_ptr));
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
            }
        });
        (&raw mut (*(&raw mut (*this).__base)).__vbase_ptr).write((*this).__vbase_ptr);
        L::constructor_2_base(
            &raw mut (*this).__base,
            false,
            LvalueRef::bind(&(*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*(&raw mut (*this).__base_1)).__vbase_ptr).write((*this).__vbase_ptr);
        M::constructor_2_base(
            &raw mut (*this).__base_1,
            false,
            LvalueRef::bind(&(*_a0).__base_1),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base_1));
            }
        });
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&E::__VTABLE_0));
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
            A::constructor_2((*this).__vbase_ptr, LvalueRef::bind((*_a0).__vbase_ptr));
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
            }
        });
        (&raw mut (*(&raw mut (*this).__base)).__vbase_ptr).write((*this).__vbase_ptr);
        L::constructor_3_base(
            &raw mut (*this).__base,
            false,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*(&raw mut (*this).__base_1)).__vbase_ptr).write((*this).__vbase_ptr);
        M::constructor_3_base(
            &raw mut (*this).__base_1,
            false,
            RvalueRef::bind(&mut (*_a0).__base_1),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base_1));
            }
        });
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&E::__VTABLE_0));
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
            A::constructor_1((*this).__vbase_ptr);
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
            }
        });
        (&raw mut (*(&raw mut (*this).__base)).__vbase_ptr).write((*this).__vbase_ptr);
        L::constructor_1_base(&raw mut (*this).__base, false);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*(&raw mut (*this).__base_1)).__vbase_ptr).write((*this).__vbase_ptr);
        M::constructor_1_base(&raw mut (*this).__base_1, false);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base_1));
            }
        });
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&E::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct X {
    pub __base: A,
}
impl X {
    const __VTABLE_0: A_VTable = A_VTable {
        __type: TypeInfo::of::<X>(c"1X"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, X, __base) as *mut X;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<X>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, X, __base) as *mut X;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, X, __base) as *mut X;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl X {
    unsafe fn delete_virtual(__p: *mut X) {
        let __p = base_ptr!(__p, __base) as *mut A;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl X {
    unsafe fn destroy_virtual(this: LvalueRef<X>) {
        let __p = this.as_ptr() as *mut X;
        let __p = base_ptr!(__p, __base) as *mut A;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl X {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<X>>) {
        let _a0 = _a0.as_ptr() as *const X;
        A::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&X::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<X>) {
        let _a0 = _a0.as_ptr() as *mut X;
        A::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&X::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        A::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&X::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct Y {
    pub __base: X,
}
impl Y {
    const __VTABLE_0: A_VTable = A_VTable {
        __type: TypeInfo::of::<Y>(c"1Y"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, Y, __base.__base) as *mut Y;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Y>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<X>() {
                return (base_ptr!(__p, __base) as *mut X).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, Y, __base.__base) as *mut Y;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, Y, __base.__base) as *mut Y;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl Y {
    unsafe fn delete_virtual(__p: *mut Y) {
        let __p = base_ptr!(__p, __base.__base) as *mut A;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Y {
    unsafe fn destroy_virtual(this: LvalueRef<Y>) {
        let __p = this.as_ptr() as *mut Y;
        let __p = base_ptr!(__p, __base.__base) as *mut A;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Y {
    pub unsafe fn constructor_1(this: *mut Self) {
        X::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&Y::__VTABLE_0));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Y>>) {
        let _a0 = _a0.as_ptr() as *const Y;
        X::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&Y::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Y>) {
        let _a0 = _a0.as_ptr() as *mut Y;
        X::constructor_3(&raw mut (*this).__base, RvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&Y::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct Z {
    pub __base: X,
}
impl Z {
    const __VTABLE_0: A_VTable = A_VTable {
        __type: TypeInfo::of::<Z>(c"1Z"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, Z, __base.__base) as *mut Z;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Z>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<X>() {
                return (base_ptr!(__p, __base) as *mut X).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, Z, __base.__base) as *mut Z;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, Z, __base.__base) as *mut Z;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl Z {
    unsafe fn delete_virtual(__p: *mut Z) {
        let __p = base_ptr!(__p, __base.__base) as *mut A;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Z {
    unsafe fn destroy_virtual(this: LvalueRef<Z>) {
        let __p = this.as_ptr() as *mut Z;
        let __p = base_ptr!(__p, __base.__base) as *mut A;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Z {
    pub unsafe fn constructor_1(this: *mut Self) {
        X::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&Z::__VTABLE_0));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Z>>) {
        let _a0 = _a0.as_ptr() as *const Z;
        X::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&Z::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Z>) {
        let _a0 = _a0.as_ptr() as *mut Z;
        X::constructor_3(&raw mut (*this).__base, RvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&Z::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct W {
    pub __base: Y,
    pub __base_1: Z,
}
impl W {
    const __VTABLE_0: A_VTable = A_VTable {
        __type: TypeInfo::of::<W>(c"1W"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, W, __base.__base.__base) as *mut W;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<W>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Y>() {
                return (base_ptr!(__p, __base) as *mut Y).cast();
            }
            if __type == ::std::any::TypeId::of::<X>() {
                return (base_ptr!(__p, __base.__base) as *mut X).cast();
            }
            if __type == ::std::any::TypeId::of::<Z>() {
                return (base_ptr!(__p, __base_1) as *mut Z).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, W, __base.__base.__base) as *mut W;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, W, __base.__base.__base) as *mut W;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
    const __VTABLE_1: A_VTable = A_VTable {
        __type: TypeInfo::of::<W>(c"1W"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, W, __base_1.__base.__base) as *mut W;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<W>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Y>() {
                return (base_ptr!(__p, __base) as *mut Y).cast();
            }
            if __type == ::std::any::TypeId::of::<X>() {
                return (base_ptr!(__p, __base_1.__base) as *mut X).cast();
            }
            if __type == ::std::any::TypeId::of::<Z>() {
                return (base_ptr!(__p, __base_1) as *mut Z).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, W, __base_1.__base.__base) as *mut W;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, W, __base_1.__base.__base) as *mut W;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl W {
    unsafe fn delete_virtual(__p: *mut W) {
        let __p = base_ptr!(__p, __base.__base.__base) as *mut A;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl W {
    unsafe fn destroy_virtual(this: LvalueRef<W>) {
        let __p = this.as_ptr() as *mut W;
        let __p = base_ptr!(__p, __base.__base.__base) as *mut A;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl W {
    pub unsafe fn constructor_1(this: *mut Self) {
        Y::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        Z::constructor_1(&raw mut (*this).__base_1);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base_1));
            }
        });
        (&raw mut (*this).__base.__base.__base.__vptr).write(VPtr::new(&W::__VTABLE_0));
        (&raw mut (*this).__base_1.__base.__base.__vptr).write(VPtr::new(&W::__VTABLE_1));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<W>>) {
        let _a0 = _a0.as_ptr() as *const W;
        Y::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        Z::constructor_2(&raw mut (*this).__base_1, LvalueRef::bind(&(*_a0).__base_1));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base_1));
            }
        });
        (&raw mut (*this).__base.__base.__base.__vptr).write(VPtr::new(&W::__VTABLE_0));
        (&raw mut (*this).__base_1.__base.__base.__vptr).write(VPtr::new(&W::__VTABLE_1));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<W>) {
        let _a0 = _a0.as_ptr() as *mut W;
        Y::constructor_3(&raw mut (*this).__base, RvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        Z::constructor_3(
            &raw mut (*this).__base_1,
            RvalueRef::bind(&mut (*_a0).__base_1),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base_1));
            }
        });
        (&raw mut (*this).__base.__base.__base.__vptr).write(VPtr::new(&W::__VTABLE_0));
        (&raw mut (*this).__base_1.__base.__base.__vptr).write(VPtr::new(&W::__VTABLE_1));
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(b, B::constructor_1());
    let mut ap: *mut A = &mut b.__base as *mut A;
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (!(({
            let __p = ap;
            if __p.is_null() {
                std::ptr::null_mut()
            } else {
                let __p = __p as *mut A;
                let __f = (*__p).__vptr.get().__cast;
                __f(__p, ::std::any::TypeId::of::<B>()) as *mut B
            }
        })
        .is_null())) as i32,
        (!((B::self_(LvalueRef::bind(&raw mut b), ap)).is_null())) as i32,
    );
    object!(dd, D::constructor_1());
    ap = &mut dd.__base.__base as *mut A;
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (!(({
            let __p = ap;
            if __p.is_null() {
                std::ptr::null_mut()
            } else {
                let __p = __p as *mut A;
                let __f = (*__p).__vptr.get().__cast;
                __f(__p, ::std::any::TypeId::of::<D>()) as *mut D
            }
        })
        .is_null())) as i32,
        (!(({
            let __p = ap;
            if __p.is_null() {
                std::ptr::null_mut()
            } else {
                let __p = __p as *mut A;
                let __f = (*__p).__vptr.get().__cast;
                __f(__p, ::std::any::TypeId::of::<C>()) as *mut C
            }
        })
        .is_null())) as i32,
    );
    object!(e, E::constructor_1());
    ap = virtual_base_ptr!(&mut e.__base as *mut L, __vbase_ptr) as *mut A;
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        (!(({
            let __p = ap;
            if __p.is_null() {
                std::ptr::null_mut()
            } else {
                let __p = __p as *mut A;
                let __f = (*__p).__vptr.get().__cast;
                __f(__p, ::std::any::TypeId::of::<L>()) as *mut L
            }
        })
        .is_null())) as i32,
        (!(({
            let __p = ap;
            if __p.is_null() {
                std::ptr::null_mut()
            } else {
                let __p = __p as *mut A;
                let __f = (*__p).__vptr.get().__cast;
                __f(__p, ::std::any::TypeId::of::<M>()) as *mut M
            }
        })
        .is_null())) as i32,
        (!(({
            let __p = ap;
            if __p.is_null() {
                std::ptr::null_mut()
            } else {
                let __p = __p as *mut A;
                let __f = (*__p).__vptr.get().__cast;
                __f(__p, ::std::any::TypeId::of::<E>()) as *mut E
            }
        })
        .is_null())) as i32,
    );
    object!(w, W::constructor_1());
    ap = base_ptr!(&mut w.__base as *mut Y, __base.__base) as *mut A;
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        (!(({
            let __p = ap;
            if __p.is_null() {
                std::ptr::null_mut()
            } else {
                let __p = __p as *mut A;
                let __f = (*__p).__vptr.get().__cast;
                __f(__p, ::std::any::TypeId::of::<X>()) as *mut X
            }
        })
        .is_null())) as i32,
        (!(({
            let __p = ap;
            if __p.is_null() {
                std::ptr::null_mut()
            } else {
                let __p = __p as *mut A;
                let __f = (*__p).__vptr.get().__cast;
                __f(__p, ::std::any::TypeId::of::<Z>()) as *mut Z
            }
        })
        .is_null())) as i32,
        (!(({
            let __p = ap;
            if __p.is_null() {
                std::ptr::null_mut()
            } else {
                let __p = __p as *mut A;
                let __f = (*__p).__vptr.get().__cast;
                __f(__p, ::std::any::TypeId::of::<W>()) as *mut W
            }
        })
        .is_null())) as i32,
    );
    match ::libcc2rs::catch::<()>(&["P1L", "P1M"], || unsafe {
        ::libcc2rs::throw_unsafe(
            Box::leak(Box::new(&mut e as *mut E)) as *mut *mut E,
            "E *",
            [
                ("P1E", |__p| Box::new(__p)),
                ("PK1E", |__p| {
                    Box::new(Box::into_raw(Box::new((*__p) as *const E)))
                }),
                ("P1M", |__p| {
                    Box::new(Box::into_raw(Box::new(
                        (base_ptr!(*__p, __base_1) as *mut M) as *mut M,
                    )))
                }),
                ("PK1M", |__p| {
                    Box::new(Box::into_raw(Box::new(
                        (base_ptr!(*__p, __base_1) as *mut M) as *const M,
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
            if let Some(__thrown) = __caught.get::<*mut *mut L>("P1L") {
                libc::puts(c"L".as_ptr());
            } else if let Some(__thrown) = __caught.get::<*mut *mut M>("P1M") {
                libc::puts(c"M".as_ptr());
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["1L", "1M"], || unsafe {
        ::libcc2rs::throw_unsafe(
            {
                let __p: *mut E = Box::leak(Box::new(<E>::zero_init()));
                E::constructor_2(__p, LvalueRef::bind(&e));
                __p
            },
            "E",
            [
                ("1E", |__p| Box::new(__p)),
                ("1M", |__p| Box::new(base_ptr!(__p, __base_1) as *mut M)),
                ("1A", |__p| {
                    Box::new(virtual_base_ptr!(__p, __vbase_ptr) as *mut A)
                }),
                ("1A", |__p| {
                    Box::new(virtual_base_ptr!(__p, __vbase_ptr) as *mut A)
                }),
            ],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut L>("1L") {
                libc::puts(c"L".as_ptr());
            } else if let Some(__thrown) = __caught.get::<*mut M>("1M") {
                libc::puts(c"M".as_ptr());
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["1X", "1Y"], || unsafe {
        ::libcc2rs::throw_unsafe(
            {
                let __p: *mut W = Box::leak(Box::new(<W>::zero_init()));
                W::constructor_2(__p, LvalueRef::bind(&w));
                __p
            },
            "W",
            [
                ("1W", |__p| Box::new(__p)),
                ("1Y", |__p| Box::new(base_ptr!(__p, __base) as *mut Y)),
                ("1Z", |__p| Box::new(base_ptr!(__p, __base_1) as *mut Z)),
            ],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut X>("1X") {
                libc::puts(c"X".as_ptr());
            } else if let Some(__thrown) = __caught.get::<*mut Y>("1Y") {
                libc::puts(c"Y".as_ptr());
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["..."], || unsafe {
        dynamic_cast_or_throw_0(LvalueRef::bind(&mut b.__base));
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            libc::puts(c"bad".as_ptr());
        }
        _ => unreachable!(),
    };
    return 0;
}
pub static mut in_place_index_1: std::cell::LazyCell<std_in_place_index_t_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_0_>::default() });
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
pub struct std_bad_cast {
    pub __base: std_exception,
}
impl std_bad_cast {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_cast>(c"St8bad_cast"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_bad_cast, __base) as *mut std_bad_cast;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_bad_cast>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_bad_cast, __base) as *mut std_bad_cast;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_bad_cast, __base) as *mut std_bad_cast;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_bad_cast::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_bad_cast,
                __base
            ) as *const std_bad_cast))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_bad_cast>>) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std_bad_cast,
            __base
        ) as *const std_exception))
    }
}
impl std_bad_cast {
    unsafe fn delete_virtual(__p: *mut std_bad_cast) {
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_bad_cast {
    unsafe fn destroy_virtual(this: LvalueRef<std_bad_cast>) {
        let __p = this.as_ptr() as *mut std_bad_cast;
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_bad_cast {
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_bad_cast;
        return c"std::bad_cast".as_ptr();
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_bad_cast>>) {
        let _a0 = _a0.as_ptr() as *const std_bad_cast;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_cast::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std_bad_cast>) {
        let _a0 = _a0.as_ptr() as *mut std_bad_cast;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_cast::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_exception::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_cast::__VTABLE_0));
    }
}
pub unsafe fn dynamic_cast_or_throw_0(object: LvalueRef<A>) -> LvalueRef<B> {
    let object = object.as_ptr() as *mut A;
    {
        let mut p: *mut B = {
            let __p = object;
            if __p.is_null() {
                std::ptr::null_mut()
            } else {
                let __p = __p as *mut A;
                let __f = (*__p).__vptr.get().__cast;
                __f(__p, ::std::any::TypeId::of::<B>()) as *mut B
            }
        };
        if !(p).is_null() {
            return LvalueRef::bind(&mut (*p));
        }
    }
    throwing___throw_bad_cast_2();
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn throwing___throw_bad_cast_2() {
    ::libcc2rs::throw_unsafe(
        {
            let __p: *mut std_bad_cast = Box::leak(Box::new(<std_bad_cast>::zero_init()));
            std_bad_cast::constructor_1(__p);
            __p
        },
        "std::bad_cast",
        [
            ("St8bad_cast", |__p| Box::new(__p)),
            ("St9exception", |__p| {
                Box::new(base_ptr!(__p, __base) as *mut std_exception)
            }),
        ],
    );
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_index_1);
}
