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
#[byte_size(16)]
pub struct B {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<B_VTable>,
    #[offset(8)]
    pub x: i32,
}
pub struct B_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<B>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<B>),
    pub __destroy: fn(Ptr<B>),
    pub f: fn(LvalueRef<B>) -> i32,
}
impl B {
    const __VTABLE_0: B_VTable = B_VTable {
        __type: TypeInfo::of::<B>(c"1B"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<B>() {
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
        f: |__this| B::f(LvalueRef::bind(__this.as_pointer())),
    };
    pub fn f_virtual(this: LvalueRef<B>) -> i32 {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().f;
        __f(this)
    }
}
impl Polymorphic for B {
    fn dynamic_cast<__D: 'static>(__p: Ptr<B>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl B {
    fn delete_virtual(__p: Ptr<B>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl B {
    fn destroy_virtual(this: LvalueRef<B>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl B {
    pub fn f(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return field!(this, x).read();
    }
    pub fn g(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return (({ B::f_virtual(LvalueRef::bind(this.clone())) }) + 100);
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<B>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&B::__VTABLE_0));
        field!(this, x).write(field!(_a0, x).read());
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&B::__VTABLE_0));
        field!(this, x).write(1);
    }
}
impl Destructible for B {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&B::__VTABLE_0));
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
#[byte_size(16)]
pub struct D {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: B,
    #[offset(12)]
    pub y: i32,
}
impl D {
    const __VTABLE_0: B_VTable = B_VTable {
        __type: TypeInfo::of::<D>(c"1D"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<D>(offset_of_field!(D, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<D>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<B>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<D>(offset_of_field!(D, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<D>(offset_of_field!(D, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        f: |__this| {
            D::f(LvalueRef::bind(
                (__this.as_pointer()).derived_ptr::<D>(offset_of_field!(D, __base)),
            ))
        },
    };
    pub fn f_virtual(this: LvalueRef<D>) -> i32 {
        B::f_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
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
impl Polymorphic for D {
    fn dynamic_cast<__D: 'static>(__p: Ptr<D>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl D {
    fn delete_virtual(__p: Ptr<D>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl D {
    fn destroy_virtual(this: LvalueRef<D>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl D {
    pub fn f(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return (field!(field!(this, __base), x).read() + field!(this, y).read());
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<D>>) {
        let _a0 = _a0.const_cast();
        B::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&D::__VTABLE_0));
        field!(this, y).write(field!(_a0, y).read());
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<D>) {
        let _a0 = _a0.as_pointer();
        B::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&D::__VTABLE_0));
        field!(this, y).write({ (*_a0.upgrade().deref()).y });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        B::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&D::__VTABLE_0));
        field!(this, y).write(2);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct E {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: D,
}
impl E {
    const __VTABLE_0: B_VTable = B_VTable {
        __type: TypeInfo::of::<E>(c"1E"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<D>(offset_of_field!(D, __base))
                .derived_ptr::<E>(offset_of_field!(E, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<E>() {
                return Some(Box::new(__p.clone()));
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
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<D>(offset_of_field!(D, __base))
                .derived_ptr::<E>(offset_of_field!(E, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<D>(offset_of_field!(D, __base))
                .derived_ptr::<E>(offset_of_field!(E, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        f: |__this| {
            E::f(LvalueRef::bind(
                (__this.as_pointer())
                    .derived_ptr::<D>(offset_of_field!(D, __base))
                    .derived_ptr::<E>(offset_of_field!(E, __base)),
            ))
        },
    };
    pub fn f_virtual(this: LvalueRef<E>) -> i32 {
        B::f_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
        ))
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
impl Polymorphic for E {
    fn dynamic_cast<__D: 'static>(__p: Ptr<E>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl E {
    fn delete_virtual(__p: Ptr<E>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl E {
    fn destroy_virtual(this: LvalueRef<E>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl E {
    pub fn f(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return (({ D::f(LvalueRef::bind(field_ptr!(this, __base))) }) * 10);
    }
    pub fn constructor_1(this: Ptr<Self>) {
        D::constructor_1(field_ptr!(this, __base));
        field!(field!(field!(this, __base), __base), __vptr).write(VPtr::new(&E::__VTABLE_0));
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<E>>) {
        let _a0 = _a0.const_cast();
        D::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(field!(this, __base), __base), __vptr).write(VPtr::new(&E::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<E>) {
        let _a0 = _a0.as_pointer();
        D::constructor_3(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(field!(this, __base), __base), __vptr).write(VPtr::new(&E::__VTABLE_0));
    }
}
pub fn call_0(b: LvalueRef<B>) -> i32 {
    let b = b.as_pointer();
    return ({ B::f_virtual(LvalueRef::bind((b).clone())) });
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(b, B::constructor_1());
    object!(d, D::constructor_1());
    object!(e, E::constructor_1());
    let mut p: [Ptr<B>; 3] = [
        (b.as_pointer()),
        (field_ptr!(d.as_pointer(), __base)),
        (field_ptr!(field_ptr!(e.as_pointer(), __base), __base)),
    ];
    {
        let mut i: i32 = 0;
        'loop_: while (i < 3) {
            'for_body: {
                printf!(
                    b"%d %d %d\n",
                    ({ B::f_virtual(LvalueRef::bind((p[(i) as usize]).clone()),) }),
                    ({ call_0(LvalueRef::bind((p[(i) as usize]).clone()),) }),
                    ({ B::g(LvalueRef::bind((p[(i) as usize]).clone()),) })
                );
            }
            i.postfix_inc();
        }
    }
    return 0;
}
pub fn __cpp2rust_init_globals() {}
