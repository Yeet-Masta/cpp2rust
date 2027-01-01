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
pub struct A {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<A_VTable>,
}
pub struct A_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<A>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<A>),
    pub __destroy: fn(Ptr<A>),
}
impl A {
    const __VTABLE_0: A_VTable = A_VTable {
        __type: TypeInfo::of::<A>(c"1A"),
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
    };
}
impl A {
    fn delete_virtual(__p: Ptr<A>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl A {
    fn destroy_virtual(this: LvalueRef<A>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl A {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<A>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&A::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&A::__VTABLE_0));
    }
}
impl Destructible for A {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&A::__VTABLE_0));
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
pub struct B {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: A,
}
impl B {
    const __VTABLE_0: A_VTable = A_VTable {
        __type: TypeInfo::of::<B>(c"1B"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<B>(offset_of_field!(B, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<B>(offset_of_field!(B, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<B>(offset_of_field!(B, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl B {
    fn delete_virtual(__p: Ptr<B>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl B {
    fn destroy_virtual(this: LvalueRef<B>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl B {
    pub fn self_(this: LvalueRef<Self>, mut p: Ptr<A>) -> Ptr<B> {
        let this = this.as_pointer();
        return {
            let __p = p;
            if __p.is_null() {
                Ptr::<B>::null()
            } else {
                let __p = __p.clone();
                let __f = __p.with(|__s| __s.__vptr).get().__cast;
                __f(__p.clone(), ::std::any::TypeId::of::<B>())
                    .map_or(Ptr::<B>::null(), |__r| *__r.downcast().unwrap())
            }
        };
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<B>>) {
        let _a0 = _a0.const_cast();
        A::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&B::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<B>) {
        let _a0 = _a0.as_pointer();
        A::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&B::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        A::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&B::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct C {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: A,
}
impl C {
    const __VTABLE_0: A_VTable = A_VTable {
        __type: TypeInfo::of::<C>(c"1C"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<C>(offset_of_field!(C, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<C>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<C>(offset_of_field!(C, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<C>(offset_of_field!(C, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl C {
    fn delete_virtual(__p: Ptr<C>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl C {
    fn destroy_virtual(this: LvalueRef<C>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl C {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<C>>) {
        let _a0 = _a0.const_cast();
        A::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&C::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<C>) {
        let _a0 = _a0.as_pointer();
        A::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&C::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        A::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&C::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct D {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: C,
}
impl D {
    const __VTABLE_0: A_VTable = A_VTable {
        __type: TypeInfo::of::<D>(c"1D"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<C>(offset_of_field!(C, __base))
                .derived_ptr::<D>(offset_of_field!(D, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<C>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<C>(offset_of_field!(C, __base))
                .derived_ptr::<D>(offset_of_field!(D, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<C>(offset_of_field!(C, __base))
                .derived_ptr::<D>(offset_of_field!(D, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl D {
    fn delete_virtual(__p: Ptr<D>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl D {
    fn destroy_virtual(this: LvalueRef<D>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl D {
    pub fn constructor_1(this: Ptr<Self>) {
        C::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr).write(VPtr::new(&D::__VTABLE_0));
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<D>>) {
        let _a0 = _a0.const_cast();
        C::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr).write(VPtr::new(&D::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<D>) {
        let _a0 = _a0.as_pointer();
        C::constructor_3(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr).write(VPtr::new(&D::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct L {
    #[offset(0)]
    #[byte_size(8)]
    #[not_assigned]
    pub __vbase_ptr: Ptr<A>,
    #[offset(8)]
    #[byte_size(8)]
    pub __vbase: VirtualBase<A>,
}
impl L {
    const __VTABLE_0: A_VTable = A_VTable {
        __type: TypeInfo::of::<L>(c"1L"),
        __cast: |__this, __type| {
            let __p = VirtualBase::<A>::owner::<L>(&(__this));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<L>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = VirtualBase::<A>::owner::<L>(&(__this));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = VirtualBase::<A>::owner::<L>(&(__this));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl L {
    fn delete_virtual(__p: Ptr<L>) {
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl L {
    fn destroy_virtual(this: LvalueRef<L>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl L {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<L>>) {
        Self::constructor_2_base(this, true, _a0)
    }
    pub fn constructor_2_base(this: Ptr<Self>, __complete: bool, _a0: LvalueRef<Const<L>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            A::constructor_2(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
                LvalueRef::bind(field!(_a0, __vbase_ptr).cloned()),
            );
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
            }
        });
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr).write(VPtr::new(&L::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<L>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub fn constructor_3_base(this: Ptr<Self>, __complete: bool, _a0: RvalueRef<L>) {
        let _a0 = _a0.as_pointer();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            A::constructor_2(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
                LvalueRef::bind({ (*_a0.upgrade().deref()).__vbase_ptr.clone() }),
            );
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
            }
        });
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr).write(VPtr::new(&L::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        Self::constructor_1_base(this, true)
    }
    pub fn constructor_1_base(this: Ptr<Self>, __complete: bool) {
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            A::constructor_1(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
            }
        });
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr).write(VPtr::new(&L::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct M {
    #[offset(0)]
    #[byte_size(8)]
    #[not_assigned]
    pub __vbase_ptr: Ptr<A>,
    #[offset(8)]
    #[byte_size(8)]
    pub __vbase: VirtualBase<A>,
}
impl M {
    const __VTABLE_0: A_VTable = A_VTable {
        __type: TypeInfo::of::<M>(c"1M"),
        __cast: |__this, __type| {
            let __p = VirtualBase::<A>::owner::<M>(&(__this));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<M>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = VirtualBase::<A>::owner::<M>(&(__this));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = VirtualBase::<A>::owner::<M>(&(__this));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl M {
    fn delete_virtual(__p: Ptr<M>) {
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl M {
    fn destroy_virtual(this: LvalueRef<M>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl M {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<M>>) {
        Self::constructor_2_base(this, true, _a0)
    }
    pub fn constructor_2_base(this: Ptr<Self>, __complete: bool, _a0: LvalueRef<Const<M>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            A::constructor_2(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
                LvalueRef::bind(field!(_a0, __vbase_ptr).cloned()),
            );
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
            }
        });
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr).write(VPtr::new(&M::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<M>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub fn constructor_3_base(this: Ptr<Self>, __complete: bool, _a0: RvalueRef<M>) {
        let _a0 = _a0.as_pointer();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            A::constructor_2(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
                LvalueRef::bind({ (*_a0.upgrade().deref()).__vbase_ptr.clone() }),
            );
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
            }
        });
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr).write(VPtr::new(&M::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        Self::constructor_1_base(this, true)
    }
    pub fn constructor_1_base(this: Ptr<Self>, __complete: bool) {
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            A::constructor_1(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
            }
        });
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr).write(VPtr::new(&M::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(48)]
pub struct E {
    #[offset(0)]
    #[byte_size(8)]
    #[not_assigned]
    pub __vbase_ptr: Ptr<A>,
    #[not_assigned]
    #[offset(8)]
    #[byte_size(8)]
    pub __vbase: VirtualBase<A>,
    #[offset(16)]
    #[byte_size(16)]
    pub __base: L,
    #[offset(32)]
    #[byte_size(16)]
    pub __base_1: M,
}
impl E {
    const __VTABLE_0: A_VTable = A_VTable {
        __type: TypeInfo::of::<E>(c"1E"),
        __cast: |__this, __type| {
            let __p = VirtualBase::<A>::owner::<E>(&(__this));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<E>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<L>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<M>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base_1)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<(M, E)>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = VirtualBase::<A>::owner::<E>(&(__this));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = VirtualBase::<A>::owner::<E>(&(__this));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl E {
    fn delete_virtual(__p: Ptr<E>) {
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl E {
    fn destroy_virtual(this: LvalueRef<E>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl E {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<E>>) {
        Self::constructor_2_base(this, true, _a0)
    }
    pub fn constructor_2_base(this: Ptr<Self>, __complete: bool, _a0: LvalueRef<Const<E>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            A::constructor_2(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
                LvalueRef::bind(field!(_a0, __vbase_ptr).cloned()),
            );
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
            }
        });
        (field_ptr!(field_ptr!(this, __base), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        L::constructor_2_base(
            field_ptr!(this, __base),
            false,
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        (field_ptr!(field_ptr!(this, __base_1), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        M::constructor_2_base(
            field_ptr!(this, __base_1),
            false,
            LvalueRef::bind(field_ptr!(_a0, __base_1)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base_1)));
            }
        });
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr).write(VPtr::new(&E::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<E>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub fn constructor_3_base(this: Ptr<Self>, __complete: bool, _a0: RvalueRef<E>) {
        let _a0 = _a0.as_pointer();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            A::constructor_2(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
                LvalueRef::bind({ (*_a0.upgrade().deref()).__vbase_ptr.clone() }),
            );
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
            }
        });
        (field_ptr!(field_ptr!(this, __base), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        L::constructor_3_base(
            field_ptr!(this, __base),
            false,
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        (field_ptr!(field_ptr!(this, __base_1), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        M::constructor_3_base(
            field_ptr!(this, __base_1),
            false,
            RvalueRef::bind(field_ptr!(_a0, __base_1)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base_1)));
            }
        });
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr).write(VPtr::new(&E::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        Self::constructor_1_base(this, true)
    }
    pub fn constructor_1_base(this: Ptr<Self>, __complete: bool) {
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            A::constructor_1(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
            }
        });
        (field_ptr!(field_ptr!(this, __base), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        L::constructor_1_base(field_ptr!(this, __base), false);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        (field_ptr!(field_ptr!(this, __base_1), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        M::constructor_1_base(field_ptr!(this, __base_1), false);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base_1)));
            }
        });
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr).write(VPtr::new(&E::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct X {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: A,
}
impl X {
    const __VTABLE_0: A_VTable = A_VTable {
        __type: TypeInfo::of::<X>(c"1X"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<X>(offset_of_field!(X, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<X>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<X>(offset_of_field!(X, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<X>(offset_of_field!(X, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl X {
    fn delete_virtual(__p: Ptr<X>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl X {
    fn destroy_virtual(this: LvalueRef<X>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl X {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<X>>) {
        let _a0 = _a0.const_cast();
        A::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&X::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<X>) {
        let _a0 = _a0.as_pointer();
        A::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&X::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        A::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&X::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct Y {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: X,
}
impl Y {
    const __VTABLE_0: A_VTable = A_VTable {
        __type: TypeInfo::of::<Y>(c"1Y"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<X>(offset_of_field!(X, __base))
                .derived_ptr::<Y>(offset_of_field!(Y, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Y>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<X>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<X>(offset_of_field!(X, __base))
                .derived_ptr::<Y>(offset_of_field!(Y, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<X>(offset_of_field!(X, __base))
                .derived_ptr::<Y>(offset_of_field!(Y, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl Y {
    fn delete_virtual(__p: Ptr<Y>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Y {
    fn destroy_virtual(this: LvalueRef<Y>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Y {
    pub fn constructor_1(this: Ptr<Self>) {
        X::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr).write(VPtr::new(&Y::__VTABLE_0));
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Y>>) {
        let _a0 = _a0.const_cast();
        X::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr).write(VPtr::new(&Y::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Y>) {
        let _a0 = _a0.as_pointer();
        X::constructor_3(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr).write(VPtr::new(&Y::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct Z {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: X,
}
impl Z {
    const __VTABLE_0: A_VTable = A_VTable {
        __type: TypeInfo::of::<Z>(c"1Z"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<X>(offset_of_field!(X, __base))
                .derived_ptr::<Z>(offset_of_field!(Z, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Z>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<X>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<X>(offset_of_field!(X, __base))
                .derived_ptr::<Z>(offset_of_field!(Z, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<X>(offset_of_field!(X, __base))
                .derived_ptr::<Z>(offset_of_field!(Z, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl Z {
    fn delete_virtual(__p: Ptr<Z>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Z {
    fn destroy_virtual(this: LvalueRef<Z>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Z {
    pub fn constructor_1(this: Ptr<Self>) {
        X::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr).write(VPtr::new(&Z::__VTABLE_0));
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Z>>) {
        let _a0 = _a0.const_cast();
        X::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr).write(VPtr::new(&Z::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Z>) {
        let _a0 = _a0.as_pointer();
        X::constructor_3(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr).write(VPtr::new(&Z::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct W {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: Y,
    #[offset(8)]
    #[byte_size(8)]
    pub __base_1: Z,
}
impl W {
    const __VTABLE_0: A_VTable = A_VTable {
        __type: TypeInfo::of::<W>(c"1W"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<X>(offset_of_field!(X, __base))
                .derived_ptr::<Y>(offset_of_field!(Y, __base))
                .derived_ptr::<W>(offset_of_field!(W, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<W>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<Y>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<X>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
                        .clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<Z>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base_1)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<X>(offset_of_field!(X, __base))
                .derived_ptr::<Y>(offset_of_field!(Y, __base))
                .derived_ptr::<W>(offset_of_field!(W, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<X>(offset_of_field!(X, __base))
                .derived_ptr::<Y>(offset_of_field!(Y, __base))
                .derived_ptr::<W>(offset_of_field!(W, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
    const __VTABLE_1: A_VTable = A_VTable {
        __type: TypeInfo::of::<W>(c"1W"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<X>(offset_of_field!(X, __base))
                .derived_ptr::<Z>(offset_of_field!(Z, __base))
                .derived_ptr::<W>(offset_of_field!(W, __base_1));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<W>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<Y>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<X>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| field_ptr!(field_ptr!(__p, __base_1), __base))
                        .clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<Z>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base_1)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<X>(offset_of_field!(X, __base))
                .derived_ptr::<Z>(offset_of_field!(Z, __base))
                .derived_ptr::<W>(offset_of_field!(W, __base_1));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<X>(offset_of_field!(X, __base))
                .derived_ptr::<Z>(offset_of_field!(Z, __base))
                .derived_ptr::<W>(offset_of_field!(W, __base_1));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl W {
    fn delete_virtual(__p: Ptr<W>) {
        let __p = (__p)
            .map_non_null(|__p| field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl W {
    fn destroy_virtual(this: LvalueRef<W>) {
        let __p = this.as_pointer();
        let __p = (__p)
            .map_non_null(|__p| field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl W {
    pub fn constructor_1(this: Ptr<Self>) {
        Y::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        Z::constructor_1(field_ptr!(this, __base_1));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base_1)));
            }
        });
        field!(field!(field!(field!(this, __base), __base), __base), __vptr)
            .write(VPtr::new(&W::__VTABLE_0));
        field!(
            field!(field!(field!(this, __base_1), __base), __base),
            __vptr
        )
        .write(VPtr::new(&W::__VTABLE_1));
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<W>>) {
        let _a0 = _a0.const_cast();
        Y::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        Z::constructor_2(
            field_ptr!(this, __base_1),
            LvalueRef::bind(field_ptr!(_a0, __base_1)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base_1)));
            }
        });
        field!(field!(field!(field!(this, __base), __base), __base), __vptr)
            .write(VPtr::new(&W::__VTABLE_0));
        field!(
            field!(field!(field!(this, __base_1), __base), __base),
            __vptr
        )
        .write(VPtr::new(&W::__VTABLE_1));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<W>) {
        let _a0 = _a0.as_pointer();
        Y::constructor_3(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        Z::constructor_3(
            field_ptr!(this, __base_1),
            RvalueRef::bind(field_ptr!(_a0, __base_1)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base_1)));
            }
        });
        field!(field!(field!(field!(this, __base), __base), __base), __vptr)
            .write(VPtr::new(&W::__VTABLE_0));
        field!(
            field!(field!(field!(this, __base_1), __base), __base),
            __vptr
        )
        .write(VPtr::new(&W::__VTABLE_1));
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(b, B::constructor_1());
    let mut ap: Ptr<A> = (field_ptr!(b.as_pointer(), __base)).reinterpret_cast::<A>();
    printf!(
        b"%d %d\n",
        (!(({
            let __p = (ap).clone();
            if __p.is_null() {
                Ptr::<B>::null()
            } else {
                let __p = __p.clone();
                let __f = __p.with(|__s| __s.__vptr).get().__cast;
                __f(__p.clone(), ::std::any::TypeId::of::<B>())
                    .map_or(Ptr::<B>::null(), |__r| *__r.downcast().unwrap())
            }
        })
        .is_null())) as i32,
        (!(({ B::self_(LvalueRef::bind(b.as_pointer()), (ap).clone(),) }).is_null())) as i32
    );
    object!(dd, D::constructor_1());
    ap = (field_ptr!(field_ptr!(dd.as_pointer(), __base), __base)).reinterpret_cast::<A>();
    printf!(
        b"%d %d\n",
        (!(({
            let __p = (ap).clone();
            if __p.is_null() {
                Ptr::<D>::null()
            } else {
                let __p = __p.clone();
                let __f = __p.with(|__s| __s.__vptr).get().__cast;
                __f(__p.clone(), ::std::any::TypeId::of::<D>())
                    .map_or(Ptr::<D>::null(), |__r| *__r.downcast().unwrap())
            }
        })
        .is_null())) as i32,
        (!(({
            let __p = (ap).clone();
            if __p.is_null() {
                Ptr::<C>::null()
            } else {
                let __p = __p.clone();
                let __f = __p.with(|__s| __s.__vptr).get().__cast;
                __f(__p.clone(), ::std::any::TypeId::of::<C>())
                    .map_or(Ptr::<C>::null(), |__r| *__r.downcast().unwrap())
            }
        })
        .is_null())) as i32
    );
    object!(e, E::constructor_1());
    ap = ((field_ptr!(e.as_pointer(), __base)).reinterpret_cast::<L>())
        .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
    printf!(
        b"%d %d %d\n",
        (!(({
            let __p = (ap).clone();
            if __p.is_null() {
                Ptr::<L>::null()
            } else {
                let __p = __p.clone();
                let __f = __p.with(|__s| __s.__vptr).get().__cast;
                __f(__p.clone(), ::std::any::TypeId::of::<L>())
                    .map_or(Ptr::<L>::null(), |__r| *__r.downcast().unwrap())
            }
        })
        .is_null())) as i32,
        (!(({
            let __p = (ap).clone();
            if __p.is_null() {
                Ptr::<M>::null()
            } else {
                let __p = __p.clone();
                let __f = __p.with(|__s| __s.__vptr).get().__cast;
                __f(__p.clone(), ::std::any::TypeId::of::<M>())
                    .map_or(Ptr::<M>::null(), |__r| *__r.downcast().unwrap())
            }
        })
        .is_null())) as i32,
        (!(({
            let __p = (ap).clone();
            if __p.is_null() {
                Ptr::<E>::null()
            } else {
                let __p = __p.clone();
                let __f = __p.with(|__s| __s.__vptr).get().__cast;
                __f(__p.clone(), ::std::any::TypeId::of::<E>())
                    .map_or(Ptr::<E>::null(), |__r| *__r.downcast().unwrap())
            }
        })
        .is_null())) as i32
    );
    object!(w, W::constructor_1());
    ap = ((field_ptr!(w.as_pointer(), __base)).reinterpret_cast::<Y>())
        .map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
    printf!(
        b"%d %d %d\n",
        (!(({
            let __p = (ap).clone();
            if __p.is_null() {
                Ptr::<X>::null()
            } else {
                let __p = __p.clone();
                let __f = __p.with(|__s| __s.__vptr).get().__cast;
                __f(__p.clone(), ::std::any::TypeId::of::<X>())
                    .map_or(Ptr::<X>::null(), |__r| *__r.downcast().unwrap())
            }
        })
        .is_null())) as i32,
        (!(({
            let __p = (ap).clone();
            if __p.is_null() {
                Ptr::<Z>::null()
            } else {
                let __p = __p.clone();
                let __f = __p.with(|__s| __s.__vptr).get().__cast;
                __f(__p.clone(), ::std::any::TypeId::of::<Z>())
                    .map_or(Ptr::<Z>::null(), |__r| *__r.downcast().unwrap())
            }
        })
        .is_null())) as i32,
        (!(({
            let __p = (ap).clone();
            if __p.is_null() {
                Ptr::<W>::null()
            } else {
                let __p = __p.clone();
                let __f = __p.with(|__s| __s.__vptr).get().__cast;
                __f(__p.clone(), ::std::any::TypeId::of::<W>())
                    .map_or(Ptr::<W>::null(), |__r| *__r.downcast().unwrap())
            }
        })
        .is_null())) as i32
    );
    match ::libcc2rs::catch::<()>(&["P1L", "P1M"], || {
        ::libcc2rs::throw(
            Ptr::alloc(e.as_pointer()),
            "E *",
            [
                ("P1E", |__p| Box::new(__p)),
                ("PK1E", |__p| Box::new(Ptr::alloc(__p.read()))),
                ("P1M", |__p| {
                    Box::new(Ptr::alloc(
                        (__p.read()).map_non_null(|__p| field_ptr!(__p, __base_1)),
                    ))
                }),
                ("PK1M", |__p| {
                    Box::new(Ptr::alloc(
                        (__p.read()).map_non_null(|__p| field_ptr!(__p, __base_1)),
                    ))
                }),
                ("P1A", |__p| {
                    Box::new(Ptr::alloc(
                        (__p.read()).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone())),
                    ))
                }),
                ("PK1A", |__p| {
                    Box::new(Ptr::alloc(
                        (__p.read()).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone())),
                    ))
                }),
                ("P1A", |__p| {
                    Box::new(Ptr::alloc(
                        (__p.read()).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone())),
                    ))
                }),
                ("PK1A", |__p| {
                    Box::new(Ptr::alloc(
                        (__p.read()).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone())),
                    ))
                }),
                ("Pv", |__p| Box::new(Ptr::alloc(__p.read().to_any()))),
                ("PKv", |__p| Box::new(Ptr::alloc(__p.read().to_any()))),
            ],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<Ptr<L>>>("P1L") {
                {
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"L")).to_c_u8_bytes();
                    __bytes.push(b'\n');
                    match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                        true => __bytes.len() as i32,
                        false => -1,
                    }
                };
            } else if let Some(__thrown) = __caught.get::<Ptr<Ptr<M>>>("P1M") {
                {
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"M")).to_c_u8_bytes();
                    __bytes.push(b'\n');
                    match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                        true => __bytes.len() as i32,
                        false => -1,
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["1L", "1M"], || {
        ::libcc2rs::throw(
            {
                let __p = Ptr::alloc(<E as ZeroInitialization>::zero_init());
                E::constructor_2(__p.clone(), LvalueRef::bind(e.as_pointer()));
                __p
            },
            "E",
            [
                ("1E", |__p| Box::new(__p)),
                ("1M", |__p| {
                    Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base_1)))
                }),
                ("1A", |__p| {
                    Box::new((__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone())))
                }),
                ("1A", |__p| {
                    Box::new((__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone())))
                }),
            ],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<L>>("1L") {
                {
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"L")).to_c_u8_bytes();
                    __bytes.push(b'\n');
                    match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                        true => __bytes.len() as i32,
                        false => -1,
                    }
                };
            } else if let Some(__thrown) = __caught.get::<Ptr<M>>("1M") {
                {
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"M")).to_c_u8_bytes();
                    __bytes.push(b'\n');
                    match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                        true => __bytes.len() as i32,
                        false => -1,
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["1X", "1Y"], || {
        ::libcc2rs::throw(
            {
                let __p = Ptr::alloc(<W as ZeroInitialization>::zero_init());
                W::constructor_2(__p.clone(), LvalueRef::bind(w.as_pointer()));
                __p
            },
            "W",
            [
                ("1W", |__p| Box::new(__p)),
                ("1Y", |__p| {
                    Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                }),
                ("1Z", |__p| {
                    Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base_1)))
                }),
            ],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<X>>("1X") {
                {
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"X")).to_c_u8_bytes();
                    __bytes.push(b'\n');
                    match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                        true => __bytes.len() as i32,
                        false => -1,
                    }
                };
            } else if let Some(__thrown) = __caught.get::<Ptr<Y>>("1Y") {
                {
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"Y")).to_c_u8_bytes();
                    __bytes.push(b'\n');
                    match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                        true => __bytes.len() as i32,
                        false => -1,
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["..."], || {
        {
            dynamic_cast_or_throw_0(LvalueRef::bind(field_ptr!(b.as_pointer(), __base)))
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            {
                let mut __bytes = (Ptr::<i8>::from_string_literal(b"bad")).to_c_u8_bytes();
                __bytes.push(b'\n');
                match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                    true => __bytes.len() as i32,
                    false => -1,
                }
            };
        }
        _ => unreachable!(),
    };
    return 0;
}
thread_local!(
    pub static in_place_index_1: Value<std_in_place_index_t_0_> =
        Rc::new(RefCell::new(<std_in_place_index_t_0_>::default()));
);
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
pub struct std_bad_cast {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_exception,
}
impl std_bad_cast {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_cast>(c"St8bad_cast"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std_bad_cast>(offset_of_field!(std_bad_cast, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_bad_cast>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std_bad_cast>(offset_of_field!(std_bad_cast, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std_bad_cast>(offset_of_field!(std_bad_cast, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_bad_cast::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_bad_cast>(offset_of_field!(std_bad_cast, __base)),
            ))
        },
    };
    pub fn what_virtual(this: LvalueRef<Const<std_bad_cast>>) -> Ptr<i8> {
        std_exception::what_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std_bad_cast {
    fn delete_virtual(__p: Ptr<std_bad_cast>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_bad_cast {
    fn destroy_virtual(this: LvalueRef<std_bad_cast>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_bad_cast {
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"std::bad_cast");
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_bad_cast>>) {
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_cast::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std_bad_cast>) {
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_cast::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_exception::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_cast::__VTABLE_0));
    }
}
pub fn dynamic_cast_or_throw_0(object: LvalueRef<A>) -> LvalueRef<B> {
    let object = object.as_pointer();
    {
        let mut p: Ptr<B> = {
            let __p = (object).clone();
            if __p.is_null() {
                Ptr::<B>::null()
            } else {
                let __p = __p.clone();
                let __f = __p.with(|__s| __s.__vptr).get().__cast;
                __f(__p.clone(), ::std::any::TypeId::of::<B>())
                    .map_or(Ptr::<B>::null(), |__r| *__r.downcast().unwrap())
            }
        };
        if !(p).is_null() {
            return LvalueRef::bind(p);
        }
    }
    ({ throwing___throw_bad_cast_2() });
    panic!("ub: non-void function does not return a value")
}
pub fn throwing___throw_bad_cast_2() {
    ::libcc2rs::throw(
        {
            let __p = Ptr::alloc(<std_bad_cast as ZeroInitialization>::zero_init());
            std_bad_cast::constructor_1(__p.clone());
            __p
        },
        "std::bad_cast",
        [
            ("St8bad_cast", |__p| Box::new(__p)),
            ("St9exception", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
            }),
        ],
    );
}
#[derive(
    Clone,
    Copy,
    Default,
    ByteRepr,
    VaArg,
    FnPtrArg,
    ZeroInitialization,
    Destructible,
    TriviallyDestructible,
)]
#[byte_size(1)]
pub struct std_in_place_index_t_0_;
pub fn __cpp2rust_init_globals() {
    let _ = in_place_index_1.with(|_| ());
}
