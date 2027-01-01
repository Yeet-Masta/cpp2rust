extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits, CppRecord, Destructible, Memberwise, MoveAssignable)]
#[virtual_delete]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct Outer_V {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<Outer_V_VTable>,
}
pub struct Outer_V_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<Outer_V>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<Outer_V>),
    pub __destroy: fn(Ptr<Outer_V>),
    pub f: fn(LvalueRef<Outer_V>, i32) -> i32,
}
impl Outer_V {
    const __VTABLE_0: Outer_V_VTable = Outer_V_VTable {
        __type: TypeInfo::of::<Outer_V>(c"N5Outer1VE"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Outer_V>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        f: |__this, __a0| pure_virtual_call(),
    };
    pub fn f_virtual(this: LvalueRef<Outer_V>, __a0: i32) -> i32 {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().f;
        __f(this, __a0)
    }
}
impl Outer_V {
    fn delete_virtual(__p: Ptr<Outer_V>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Outer_V {
    fn destroy_virtual(this: LvalueRef<Outer_V>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Outer_V {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Outer_V>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&Outer_V::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&Outer_V::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct Outer_A {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: Outer_V,
    #[offset(8)]
    pub k: i32,
}
impl Outer_A {
    const __VTABLE_0: Outer_V_VTable = Outer_V_VTable {
        __type: TypeInfo::of::<Outer_A>(c"N5Outer1AE"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<Outer_A>(offset_of_field!(Outer_A, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Outer_A>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<Outer_V>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<Outer_A>(offset_of_field!(Outer_A, __base));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<Outer_A>(offset_of_field!(Outer_A, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        f: |__this, __a0| {
            Outer_A::f(
                LvalueRef::bind(
                    (__this.as_pointer()).derived_ptr::<Outer_A>(offset_of_field!(Outer_A, __base)),
                ),
                __a0,
            )
        },
    };
    pub fn f_virtual(this: LvalueRef<Outer_A>, __a0: i32) -> i32 {
        Outer_V::f_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
}
impl Outer_A {
    fn delete_virtual(__p: Ptr<Outer_A>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Outer_A {
    fn destroy_virtual(this: LvalueRef<Outer_A>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Outer_A {
    pub fn constructor_1(this: Ptr<Self>, mut k: i32) {
        Outer_V::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&Outer_A::__VTABLE_0));
        field!(this, k).write(k);
    }
    pub fn f(this: LvalueRef<Self>, mut v: i32) -> i32 {
        let this = this.as_pointer();
        return (v + field!(this, k).read());
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<Outer_A>>) {
        let _a0 = _a0.const_cast();
        Outer_V::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Outer_A::__VTABLE_0));
        field!(this, k).write(field!(_a0, k).read());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<Outer_A>) {
        let _a0 = _a0.as_pointer();
        Outer_V::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Outer_A::__VTABLE_0));
        field!(this, k).write({ (*_a0.upgrade().deref()).k });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Outer_H {
    #[offset(0)]
    pub p: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Outer {}
pub fn call_0(v: LvalueRef<Outer_V>) -> i32 {
    let v = v.as_pointer();
    return ({ Outer_V::f_virtual(LvalueRef::bind((v).clone()), 1) });
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(a, Outer_A::constructor_1(3));
    let v: Ptr<Outer_V> = field_ptr!(a.as_pointer(), __base);
    printf!(
        b"%d %d\n",
        ({ Outer_V::f_virtual(LvalueRef::bind((v).clone()), 4,) }),
        ({ call_0(LvalueRef::bind(field_ptr!(a.as_pointer(), __base)),) })
    );
    0
}
pub fn __cpp2rust_init_globals() {}
