extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct S {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<S_VTable>,
    #[offset(8)]
    pub id: i32,
}
pub struct S_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<S>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<S>),
    pub __destroy: fn(Ptr<S>),
    pub area: fn(LvalueRef<Const<S>>) -> f64,
}
impl S {
    const __VTABLE_0: S_VTable = S_VTable {
        __type: TypeInfo::of::<S>(c"1S"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<S>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        area: |__this| pure_virtual_call(),
    };
    pub fn area_virtual(this: LvalueRef<Const<S>>) -> f64 {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().area;
        __f(this)
    }
}
impl Polymorphic for S {
    fn dynamic_cast<__D: 'static>(__p: Ptr<S>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl S {
    fn delete_virtual(__p: Ptr<S>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl S {
    fn destroy_virtual(this: LvalueRef<S>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl S {
    pub fn constructor_1(this: Ptr<Self>, mut i: i32) {
        field!(this, __vptr).write(VPtr::new(&S::__VTABLE_0));
        field!(this, id).write(i);
    }
    pub fn twice(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return (this.with(|__s| __s.id) * 2);
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<S>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&S::__VTABLE_0));
        field!(this, id).write(_a0.with(|__s| __s.id));
    }
}
impl Destructible for S {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&S::__VTABLE_0));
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
#[byte_size(24)]
pub struct Q {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: S,
    #[offset(16)]
    pub s: f64,
}
impl Q {
    const __VTABLE_0: S_VTable = S_VTable {
        __type: TypeInfo::of::<Q>(c"1Q"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<Q>(offset_of_field!(Q, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Q>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<S>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<Q>(offset_of_field!(Q, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<Q>(offset_of_field!(Q, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        area: |__this| {
            Q::area(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<Q>(offset_of_field!(Q, __base)),
            ))
        },
    };
    pub fn area_virtual(this: LvalueRef<Const<Q>>) -> f64 {
        S::area_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<S> for Q {
    fn upcast(__p: Ptr<Q>) -> Ptr<S> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<Q> for S {
    fn downcast(__p: Ptr<S>) -> Ptr<Q> {
        (__p).map_non_null(|__p| __p.derived_ptr::<Q>(offset_of_field!(Q, __base)))
    }
}
impl Polymorphic for Q {
    fn dynamic_cast<__D: 'static>(__p: Ptr<Q>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl Q {
    fn delete_virtual(__p: Ptr<Q>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Q {
    fn destroy_virtual(this: LvalueRef<Q>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Q {
    pub fn constructor_1(this: Ptr<Self>, mut i: i32, mut s: f64) {
        S::constructor_1(field_ptr!(this, __base), i);
        field!(field!(this, __base), __vptr).write(VPtr::new(&Q::__VTABLE_0));
        field!(this, s).write(s);
    }
    pub fn area(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.const_cast();
        return (this.with(|__s| __s.s) * this.with(|__s| __s.s));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<Q>>) {
        let _a0 = _a0.const_cast();
        S::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Q::__VTABLE_0));
        field!(this, s).write(_a0.with(|__s| __s.s));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<Q>) {
        let _a0 = _a0.as_pointer();
        S::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Q::__VTABLE_0));
        field!(this, s).write({ (*_a0.upgrade().deref()).s });
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(q, Q::constructor_1(7, 3_f64));
    let mut p: Ptr<S> = (field_ptr!(q.as_pointer(), __base));
    printf!(
        b"%d %.1f %d\n",
        p.with(|__s| __s.id),
        ({ S::area_virtual(LvalueRef::bind((p).clone()),) }),
        ({ S::twice(LvalueRef::bind((p).clone()),) })
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
