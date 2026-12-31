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
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(32)]
pub struct itimerspec {
    #[offset(0)]
    #[byte_size(16)]
    pub it_interval: libcc2rs::Timespec,
    #[offset(16)]
    #[byte_size(16)]
    pub it_value: libcc2rs::Timespec,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct sigval {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl sigval {
    pub fn sival_int(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn sival_ptr(this: Ptr<Self>) -> Ptr<AnyPtr> {
        this.reinterpret_cast()
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, MoveAssignable)]
#[byte_size(48)]
pub struct A {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<A_VTable>,
    #[offset(8)]
    pub a: i32,
    #[offset(16)]
    #[byte_size(32)]
    pub s: Vec<i8>,
}
pub struct A_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<A>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<A>),
    pub __destroy: fn(Ptr<A>),
    pub f: fn(LvalueRef<Const<A>>) -> i32,
    pub g: fn(LvalueRef<A>) -> i32,
}
impl A {
    const __VTABLE_0: A_VTable = A_VTable {
        __type: TypeInfo::of::<A>(c"1A"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<A>() {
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
        f: |__this| A::f(LvalueRef::bind(__this.const_cast())),
        g: |__this| A::g(LvalueRef::bind(__this.as_pointer())),
    };
    pub fn f_virtual(this: LvalueRef<Const<A>>) -> i32 {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().f;
        __f(this)
    }
    pub fn g_virtual(this: LvalueRef<A>) -> i32 {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().g;
        __f(this)
    }
}
impl Polymorphic for A {
    fn dynamic_cast<__D: 'static>(__p: Ptr<A>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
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
    pub fn constructor_1(this: Ptr<Self>, mut a: i32) {
        field!(this, __vptr).write(VPtr::new(&A::__VTABLE_0));
        field!(this, a).write(a);
        field!(this, s).write({
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"s")).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
        printf!(b"A%d ", a);
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<A>>) {
        let o = o.const_cast();
        field!(this, __vptr).write(VPtr::new(&A::__VTABLE_0));
        field!(this, a).write(o.with(|__s| __s.a));
        field!(this, s).write(((*o.upgrade().deref()).s).clone());
        printf!(b"cA ");
    }
    pub fn f(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return this.with(|__s| __s.a);
    }
    pub fn g(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return (10 * this.with(|__s| __s.a));
    }
}
impl CopyAssignable for A {
    fn copy_assign(this: LvalueRef<Self>, o: LvalueRef<Const<A>>) -> LvalueRef<A> {
        let this = this.as_pointer();
        let o = o.const_cast();
        field!(this, a).write(o.with(|__s| __s.a));
        printf!(b"=A ");
        return LvalueRef::bind((this).clone());
    }
}
impl Destructible for A {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&A::__VTABLE_0));
        printf!(b"~A%d ", this.with(|__s| __s.a));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, s)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(64)]
