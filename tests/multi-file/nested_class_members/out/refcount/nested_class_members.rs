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
#[derive(CppRecord)]
#[byte_size(8)]
pub struct Outer_Lock {
    #[offset(0)]
    #[byte_size(8)]
    count_: Ptr<i32>,
}
impl Outer_Lock {}
#[derive(TypeTraits, CppRecord, Destructible, Memberwise, MoveAssignable)]
#[virtual_delete]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct Outer_Visitor {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<Outer_Visitor_VTable>,
}
pub struct Outer_Visitor_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<Outer_Visitor>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<Outer_Visitor>),
    pub __destroy: fn(Ptr<Outer_Visitor>),
    pub visit: fn(LvalueRef<Outer_Visitor>, i32) -> i32,
}
impl Outer_Visitor {
    const __VTABLE_0: Outer_Visitor_VTable = Outer_Visitor_VTable {
        __type: TypeInfo::of::<Outer_Visitor>(c"N5Outer7VisitorE"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Outer_Visitor>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        visit: |__this, __a0| pure_virtual_call(),
    };
    pub fn visit_virtual(this: LvalueRef<Outer_Visitor>, __a0: i32) -> i32 {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().visit;
        __f(this, __a0)
    }
}
impl Outer_Visitor {
    fn delete_virtual(__p: Ptr<Outer_Visitor>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Outer_Visitor {
    fn destroy_virtual(this: LvalueRef<Outer_Visitor>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Outer_Visitor {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Outer_Visitor>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&Outer_Visitor::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&Outer_Visitor::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct Outer_Adder {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: Outer_Visitor,
    #[offset(8)]
    pub amount: i32,
}
impl Outer_Adder {
    const __VTABLE_0: Outer_Visitor_VTable = Outer_Visitor_VTable {
        __type: TypeInfo::of::<Outer_Adder>(c"N5Outer5AdderE"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<Outer_Adder>(offset_of_field!(Outer_Adder, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Outer_Adder>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<Outer_Visitor>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<Outer_Adder>(offset_of_field!(Outer_Adder, __base));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<Outer_Adder>(offset_of_field!(Outer_Adder, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        visit: |__this, __a0| {
            Outer_Adder::visit(
                LvalueRef::bind(
                    (__this.as_pointer())
                        .derived_ptr::<Outer_Adder>(offset_of_field!(Outer_Adder, __base)),
                ),
                __a0,
            )
        },
    };
    pub fn visit_virtual(this: LvalueRef<Outer_Adder>, __a0: i32) -> i32 {
        Outer_Visitor::visit_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
}
impl Outer_Adder {
    fn delete_virtual(__p: Ptr<Outer_Adder>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Outer_Adder {
    fn destroy_virtual(this: LvalueRef<Outer_Adder>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Outer_Adder {
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<Outer_Adder>>) {
        let _a0 = _a0.const_cast();
        Outer_Visitor::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Outer_Adder::__VTABLE_0));
        field!(this, amount).write(field!(_a0, amount).read());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<Outer_Adder>) {
        let _a0 = _a0.as_pointer();
        Outer_Visitor::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Outer_Adder::__VTABLE_0));
        field!(this, amount).write({ (*_a0.upgrade().deref()).amount });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Outer {
    #[offset(0)]
    pub count: i32,
}
impl Outer {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Outer {
    fn default() -> Self {
        { Outer { count: 0 } }
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let outer: Value<Outer> = Rc::new(RefCell::new(<Outer>::default()));
    {
        object!(lock, (Outer_Lock), |lock| ({
            Outer::lock(LvalueRef::bind(outer.as_pointer()), lock.clone())
        }));
        printf!(b"%d\n", { (*outer.borrow()).count });
    }
    object!(adder, Outer_Adder::constructor_1(3));
    let visitor: Ptr<Outer_Visitor> = field_ptr!(adder.as_pointer(), __base);
    printf!(
        b"%d %d\n",
        { (*outer.borrow()).count },
        ({ Outer_Visitor::visit_virtual(LvalueRef::bind((visitor).clone()), 4,) })
    );
    0
}
impl Outer_Lock {
    pub fn constructor_1(this: Ptr<Self>, mut count: Ptr<i32>) {
        field!(this, count_).write((count).clone());
        field!(this, count_).cloned().with_mut(|__v| {
            __v.prefix_inc();
        });
    }
    pub fn constructor_2(this: Ptr<Self>, other: RvalueRef<Outer_Lock>) {
        let other = other.as_pointer();
        field!(this, count_).write(field!(other, count_).cloned());
        field!(other, count_).write(Ptr::<i32>::null());
    }
}
impl Outer_Adder {
    pub fn constructor_1(this: Ptr<Self>, mut amount: i32) {
        Outer_Visitor::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&Outer_Adder::__VTABLE_0));
        field!(this, amount).write(amount);
    }
}
impl Destructible for Outer_Lock {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !(field!(this, count_).cloned()).is_null() {
            field!(this, count_).cloned().with_mut(|__v| {
                __v.prefix_dec();
            });
        }
    }
}
impl Outer_Adder {
    pub fn visit(this: LvalueRef<Self>, mut value: i32) -> i32 {
        let this = this.as_pointer();
        return (value + field!(this, amount).read());
    }
}
impl Outer {
    pub fn lock(this: LvalueRef<Self>, __return: Ptr<Outer_Lock>) {
        let this = this.as_pointer();
        Outer_Lock::constructor_1(__return.clone(), (field_ptr!(this, count)));
        return;
    }
}
pub fn __cpp2rust_init_globals() {}