pub struct B {
    #[offset(0)]
    #[byte_size(8)]
    #[not_assigned]
    pub __vbase_ptr: Ptr<A>,
    #[offset(8)]
    #[byte_size(48)]
    pub __vbase: VirtualBase<A>,
    #[offset(56)]
    pub b: i32,
}
impl B {
    const __VTABLE_0: A_VTable = A_VTable {
        __type: TypeInfo::of::<B>(c"1B"),
        __cast: |__this, __type| {
            let __p = VirtualBase::<A>::owner::<B>(&(__this));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<B>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<A>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
                        .clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = VirtualBase::<A>::owner::<B>(&(__this));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = VirtualBase::<A>::owner::<B>(&(__this));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        f: |__this| {
            B::f(LvalueRef::bind(VirtualBase::<A>::owner::<B>(
                &(__this.const_cast()),
            )))
        },
        g: |__this| {
            A::g(LvalueRef::bind(
                (VirtualBase::<A>::owner::<B>(&(__this.as_pointer())))
                    .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone())),
            ))
        },
    };
    pub fn f_virtual(this: LvalueRef<Const<B>>) -> i32 {
        A::f_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone())),
        ))
    }
}
impl Upcast<A> for B {
    fn upcast(__p: Ptr<B>) -> Ptr<A> {
        (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
    }
}
impl Polymorphic for B {
    fn dynamic_cast<__D: 'static>(__p: Ptr<B>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl B {
    fn delete_virtual(__p: Ptr<B>) {
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl B {
    fn destroy_virtual(this: LvalueRef<B>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl B {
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
            A::constructor_1(this.clone().with(|__s| __s.__vbase_ptr.clone()), 20);
        }
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr).write(VPtr::new(&B::__VTABLE_0));
        field!(this, b).write(2);
        printf!(
            b"B%d%d ",
            this.with(|__s| __s.__vbase_ptr.clone()).with(|__s| __s.a),
            ({ B::f_virtual(LvalueRef::bind(this.clone()),) })
        );
    }
    pub fn f(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return (100 + this.with(|__s| __s.b));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<B>>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub fn constructor_3_base(this: Ptr<Self>, __complete: bool, _a0: LvalueRef<Const<B>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            A::constructor_2(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
                LvalueRef::bind(_a0.with(|__s| __s.__vbase_ptr.clone())),
            );
        }
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr).write(VPtr::new(&B::__VTABLE_0));
        field!(this, b).write(_a0.with(|__s| __s.b));
    }
}
impl Destructible for B {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr).write(VPtr::new(&B::__VTABLE_0));
        printf!(b"~B%d ", ({ B::f_virtual(LvalueRef::bind(this.clone()),) }));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(72)]
pub struct C {
    #[offset(8)]
    #[byte_size(8)]
    #[not_assigned]
    pub __vbase_ptr: Ptr<A>,
    #[offset(16)]
    #[byte_size(48)]
    pub __vbase: VirtualBase<A>,
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<C_VTable>,
    #[offset(64)]
    pub c: i32,
}
pub struct C_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<C>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub h: fn(LvalueRef<C>) -> i32,
}
impl C {
    const __VTABLE_0: A_VTable = A_VTable {
        __type: TypeInfo::of::<C>(c"1C"),
        __cast: |__this, __type| {
            let __p = VirtualBase::<A>::owner::<C>(&(__this));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<C>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<A>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
                        .clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = VirtualBase::<A>::owner::<C>(&(__this));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = VirtualBase::<A>::owner::<C>(&(__this));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        f: |__this| {
            A::f(LvalueRef::bind(
                (VirtualBase::<A>::owner::<C>(&(__this.const_cast())))
                    .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone())),
            ))
        },
        g: |__this| {
            C::g(LvalueRef::bind(VirtualBase::<A>::owner::<C>(
                &(__this.as_pointer()),
            )))
        },
    };
    const __VTABLE_1: C_VTable = C_VTable {
        __type: TypeInfo::of::<C>(c"1C"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<C>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<A>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
                        .clone(),
                ));
            }
            None
        },
        h: |__this| C::h(LvalueRef::bind(__this.as_pointer())),
    };
    pub fn g_virtual(this: LvalueRef<C>) -> i32 {
        A::g_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone())),
        ))
    }
    pub fn h_virtual(this: LvalueRef<C>) -> i32 {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().h;
        __f(this)
    }
}
impl Upcast<A> for C {
    fn upcast(__p: Ptr<C>) -> Ptr<A> {
        (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
    }
}
impl Polymorphic for C {
    fn dynamic_cast<__D: 'static>(__p: Ptr<C>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl C {
    fn delete_virtual(__p: Ptr<C>) {
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl C {
    fn destroy_virtual(this: LvalueRef<C>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl C {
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
            A::constructor_1(this.clone().with(|__s| __s.__vbase_ptr.clone()), 30);
        }
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr).write(VPtr::new(&C::__VTABLE_0));
        field!(this, __vptr).write(VPtr::new(&C::__VTABLE_1));
        field!(this, c).write(3);
        printf!(
            b"C%d ",
            ({ A::f_virtual(LvalueRef::bind(this.with(|__s| __s.__vbase_ptr.clone())),) })
        );
    }
    pub fn g(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return ((200 + this.with(|__s| __s.c))
            + this.with(|__s| __s.__vbase_ptr.clone()).with(|__s| __s.a));
    }
    pub fn h(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return this.with(|__s| __s.c);
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<C>>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub fn constructor_3_base(this: Ptr<Self>, __complete: bool, _a0: LvalueRef<Const<C>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            A::constructor_2(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
                LvalueRef::bind(_a0.with(|__s| __s.__vbase_ptr.clone())),
            );
        }
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr).write(VPtr::new(&C::__VTABLE_0));
        field!(this, __vptr).write(VPtr::new(&C::__VTABLE_1));
        field!(this, c).write(_a0.with(|__s| __s.c));
    }
}
impl Destructible for C {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr).write(VPtr::new(&C::__VTABLE_0));
        field!(this, __vptr).write(VPtr::new(&C::__VTABLE_1));
        printf!(b"~C ");
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(200)]
pub struct D {
    #[offset(0)]
    #[byte_size(8)]
    #[not_assigned]
    pub __vbase_ptr: Ptr<A>,
    #[not_assigned]
    #[offset(8)]
    #[byte_size(48)]
    pub __vbase: VirtualBase<A>,
    #[offset(56)]
    #[byte_size(64)]
    pub __base: B,
    #[offset(120)]
    #[byte_size(72)]
    pub __base_1: C,
    #[offset(192)]
    pub d: i32,
}
impl D {
    const __VTABLE_0: A_VTable = A_VTable {
        __type: TypeInfo::of::<D>(c"1D"),
        __cast: |__this, __type| {
            let __p = VirtualBase::<A>::owner::<D>(&(__this));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<D>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<A>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
                        .clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<B>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<C>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base_1)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = VirtualBase::<A>::owner::<D>(&(__this));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = VirtualBase::<A>::owner::<D>(&(__this));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        f: |__this| {
            B::f(LvalueRef::bind(
                (VirtualBase::<A>::owner::<D>(&(__this.const_cast())))
                    .map_non_null(|__p| field_ptr!(__p, __base)),
            ))
        },
        g: |__this| {
            C::g(LvalueRef::bind(
                (VirtualBase::<A>::owner::<D>(&(__this.as_pointer())))
                    .map_non_null(|__p| field_ptr!(__p, __base_1)),
            ))
        },
    };
    const __VTABLE_1: C_VTable = C_VTable {
        __type: TypeInfo::of::<D>(c"1D"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<D>(offset_of_field!(D, __base_1));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<D>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<A>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
                        .clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<B>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<C>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base_1)).clone(),
                ));
            }
            None
        },
        h: |__this| {
            D::h(LvalueRef::bind(
                (__this.as_pointer()).derived_ptr::<D>(offset_of_field!(D, __base_1)),
            ))
        },
    };
    pub fn h_virtual(this: LvalueRef<D>) -> i32 {
        C::h_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base_1)),
        ))
    }
}
impl Upcast<A> for D {
    fn upcast(__p: Ptr<D>) -> Ptr<A> {
        (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
    }
}
impl Upcast<B> for D {
    fn upcast(__p: Ptr<D>) -> Ptr<B> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<D> for B {
    fn downcast(__p: Ptr<B>) -> Ptr<D> {
        (__p).map_non_null(|__p| __p.derived_ptr::<D>(offset_of_field!(D, __base)))
    }
}
impl Upcast<C> for D {
    fn upcast(__p: Ptr<D>) -> Ptr<C> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base_1))
    }
}
impl Downcast<D> for C {
    fn downcast(__p: Ptr<C>) -> Ptr<D> {
        (__p).map_non_null(|__p| __p.derived_ptr::<D>(offset_of_field!(D, __base_1)))
    }
}
impl Polymorphic for D {
    fn dynamic_cast<__D: 'static>(__p: Ptr<D>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl D {
    fn delete_virtual(__p: Ptr<D>) {
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl D {
    fn destroy_virtual(this: LvalueRef<D>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl D {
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
            A::constructor_1(this.clone().with(|__s| __s.__vbase_ptr.clone()), 5);
        }
        (field_ptr!((field_ptr!(this, __base)), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        B::constructor_1_base(field_ptr!(this, __base), false);
        (field_ptr!((field_ptr!(this, __base_1)), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        C::constructor_1_base(field_ptr!(this, __base_1), false);
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr).write(VPtr::new(&D::__VTABLE_0));
        field!(field!(this, __base_1), __vptr).write(VPtr::new(&D::__VTABLE_1));
        field!(this, d).write(4);
        printf!(
            b"D%d ",
            ({ B::f_virtual(LvalueRef::bind(field_ptr!(this, __base)),) })
        );
    }
    pub fn constructor_2(this: Ptr<Self>, mut x: i32) {
        Self::constructor_2_base(this, true, x)
    }
    pub fn constructor_2_base(this: Ptr<Self>, __complete: bool, mut x: i32) {
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            A::constructor_1(this.clone().with(|__s| __s.__vbase_ptr.clone()), x);
        }
        (field_ptr!((field_ptr!(this, __base)), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        B::constructor_1_base(field_ptr!(this, __base), false);
        (field_ptr!((field_ptr!(this, __base_1)), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        C::constructor_1_base(field_ptr!(this, __base_1), false);
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr).write(VPtr::new(&D::__VTABLE_0));
        field!(field!(this, __base_1), __vptr).write(VPtr::new(&D::__VTABLE_1));
        field!(this, d).write(x);
    }
    pub fn h(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return (this.with(|__s| __s.d) + this.with(|__s| __s.__base.b));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<D>>) {
        Self::constructor_4_base(this, true, _a0)
    }
    pub fn constructor_4_base(this: Ptr<Self>, __complete: bool, _a0: LvalueRef<Const<D>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            A::constructor_2(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
                LvalueRef::bind(_a0.with(|__s| __s.__vbase_ptr.clone())),
            );
        }
        (field_ptr!((field_ptr!(this, __base)), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        B::constructor_3_base(
            field_ptr!(this, __base),
            false,
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        (field_ptr!((field_ptr!(this, __base_1)), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        C::constructor_3_base(
            field_ptr!(this, __base_1),
            false,
            LvalueRef::bind(field_ptr!(_a0, __base_1)),
        );
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr).write(VPtr::new(&D::__VTABLE_0));
        field!(field!(this, __base_1), __vptr).write(VPtr::new(&D::__VTABLE_1));
        field!(this, d).write(_a0.with(|__s| __s.d));
    }
}
impl Destructible for D {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr).write(VPtr::new(&D::__VTABLE_0));
        field!(field!(this, __base_1), __vptr).write(VPtr::new(&D::__VTABLE_1));
        printf!(b"~D ");
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base_1)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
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
#[byte_size(264)]
pub struct E {
    #[offset(0)]
    #[byte_size(8)]
    #[not_assigned]
    pub __vbase_ptr: Ptr<A>,
    #[not_assigned]
    #[offset(8)]
    #[byte_size(48)]
    pub __vbase: VirtualBase<A>,
    #[offset(56)]
    #[byte_size(200)]
    pub __base: D,
    #[offset(256)]
    pub e: i32,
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
            if __type == ::std::any::TypeId::of::<A>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
                        .clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<D>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<B>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
                        .clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<C>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base_1))
                        .clone(),
                ));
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
        f: |__this| {
            E::f(LvalueRef::bind(VirtualBase::<A>::owner::<E>(
                &(__this.const_cast()),
            )))
        },
        g: |__this| {
            C::g(LvalueRef::bind(
                (VirtualBase::<A>::owner::<E>(&(__this.as_pointer())))
                    .map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base_1)),
            ))
        },
    };
    const __VTABLE_1: C_VTable = C_VTable {
        __type: TypeInfo::of::<E>(c"1E"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<D>(offset_of_field!(D, __base_1))
                .derived_ptr::<E>(offset_of_field!(E, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<E>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<A>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
                        .clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<D>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<B>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
                        .clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<C>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base_1))
                        .clone(),
                ));
            }
            None
        },
        h: |__this| {
            D::h(LvalueRef::bind(
                (__this.as_pointer()).derived_ptr::<D>(offset_of_field!(D, __base_1)),
            ))
        },
    };
    pub fn f_virtual(this: LvalueRef<Const<E>>) -> i32 {
        A::f_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone())),
        ))
    }
}
impl Upcast<A> for E {
    fn upcast(__p: Ptr<E>) -> Ptr<A> {
        (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
    }
}
impl Upcast<D> for E {
    fn upcast(__p: Ptr<E>) -> Ptr<D> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<E> for D {
    fn downcast(__p: Ptr<D>) -> Ptr<E> {
        (__p).map_non_null(|__p| __p.derived_ptr::<E>(offset_of_field!(E, __base)))
    }
}
impl Upcast<B> for E {
    fn upcast(__p: Ptr<E>) -> Ptr<B> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<E> for B {
    fn downcast(__p: Ptr<B>) -> Ptr<E> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<D>(offset_of_field!(D, __base))
                .derived_ptr::<E>(offset_of_field!(E, __base))
        })
    }
}
impl Upcast<C> for E {
    fn upcast(__p: Ptr<E>) -> Ptr<C> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base_1))
    }
}
impl Downcast<E> for C {
    fn downcast(__p: Ptr<C>) -> Ptr<E> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<D>(offset_of_field!(D, __base_1))
                .derived_ptr::<E>(offset_of_field!(E, __base))
        })
    }
}
impl Polymorphic for E {
    fn dynamic_cast<__D: 'static>(__p: Ptr<E>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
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
    pub fn f(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return 1000;
    }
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
                LvalueRef::bind(_a0.with(|__s| __s.__vbase_ptr.clone())),
            );
        }
        (field_ptr!((field_ptr!(this, __base)), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        D::constructor_4_base(
            field_ptr!(this, __base),
            false,
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr).write(VPtr::new(&E::__VTABLE_0));
        field!(field!(field!(this, __base), __base_1), __vptr).write(VPtr::new(&E::__VTABLE_1));
        field!(this, e).write(_a0.with(|__s| __s.e));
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
        (field_ptr!((field_ptr!(this, __base)), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        D::constructor_4_base(
            field_ptr!(this, __base),
            false,
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr).write(VPtr::new(&E::__VTABLE_0));
        field!(field!(field!(this, __base), __base_1), __vptr).write(VPtr::new(&E::__VTABLE_1));
        field!(this, e).write({ (*_a0.upgrade().deref()).e });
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
            A::constructor_1(this.clone().with(|__s| __s.__vbase_ptr.clone()), 1);
        }
        (field_ptr!((field_ptr!(this, __base)), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        D::constructor_1_base(field_ptr!(this, __base), false);
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr).write(VPtr::new(&E::__VTABLE_0));
        field!(field!(field!(this, __base), __base_1), __vptr).write(VPtr::new(&E::__VTABLE_1));
        field!(this, e).write(5);
    }
}
pub fn use_0(a: LvalueRef<A>) -> i32 {
    let a = a.as_pointer();
    return ({ ({ A::f_virtual(LvalueRef::bind((a).clone())) }) } + {
        ({ A::g_virtual(LvalueRef::bind((a).clone())) })
    });
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        object!(b, B::constructor_1());
        printf!(
            b"\n%d %d\n",
            { (*{ (*b.borrow()).__vbase_ptr.clone() }.upgrade().deref()).a },
            ({ use_0(LvalueRef::bind({ (*b.borrow()).__vbase_ptr.clone() }),) })
        );
    }
    {
        object!(d, D::constructor_1());
        field!({ (*d.borrow()).__vbase_ptr.clone() }, a).write(7);
        let b: Ptr<B> = field_ptr!(d.as_pointer(), __base);
        let c: Ptr<C> = field_ptr!(d.as_pointer(), __base_1);
        let a: Ptr<A> = { (*d.borrow()).__vbase_ptr.clone() };
        printf!(
            b"\n%d %d %d %d %d\n",
            { (*b.with(|__s| __s.__vbase_ptr.clone()).upgrade().deref()).a },
            { (*c.with(|__s| __s.__vbase_ptr.clone()).upgrade().deref()).a },
            a.with(|__s| __s.a),
            ({ use_0(LvalueRef::bind({ (*d.borrow()).__vbase_ptr.clone() }),) }),
            ({ C::h_virtual(LvalueRef::bind((c).clone()),) })
        );
        field!(b.with(|__s| __s.__vbase_ptr.clone()), a).write(9);
        printf!(
            b"%d %d\n",
            { (*c.with(|__s| __s.__vbase_ptr.clone()).upgrade().deref()).a },
            (({ (field_ptr!(c.with(|__s| __s.__vbase_ptr.clone()), a)) } == { (field_ptr!(a, a)) })
                as i32)
        );
    }
    printf!(b"\n");
    {
        object!(d, D::constructor_2(6));
        object!(e, D::constructor_4(LvalueRef::bind(d.as_pointer())));
        printf!(
            b"%d %d ",
            { (*{ (*e.borrow()).__vbase_ptr.clone() }.upgrade().deref()).a },
            { (*e.borrow()).d }
        );
        field!({ (*e.borrow()).__vbase_ptr.clone() }, a).write(1);
        assign!(e = d);
        printf!(b"%d\n", {
            (*{ (*e.borrow()).__vbase_ptr.clone() }.upgrade().deref()).a
        });
    }
    printf!(b"\n");
    {
        let mut p: Ptr<A> = ({
            let __p = Ptr::alloc(<E as ZeroInitialization>::zero_init());
            E::constructor_1(__p.clone());
            __p
        })
        .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        printf!(b"\n%d\n", ({ use_0(LvalueRef::bind((p).clone()),) }));
        let mut c: Ptr<C> = {
            let __p = (p).clone();
            if __p.is_null() {
                Ptr::<C>::null()
            } else {
                let __p = __p.clone();
                let __f = __p.with(|__s| __s.__vptr).get().__cast;
                __f(__p.clone(), ::std::any::TypeId::of::<C>())
                    .map_or(Ptr::<C>::null(), |__r| *__r.downcast().unwrap())
            }
        };
        let mut b: Ptr<B> = {
            let __p = (c).clone();
            if __p.is_null() {
                Ptr::<B>::null()
            } else {
                let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
                let __f = __p.with(|__s| __s.__vptr).get().__cast;
                __f(__p.clone(), ::std::any::TypeId::of::<B>())
                    .map_or(Ptr::<B>::null(), |__r| *__r.downcast().unwrap())
            }
        };
        let mut e: Ptr<E> = {
            let __p = (b).clone();
            if __p.is_null() {
                Ptr::<E>::null()
            } else {
                let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
                let __f = __p.with(|__s| __s.__vptr).get().__cast;
                __f(__p.clone(), ::std::any::TypeId::of::<E>())
                    .map_or(Ptr::<E>::null(), |__r| *__r.downcast().unwrap())
            }
        };
        printf!(
            b"%d %d %d\n",
            c.with(|__s| __s.c),
            b.with(|__s| __s.b),
            e.with(|__s| __s.e)
        );
        {
            let __p = (p).clone();
            if !__p.is_null() {
                let __p = __p.clone();
                let __f = __p.with(|__s| __s.__vptr).get().__delete;
                __f(__p);
            }
        };
    }
    printf!(b"\n");
    0
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {}
