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
            if __type == ::std::any::TypeId::of::<std_exception>() {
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
        what: |__this| std_exception::what(LvalueRef::bind(__this.const_cast())),
    };
    pub fn what_virtual(this: LvalueRef<Const<std_exception>>) -> Ptr<i8> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().what;
        __f(this)
    }
}
impl Polymorphic for std_exception {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_exception>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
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
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_type_info {
    #[offset(0)]
    #[byte_size(8)]
    name_: Ptr<i8>,
}
impl std_type_info {
    pub fn constructor_1(this: Ptr<Self>, mut name: Ptr<i8>) {
        field!(this, name_).write((name).clone());
    }
    pub fn name(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return this.with(|__s| __s.name_.clone());
    }
    pub fn before(this: LvalueRef<Const<Self>>, other: LvalueRef<Const<std_type_info>>) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return (({
            std_type_info::__compare(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        }) < 0);
    }
    pub fn hash_code(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        let mut hash: usize = (14695981039346656037_u64 as usize);
        {
            let mut c: Ptr<i8> = this.with(|__s| __s.name_.clone());
            'loop_: while (((c.read()) as i32) != 0) {
                'for_body: {
                    hash = ((({ hash } ^ { (((c.read()) as u8) as usize) }) as u64)
                        .wrapping_mul((1099511628211_u64 as u64))
                        as usize);
                }
                c.prefix_inc();
            }
        }
        return hash;
    }
    pub fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return (({
            std_type_info::__compare(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        }) == 0);
    }
    fn __compare(this: LvalueRef<Const<Self>>, other: LvalueRef<Const<std_type_info>>) -> i32 {
        let this = this.const_cast();
        let other = other.const_cast();
        let mut a: Ptr<i8> = this.with(|__s| __s.name_.clone());
        let mut b: Ptr<i8> = other.with(|__s| __s.name_.clone());
        'loop_: while (((a.read()) as i32) != 0)
            && ({ ((a.read()) as i32) } == { ((b.read()) as i32) })
        {
            a.prefix_inc();
            b.prefix_inc();
        }
        return ({ (((a.read()) as u8) as i32) } - { (((b.read()) as u8) as i32) });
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
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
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
impl Upcast<std_exception> for std_bad_cast {
    fn upcast(__p: Ptr<std_bad_cast>) -> Ptr<std_exception> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_bad_cast> for std_exception {
    fn downcast(__p: Ptr<std_exception>) -> Ptr<std_bad_cast> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_bad_cast>(offset_of_field!(std_bad_cast, __base))
        })
    }
}
impl Polymorphic for std_bad_cast {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_bad_cast>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct std_bad_typeid {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_exception,
}
impl std_bad_typeid {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_typeid>(c"St10bad_typeid"),
        __cast: |__this, __type| {
            let __p =
                (__this).derived_ptr::<std_bad_typeid>(offset_of_field!(std_bad_typeid, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_bad_typeid>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p =
                (__this).derived_ptr::<std_bad_typeid>(offset_of_field!(std_bad_typeid, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p =
                (__this).derived_ptr::<std_bad_typeid>(offset_of_field!(std_bad_typeid, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_bad_typeid::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_bad_typeid>(offset_of_field!(std_bad_typeid, __base)),
            ))
        },
    };
    pub fn what_virtual(this: LvalueRef<Const<std_bad_typeid>>) -> Ptr<i8> {
        std_exception::what_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std_exception> for std_bad_typeid {
    fn upcast(__p: Ptr<std_bad_typeid>) -> Ptr<std_exception> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_bad_typeid> for std_exception {
    fn downcast(__p: Ptr<std_exception>) -> Ptr<std_bad_typeid> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_bad_typeid>(offset_of_field!(std_bad_typeid, __base))
        })
    }
}
impl Polymorphic for std_bad_typeid {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_bad_typeid>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std_bad_typeid {
    fn delete_virtual(__p: Ptr<std_bad_typeid>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_bad_typeid {
    fn destroy_virtual(this: LvalueRef<std_bad_typeid>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_bad_typeid {
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"std::bad_typeid");
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_bad_typeid>>) {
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_typeid::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std_bad_typeid>) {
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_typeid::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_exception::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_typeid::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct std_bad_any_cast {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_bad_cast,
}
impl std_bad_any_cast {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_any_cast>(c"St12bad_any_cast"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_bad_cast>(offset_of_field!(std_bad_cast, __base))
                .derived_ptr::<std_bad_any_cast>(offset_of_field!(std_bad_any_cast, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_bad_any_cast>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_bad_cast>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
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
                .derived_ptr::<std_bad_cast>(offset_of_field!(std_bad_cast, __base))
                .derived_ptr::<std_bad_any_cast>(offset_of_field!(std_bad_any_cast, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_bad_cast>(offset_of_field!(std_bad_cast, __base))
                .derived_ptr::<std_bad_any_cast>(offset_of_field!(std_bad_any_cast, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_bad_any_cast::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_bad_cast>(offset_of_field!(std_bad_cast, __base))
                    .derived_ptr::<std_bad_any_cast>(offset_of_field!(std_bad_any_cast, __base)),
            ))
        },
    };
    pub fn what_virtual(this: LvalueRef<Const<std_bad_any_cast>>) -> Ptr<i8> {
        std_exception::what_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
        ))
    }
}
impl Upcast<std_bad_cast> for std_bad_any_cast {
    fn upcast(__p: Ptr<std_bad_any_cast>) -> Ptr<std_bad_cast> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_bad_any_cast> for std_bad_cast {
    fn downcast(__p: Ptr<std_bad_cast>) -> Ptr<std_bad_any_cast> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_bad_any_cast>(offset_of_field!(std_bad_any_cast, __base))
        })
    }
}
impl Upcast<std_exception> for std_bad_any_cast {
    fn upcast(__p: Ptr<std_bad_any_cast>) -> Ptr<std_exception> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std_bad_any_cast> for std_exception {
    fn downcast(__p: Ptr<std_exception>) -> Ptr<std_bad_any_cast> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_bad_cast>(offset_of_field!(std_bad_cast, __base))
                .derived_ptr::<std_bad_any_cast>(offset_of_field!(std_bad_any_cast, __base))
        })
    }
}
impl Polymorphic for std_bad_any_cast {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_bad_any_cast>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std_bad_any_cast {
    fn delete_virtual(__p: Ptr<std_bad_any_cast>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_bad_any_cast {
    fn destroy_virtual(this: LvalueRef<std_bad_any_cast>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_bad_any_cast {
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"bad any_cast");
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_bad_cast::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_bad_any_cast::__VTABLE_0));
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_bad_any_cast>>) {
        let _a0 = _a0.const_cast();
        std_bad_cast::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_bad_any_cast::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std_bad_any_cast>) {
        let _a0 = _a0.as_pointer();
        std_bad_cast::constructor_3(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_bad_any_cast::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___any_construct {}
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct std___any_value {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std___any_value_VTable>,
}
pub struct std___any_value_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<std___any_value>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std___any_value>),
    pub __destroy: fn(Ptr<std___any_value>),
    pub clone: fn(LvalueRef<Const<std___any_value>>) -> Ptr<std___any_value>,
    pub type_: fn(LvalueRef<Const<std___any_value>>) -> LvalueRef<Const<std_type_info>>,
}
impl std___any_value {
    const __VTABLE_0: std___any_value_VTable = std___any_value_VTable {
        __type: TypeInfo::of::<std___any_value>(c"St11__any_value"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___any_value>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        clone: |__this| pure_virtual_call(),
        type_: |__this| pure_virtual_call(),
    };
    pub fn clone_virtual(this: LvalueRef<Const<std___any_value>>) -> Ptr<std___any_value> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().clone;
        __f(this)
    }
    pub fn type__virtual(
        this: LvalueRef<Const<std___any_value>>,
    ) -> LvalueRef<Const<std_type_info>> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().type_;
        __f(this)
    }
}
impl Polymorphic for std___any_value {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std___any_value>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___any_value {
    fn delete_virtual(__p: Ptr<std___any_value>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___any_value {
    fn destroy_virtual(this: LvalueRef<std___any_value>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___any_value {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std___any_value>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&std___any_value::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&std___any_value::__VTABLE_0));
    }
}
impl Destructible for std___any_value {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&std___any_value::__VTABLE_0));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
impl std___any_holder_int_ {
    pub fn constructor_1_1(this: Ptr<Self>, mut _a0: std___any_construct, args: RvalueRef<i32>) {
        let args = args.as_pointer();
        std___any_value::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___any_holder_int_::__VTABLE_0));
        field!(this, value).write((args.read()));
    }
}
impl std___any_holder_int_ {
    pub fn constructor_1_2(
        this: Ptr<Self>,
        mut _a0: std___any_construct,
        args: LvalueRef<Const<i32>>,
    ) {
        let args = args.const_cast();
        std___any_value::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___any_holder_int_::__VTABLE_0));
        field!(this, value).write((args.read()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct std___any_holder_int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___any_value,
    #[offset(8)]
    pub value: i32,
}
impl std___any_holder_int_ {
    const __VTABLE_0: std___any_value_VTable = std___any_value_VTable {
        __type: TypeInfo::of::<std___any_holder_int_>(c"St12__any_holderIiE"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___any_holder_int_>(offset_of_field!(
                std___any_holder_int_,
                __base
            ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___any_holder_int_>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std___any_value>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std___any_holder_int_>(offset_of_field!(
                std___any_holder_int_,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___any_holder_int_>(offset_of_field!(
                std___any_holder_int_,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        clone: |__this| {
            std___any_holder_int_::clone(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<std___any_holder_int_>(offset_of_field!(
                    std___any_holder_int_,
                    __base
                )),
            ))
        },
        type_: |__this| {
            std___any_holder_int_::type_(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<std___any_holder_int_>(offset_of_field!(
                    std___any_holder_int_,
                    __base
                )),
            ))
        },
    };
    pub fn clone_virtual(this: LvalueRef<Const<std___any_holder_int_>>) -> Ptr<std___any_value> {
        std___any_value::clone_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn type__virtual(
        this: LvalueRef<Const<std___any_holder_int_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        std___any_value::type__virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std___any_value> for std___any_holder_int_ {
    fn upcast(__p: Ptr<std___any_holder_int_>) -> Ptr<std___any_value> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___any_holder_int_> for std___any_value {
    fn downcast(__p: Ptr<std___any_value>) -> Ptr<std___any_holder_int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___any_holder_int_>(offset_of_field!(
                std___any_holder_int_,
                __base
            ))
        })
    }
}
impl Polymorphic for std___any_holder_int_ {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std___any_holder_int_>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___any_holder_int_ {
    fn delete_virtual(__p: Ptr<std___any_holder_int_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___any_holder_int_ {
    fn destroy_virtual(this: LvalueRef<std___any_holder_int_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___any_holder_int_ {
    pub fn clone(this: LvalueRef<Const<Self>>) -> Ptr<std___any_value> {
        let this = this.const_cast();
        return ({
            let __p = Ptr::alloc(<std___any_holder_int_ as ZeroInitialization>::zero_init());
            std___any_holder_int_::constructor_1_2(
                __p.clone(),
                <std___any_construct>::default(),
                LvalueRef::bind(field_ptr!(this, value)),
            );
            __p
        })
        .map_non_null(|__p| field_ptr!(__p, __base));
    }
    pub fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        return LvalueRef::bind(
            ({ type_info_of_0(Ptr::<i8>::from_string_literal(b"i")) }).const_cast(),
        );
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std___any_holder_int_>>) {
        let _a0 = _a0.const_cast();
        std___any_value::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___any_holder_int_::__VTABLE_0));
        field!(this, value).write(_a0.with(|__s| __s.value));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___any_holder_int_>) {
        let _a0 = _a0.as_pointer();
        std___any_value::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___any_holder_int_::__VTABLE_0));
        field!(this, value).write({ (*_a0.upgrade().deref()).value });
    }
}
impl std___any_holder_char_ {
    pub fn constructor_1_1(
        this: Ptr<Self>,
        mut _a0: std___any_construct,
        args: LvalueRef<Const<i8>>,
    ) {
        let args = args.const_cast();
        std___any_value::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___any_holder_char_::__VTABLE_0));
        field!(this, value).write((args.read()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct std___any_holder_char_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___any_value,
    #[offset(8)]
    pub value: i8,
}
impl std___any_holder_char_ {
    const __VTABLE_0: std___any_value_VTable = std___any_value_VTable {
        __type: TypeInfo::of::<std___any_holder_char_>(c"St12__any_holderIcE"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___any_holder_char_>(offset_of_field!(
                std___any_holder_char_,
                __base
            ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___any_holder_char_>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std___any_value>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std___any_holder_char_>(offset_of_field!(
                std___any_holder_char_,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___any_holder_char_>(offset_of_field!(
                std___any_holder_char_,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        clone: |__this| {
            std___any_holder_char_::clone(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<std___any_holder_char_>(offset_of_field!(
                    std___any_holder_char_,
                    __base
                )),
            ))
        },
        type_: |__this| {
            std___any_holder_char_::type_(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<std___any_holder_char_>(offset_of_field!(
                    std___any_holder_char_,
                    __base
                )),
            ))
        },
    };
    pub fn clone_virtual(this: LvalueRef<Const<std___any_holder_char_>>) -> Ptr<std___any_value> {
        std___any_value::clone_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn type__virtual(
        this: LvalueRef<Const<std___any_holder_char_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        std___any_value::type__virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std___any_value> for std___any_holder_char_ {
    fn upcast(__p: Ptr<std___any_holder_char_>) -> Ptr<std___any_value> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___any_holder_char_> for std___any_value {
    fn downcast(__p: Ptr<std___any_value>) -> Ptr<std___any_holder_char_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___any_holder_char_>(offset_of_field!(
                std___any_holder_char_,
                __base
            ))
        })
    }
}
impl Polymorphic for std___any_holder_char_ {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std___any_holder_char_>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___any_holder_char_ {
    fn delete_virtual(__p: Ptr<std___any_holder_char_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___any_holder_char_ {
    fn destroy_virtual(this: LvalueRef<std___any_holder_char_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___any_holder_char_ {
    pub fn clone(this: LvalueRef<Const<Self>>) -> Ptr<std___any_value> {
        let this = this.const_cast();
        return ({
            let __p = Ptr::alloc(<std___any_holder_char_ as ZeroInitialization>::zero_init());
            std___any_holder_char_::constructor_1_1(
                __p.clone(),
                <std___any_construct>::default(),
                LvalueRef::bind(field_ptr!(this, value)),
            );
            __p
        })
        .map_non_null(|__p| field_ptr!(__p, __base));
    }
    pub fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        return LvalueRef::bind(
            ({ type_info_of_0(Ptr::<i8>::from_string_literal(b"c")) }).const_cast(),
        );
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std___any_holder_char_>>) {
        let _a0 = _a0.const_cast();
        std___any_value::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___any_holder_char_::__VTABLE_0));
        field!(this, value).write(_a0.with(|__s| __s.value));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___any_holder_char_>) {
        let _a0 = _a0.as_pointer();
        std___any_value::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___any_holder_char_::__VTABLE_0));
        field!(this, value).write({ (*_a0.upgrade().deref()).value });
    }
}
impl std_any {
    pub fn constructor_4_1(this: Ptr<Self>, value: RvalueRef<i32>) {
        let value = value.as_pointer();
        field!(this, value_).write(
            ({
                let __p = Ptr::alloc(<std___any_holder_int_ as ZeroInitialization>::zero_init());
                std___any_holder_int_::constructor_1_1(
                    __p.clone(),
                    <std___any_construct>::default(),
                    RvalueRef::bind((value).clone()),
                );
                __p
            })
            .map_non_null(|__p| field_ptr!(__p, __base)),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_any {
    #[offset(0)]
    #[byte_size(8)]
    value_: Ptr<std___any_value>,
}
impl std_any {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, other: LvalueRef<Const<std_any>>) {
        let other = other.const_cast();
        field!(this, value_).write(if (other.with(|__s| __s.value_.clone())).is_null() {
            Ptr::<std___any_value>::null()
        } else {
            ({
                std___any_value::clone_virtual(LvalueRef::bind(
                    other.with(|__s| __s.value_.clone()),
                ))
            })
        });
    }
    pub fn constructor_3(this: Ptr<Self>, other: RvalueRef<std_any>) {
        let other = other.as_pointer();
        field!(this, value_).write(other.with(|__s| __s.value_.clone()));
        field!(other, value_).write(Ptr::<std___any_value>::null());
    }
    pub fn reset(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let __p = this.with(|__s| __s.value_.clone());
            if !__p.is_null() {
                let __p = __p.clone();
                let __f = __p.with(|__s| __s.__vptr).get().__delete;
                __f(__p);
            }
        };
        field!(this, value_).write(Ptr::<std___any_value>::null());
    }
    pub fn swap(this: LvalueRef<Self>, other: LvalueRef<std_any>) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        let mut value: Ptr<std___any_value> = this.with(|__s| __s.value_.clone());
        field!(this, value_).write(other.with(|__s| __s.value_.clone()));
        field!(other, value_).write((value).clone());
    }
    pub fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((this.with(|__s| __s.value_.clone())).is_null());
    }
    pub fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        return LvalueRef::bind(if (this.with(|__s| __s.value_.clone())).is_null() {
            (({ type_info_of_0(Ptr::<i8>::from_string_literal(b"v")) }).const_cast())
        } else {
            (({
                std___any_value::type__virtual(LvalueRef::bind(this.with(|__s| __s.value_.clone())))
            })
            .const_cast())
        });
    }
    pub fn __get_17_char(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        let mut holder: Ptr<std___any_holder_char_> = {
            let __p = this.with(|__s| __s.value_.clone());
            if __p.is_null() {
                Ptr::<std___any_holder_char_>::null()
            } else {
                let __p = __p.clone();
                let __f = __p.with(|__s| __s.__vptr).get().__cast;
                __f(
                    __p.clone(),
                    ::std::any::TypeId::of::<std___any_holder_char_>(),
                )
                .map_or(Ptr::<std___any_holder_char_>::null(), |__r| {
                    *__r.downcast().unwrap()
                })
            }
        };
        return if (holder).is_null() {
            Ptr::<i8>::null()
        } else {
            (field_ptr!(holder, value))
        };
    }
}
impl Destructible for std_any {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ std_any::reset(LvalueRef::bind(this.clone())) });
    }
}
impl CopyAssignable for std_any {
    fn copy_assign(this: LvalueRef<Self>, other: LvalueRef<Const<std_any>>) -> LvalueRef<std_any> {
        let this = this.as_pointer();
        let other = other.const_cast();
        object!(
            copy,
            std_any::constructor_2(LvalueRef::bind((other).clone()))
        );
        ({
            std_any::swap(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind(copy.as_pointer()),
            )
        });
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for std_any {
    fn move_assign(this: LvalueRef<Self>, other: RvalueRef<std_any>) -> LvalueRef<std_any> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        object!(
            moved,
            std_any::constructor_3(RvalueRef::bind((other).clone()))
        );
        ({
            std_any::swap(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind(moved.as_pointer()),
            )
        });
        return LvalueRef::bind((this).clone());
    }
}
impl Default for std_any {
    fn default() -> Self {
        {
            std_any {
                value_: Ptr::<std___any_value>::null(),
            }
        }
    }
}
pub fn any_cast_1(mut any: Ptr<std_any>) -> Ptr<i8> {
    return if (any).is_null() {
        Ptr::<i8>::null()
    } else {
        ({ std_any::__get_17_char(LvalueRef::bind((any).clone())) })
    };
}
pub fn any_cast_2(any: LvalueRef<std_any>) -> i8 {
    let any = any.as_pointer();
    let mut value: Ptr<i8> = ({ any_cast_1((any).clone()) });
    if (value).is_null() {
        ({ throwing___throw_bad_any_cast_3() });
    }
    return ((value.read()) as i8);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct std_bad_alloc {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_exception,
}
impl std_bad_alloc {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_alloc>(c"St9bad_alloc"),
        __cast: |__this, __type| {
            let __p =
                (__this).derived_ptr::<std_bad_alloc>(offset_of_field!(std_bad_alloc, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_bad_alloc>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p =
                (__this).derived_ptr::<std_bad_alloc>(offset_of_field!(std_bad_alloc, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p =
                (__this).derived_ptr::<std_bad_alloc>(offset_of_field!(std_bad_alloc, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_bad_alloc::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_bad_alloc>(offset_of_field!(std_bad_alloc, __base)),
            ))
        },
    };
    pub fn what_virtual(this: LvalueRef<Const<std_bad_alloc>>) -> Ptr<i8> {
        std_exception::what_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std_exception> for std_bad_alloc {
    fn upcast(__p: Ptr<std_bad_alloc>) -> Ptr<std_exception> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_bad_alloc> for std_exception {
    fn downcast(__p: Ptr<std_exception>) -> Ptr<std_bad_alloc> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_bad_alloc>(offset_of_field!(std_bad_alloc, __base))
        })
    }
}
impl Polymorphic for std_bad_alloc {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_bad_alloc>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std_bad_alloc {
    fn delete_virtual(__p: Ptr<std_bad_alloc>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_bad_alloc {
    fn destroy_virtual(this: LvalueRef<std_bad_alloc>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_bad_alloc {
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"std::bad_alloc");
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_bad_alloc>>) {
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_alloc::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std_bad_alloc>) {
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_alloc::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_exception::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_alloc::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___false__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___false__
{
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<i32>);
    type Pointer = Ptr<(Value<i32>, Value<i32>)>;
    type Reference = LvalueRef<(Value<i32>, Value<i32>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___true__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___true__
{
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<i32>);
    type Pointer = Ptr<(Value<i32>, Value<i32>)>;
    type Reference = LvalueRef<Const<(Value<i32>, Value<i32>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false__ { #[offset(0)] #[byte_size(8)] base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false__ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<i32>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<i32>) > ; type Reference = LvalueRef<(Value<Vec<i8>>, Value<i32>) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true__ { #[offset(0)] #[byte_size(8)] base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true__ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<i32>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<i32>) > ; type Reference = LvalueRef<Const<(Value<Vec<i8>>, Value<i32>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_hash_int_ {}
impl std_hash_int_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut value: i32) -> usize {
        let this = this.const_cast();
        return (value as usize);
    }
}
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
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_equal_to_int_ {}
impl std_equal_to_int_ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return ({ (a.read()) } == { (b.read()) });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_less_int_ {}
impl std_less_int_ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return ({ (a.read()) } < { (b.read()) });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ {}
impl std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Vec<i8>>>,
        b: LvalueRef<Const<Vec<i8>>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return libcc2rs::is_lt(
            ({
                StrongOrdering::from(
                    (*a.upgrade().deref()).compare_chars((*b.upgrade().deref()).chars()),
                )
            }),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_allocator_arg_t {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_mapped {}
pub fn __cpp2rust_new_node_4(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    args: LvalueRef<(Value<i32>, Value<i32>)>,
) -> Ptr<std___cpp2rust_hash_node_std_pair_const_int__int__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_pair_const_int__int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_pair_const_int__int__::constructor_1_1(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_5(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    args: RvalueRef<(Value<i32>, Value<i32>)>,
) -> Ptr<std___cpp2rust_hash_node_std_pair_const_int__int__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_pair_const_int__int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_pair_const_int__int__::constructor_1_2(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_6(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    args: LvalueRef<Const<(Value<i32>, Value<i32>)>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_1_1(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_7(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    args: RvalueRef<(Value<i32>, Value<i32>)>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_1_2(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_8 ( allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)> >>, args: LvalueRef<Const<(Value<Vec<i8>>, Value<i32>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ >{
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__::constructor_1_1(__p.clone(), LvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_9 ( allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)> >>, args: RvalueRef<(Value<Vec<i8>>, Value<i32>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ >{
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__::constructor_1_2(__p.clone(), RvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_10(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    mut object: Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_delete_11(
    allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>>,
    mut object : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ >,
) {
    let allocator = allocator.const_cast();
    {
        {
            let __p = object;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
pub fn __cpp2rust_delete_12(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    mut object: Ptr<std___cpp2rust_hash_node_std_pair_const_int__int__>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_copied_13(
    __return: Ptr<CxxAllocator<(Value<i32>, Value<i32>)>>,
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copied_14(
    __return: Ptr<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>,
    allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_15(
    a: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_16(
    a: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_17(
    a: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_18(
    a: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_move_allocator_19(
    allocator: LvalueRef<CxxAllocator<(Value<i32>, Value<i32>)>>,
    other: LvalueRef<CxxAllocator<(Value<i32>, Value<i32>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_20(
    allocator: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>,
    other: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_copy_allocator_21(
    allocator: LvalueRef<CxxAllocator<(Value<i32>, Value<i32>)>>,
    other: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_22(
    allocator: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>,
    other: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std_logic_error {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_exception,
    #[offset(8)]
    #[byte_size(32)]
    __what: Vec<i8>,
}
impl std_logic_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_logic_error>(c"St11logic_error"),
        __cast: |__this, __type| {
            let __p =
                (__this).derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_logic_error>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p =
                (__this).derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p =
                (__this).derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_logic_error::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base)),
            ))
        },
    };
    pub fn what_virtual(this: LvalueRef<Const<std_logic_error>>) -> Ptr<i8> {
        std_exception::what_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std_exception> for std_logic_error {
    fn upcast(__p: Ptr<std_logic_error>) -> Ptr<std_exception> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_logic_error> for std_exception {
    fn downcast(__p: Ptr<std_exception>) -> Ptr<std_logic_error> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
        })
    }
}
impl Polymorphic for std_logic_error {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_logic_error>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std_logic_error {
    fn delete_virtual(__p: Ptr<std_logic_error>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_logic_error {
    fn destroy_virtual(this: LvalueRef<std_logic_error>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_logic_error {
    pub fn constructor_1(this: Ptr<Self>, what: LvalueRef<Const<Vec<i8>>>) {
        let what = what.const_cast();
        std_exception::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        field!(this, __what).write((*what.upgrade().deref()).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
            }
        });
    }
    pub fn constructor_2(this: Ptr<Self>, mut what: Ptr<i8>) {
        std_exception::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        field!(this, __what).write({
            let mut __bytes = (what).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
            }
        });
    }
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return (field_ref!(this, __what).decay());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std_logic_error>>) {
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        field!(this, __what).write(((*_a0.upgrade().deref()).__what).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
            }
        });
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_logic_error>) {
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        field!(this, __what)
            .write(field!(_a0, __what).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std_invalid_argument {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std_logic_error,
}
impl std_invalid_argument {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_invalid_argument>(c"St16invalid_argument"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_invalid_argument>(offset_of_field!(
                    std_invalid_argument,
                    __base
                ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_invalid_argument>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_logic_error>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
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
                .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_invalid_argument>(offset_of_field!(
                    std_invalid_argument,
                    __base
                ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_invalid_argument>(offset_of_field!(
                    std_invalid_argument,
                    __base
                ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_logic_error::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base)),
            ))
        },
    };
}
impl Upcast<std_logic_error> for std_invalid_argument {
    fn upcast(__p: Ptr<std_invalid_argument>) -> Ptr<std_logic_error> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_invalid_argument> for std_logic_error {
    fn downcast(__p: Ptr<std_logic_error>) -> Ptr<std_invalid_argument> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_invalid_argument>(offset_of_field!(std_invalid_argument, __base))
        })
    }
}
impl Upcast<std_exception> for std_invalid_argument {
    fn upcast(__p: Ptr<std_invalid_argument>) -> Ptr<std_exception> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std_invalid_argument> for std_exception {
    fn downcast(__p: Ptr<std_exception>) -> Ptr<std_invalid_argument> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_invalid_argument>(offset_of_field!(std_invalid_argument, __base))
        })
    }
}
impl Polymorphic for std_invalid_argument {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_invalid_argument>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std_invalid_argument {
    fn delete_virtual(__p: Ptr<std_invalid_argument>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_invalid_argument {
    fn destroy_virtual(this: LvalueRef<std_invalid_argument>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_invalid_argument {
    pub fn constructor_1(this: Ptr<Self>, what: LvalueRef<Const<Vec<i8>>>) {
        let what = what.const_cast();
        std_logic_error::constructor_1(field_ptr!(this, __base), LvalueRef::bind((what).clone()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_invalid_argument::__VTABLE_0));
    }
    pub fn constructor_2(this: Ptr<Self>, mut what: Ptr<i8>) {
        std_logic_error::constructor_2(field_ptr!(this, __base), (what).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_invalid_argument::__VTABLE_0));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std_invalid_argument>>) {
        let _a0 = _a0.const_cast();
        std_logic_error::constructor_4(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_invalid_argument::__VTABLE_0));
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_invalid_argument>) {
        let _a0 = _a0.as_pointer();
        std_logic_error::constructor_5(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_invalid_argument::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std_length_error {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std_logic_error,
}
impl std_length_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_length_error>(c"St12length_error"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_length_error>(offset_of_field!(std_length_error, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_length_error>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_logic_error>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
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
                .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_length_error>(offset_of_field!(std_length_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_length_error>(offset_of_field!(std_length_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_logic_error::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base)),
            ))
        },
    };
}
impl Upcast<std_logic_error> for std_length_error {
    fn upcast(__p: Ptr<std_length_error>) -> Ptr<std_logic_error> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_length_error> for std_logic_error {
    fn downcast(__p: Ptr<std_logic_error>) -> Ptr<std_length_error> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_length_error>(offset_of_field!(std_length_error, __base))
        })
    }
}
impl Upcast<std_exception> for std_length_error {
    fn upcast(__p: Ptr<std_length_error>) -> Ptr<std_exception> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std_length_error> for std_exception {
    fn downcast(__p: Ptr<std_exception>) -> Ptr<std_length_error> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_length_error>(offset_of_field!(std_length_error, __base))
        })
    }
}
impl Polymorphic for std_length_error {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_length_error>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std_length_error {
    fn delete_virtual(__p: Ptr<std_length_error>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_length_error {
    fn destroy_virtual(this: LvalueRef<std_length_error>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_length_error {
    pub fn constructor_1(this: Ptr<Self>, what: LvalueRef<Const<Vec<i8>>>) {
        let what = what.const_cast();
        std_logic_error::constructor_1(field_ptr!(this, __base), LvalueRef::bind((what).clone()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_length_error::__VTABLE_0));
    }
    pub fn constructor_2(this: Ptr<Self>, mut what: Ptr<i8>) {
        std_logic_error::constructor_2(field_ptr!(this, __base), (what).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_length_error::__VTABLE_0));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std_length_error>>) {
        let _a0 = _a0.const_cast();
        std_logic_error::constructor_4(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_length_error::__VTABLE_0));
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_length_error>) {
        let _a0 = _a0.as_pointer();
        std_logic_error::constructor_5(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_length_error::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std_out_of_range {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std_logic_error,
}
impl std_out_of_range {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_out_of_range>(c"St12out_of_range"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_out_of_range>(offset_of_field!(std_out_of_range, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_out_of_range>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_logic_error>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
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
                .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_out_of_range>(offset_of_field!(std_out_of_range, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_out_of_range>(offset_of_field!(std_out_of_range, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_logic_error::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base)),
            ))
        },
    };
}
impl Upcast<std_logic_error> for std_out_of_range {
    fn upcast(__p: Ptr<std_out_of_range>) -> Ptr<std_logic_error> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_out_of_range> for std_logic_error {
    fn downcast(__p: Ptr<std_logic_error>) -> Ptr<std_out_of_range> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_out_of_range>(offset_of_field!(std_out_of_range, __base))
        })
    }
}
impl Upcast<std_exception> for std_out_of_range {
    fn upcast(__p: Ptr<std_out_of_range>) -> Ptr<std_exception> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std_out_of_range> for std_exception {
    fn downcast(__p: Ptr<std_exception>) -> Ptr<std_out_of_range> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_out_of_range>(offset_of_field!(std_out_of_range, __base))
        })
    }
}
impl Polymorphic for std_out_of_range {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_out_of_range>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std_out_of_range {
    fn delete_virtual(__p: Ptr<std_out_of_range>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_out_of_range {
    fn destroy_virtual(this: LvalueRef<std_out_of_range>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_out_of_range {
    pub fn constructor_1(this: Ptr<Self>, what: LvalueRef<Const<Vec<i8>>>) {
        let what = what.const_cast();
        std_logic_error::constructor_1(field_ptr!(this, __base), LvalueRef::bind((what).clone()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_out_of_range::__VTABLE_0));
    }
    pub fn constructor_2(this: Ptr<Self>, mut what: Ptr<i8>) {
        std_logic_error::constructor_2(field_ptr!(this, __base), (what).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_out_of_range::__VTABLE_0));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std_out_of_range>>) {
        let _a0 = _a0.const_cast();
        std_logic_error::constructor_4(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_out_of_range::__VTABLE_0));
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_out_of_range>) {
        let _a0 = _a0.as_pointer();
        std_logic_error::constructor_5(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_out_of_range::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct std_bad_function_call {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_exception,
}
impl std_bad_function_call {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_function_call>(c"St17bad_function_call"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std_bad_function_call>(offset_of_field!(
                std_bad_function_call,
                __base
            ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_bad_function_call>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std_bad_function_call>(offset_of_field!(
                std_bad_function_call,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std_bad_function_call>(offset_of_field!(
                std_bad_function_call,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_bad_function_call::what(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<std_bad_function_call>(offset_of_field!(
                    std_bad_function_call,
                    __base
                )),
            ))
        },
    };
    pub fn what_virtual(this: LvalueRef<Const<std_bad_function_call>>) -> Ptr<i8> {
        std_exception::what_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std_exception> for std_bad_function_call {
    fn upcast(__p: Ptr<std_bad_function_call>) -> Ptr<std_exception> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_bad_function_call> for std_exception {
    fn downcast(__p: Ptr<std_exception>) -> Ptr<std_bad_function_call> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_bad_function_call>(offset_of_field!(
                std_bad_function_call,
                __base
            ))
        })
    }
}
impl Polymorphic for std_bad_function_call {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_bad_function_call>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std_bad_function_call {
    fn delete_virtual(__p: Ptr<std_bad_function_call>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_bad_function_call {
    fn destroy_virtual(this: LvalueRef<std_bad_function_call>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_bad_function_call {
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"bad_function_call");
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_bad_function_call>>) {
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_function_call::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std_bad_function_call>) {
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_function_call::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_exception::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_function_call::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_function_void____ {
    #[offset(0)]
    #[byte_size(8)]
    callable_: Ptr<std___cpp2rust_callable_base_void_>,
}
impl std_function_void____ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn operator_call(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        if (this.with(|__s| __s.callable_.clone())).is_null() {
            ({ throwing___throw_bad_function_call_23() });
        }
        ({
            std___cpp2rust_callable_base_void_::call_virtual(LvalueRef::bind(
                this.with(|__s| __s.callable_.clone()),
            ))
        });
        return;
    }
}
impl Destructible for std_function_void____ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let __p = this.with(|__s| __s.callable_.clone());
            if !__p.is_null() {
                let __p = __p.clone();
                let __f = __p.with(|__s| __s.__vptr).get().__delete;
                __f(__p);
            }
        };
    }
}
impl Default for std_function_void____ {
    fn default() -> Self {
        {
            std_function_void____ {
                callable_: Ptr::<std___cpp2rust_callable_base_void_>::null(),
            }
        }
    }
}
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct std___cpp2rust_callable_base_void_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std___cpp2rust_callable_base_void__VTable>,
}
pub struct std___cpp2rust_callable_base_void__VTable {
    pub __type: TypeInfo,
    pub __cast: fn(
        Ptr<std___cpp2rust_callable_base_void_>,
        ::std::any::TypeId,
    ) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std___cpp2rust_callable_base_void_>),
    pub __destroy: fn(Ptr<std___cpp2rust_callable_base_void_>),
    pub call: fn(LvalueRef<std___cpp2rust_callable_base_void_>),
    pub clone: fn(
        LvalueRef<Const<std___cpp2rust_callable_base_void_>>,
    ) -> Ptr<std___cpp2rust_callable_base_void_>,
    pub type_:
        fn(LvalueRef<Const<std___cpp2rust_callable_base_void_>>) -> LvalueRef<Const<std_type_info>>,
}
impl std___cpp2rust_callable_base_void_ {
    const __VTABLE_0: std___cpp2rust_callable_base_void__VTable =
        std___cpp2rust_callable_base_void__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_base_void_>(
                c"St24__cpp2rust_callable_baseIvJEE",
            ),
            __cast: |__this, __type| {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_void_>() {
                    return Some(Box::new(__p.clone()));
                }
                None
            },
            __delete: |_| pure_virtual_call(),
            __destroy: |_| pure_virtual_call(),
            call: |__this| pure_virtual_call(),
            clone: |__this| pure_virtual_call(),
            type_: |__this| pure_virtual_call(),
        };
    pub fn call_virtual(this: LvalueRef<std___cpp2rust_callable_base_void_>) {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().call;
        __f(this)
    }
    pub fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_void_>>,
    ) -> Ptr<std___cpp2rust_callable_base_void_> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().clone;
        __f(this)
    }
    pub fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_void_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().type_;
        __f(this)
    }
}
impl Polymorphic for std___cpp2rust_callable_base_void_ {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std___cpp2rust_callable_base_void_>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___cpp2rust_callable_base_void_ {
    fn delete_virtual(__p: Ptr<std___cpp2rust_callable_base_void_>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_void_ {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_base_void_>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_void_ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&std___cpp2rust_callable_base_void_::__VTABLE_0));
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_callable_base_void_>>,
    ) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&std___cpp2rust_callable_base_void_::__VTABLE_0));
    }
}
impl Destructible for std___cpp2rust_callable_base_void_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&std___cpp2rust_callable_base_void_::__VTABLE_0));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_map_int__int_ {}
impl std___cpp2rust_key_of_map_int__int_ {
    pub fn key(value: LvalueRef<Const<(Value<i32>, Value<i32>)>>) -> LvalueRef<Const<i32>> {
        let value = value.const_cast();
        return LvalueRef::bind((*value.upgrade().deref()).0.as_pointer());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_
{}
impl std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ { pub fn key ( value: LvalueRef<Const<(Value<Vec<i8>>, Value<i32>) >>, ) -> LvalueRef<Const<Vec<i8> >> { let value = value.const_cast(); return LvalueRef ::bind ( ((*value.upgrade().deref()) ).0 .as_pointer() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<(Value<i32>, Value<i32>)>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(this, __allocator_).write(other.with(|__s| __s . __allocator_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<i32>, Value<i32>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > = this .with(|__s| __s . __node_ .clone()) ;
;
;
field!(this , __node_) .write( other.with(|__s| __s . __node_ .clone()) ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<i32>, Value<i32>)> > = this .with(|__s| __s . __allocator_ .clone()) ;
;
;
field!(this , __allocator_) .write( other.with(|__s| __s . __allocator_ .clone()) ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
( { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . __node_ .clone()) ).is_null() ) { ( { __cpp2rust_delete_10 ( LvalueRef ::bind ( this .with(|__s| __s . __allocator_ .clone()) ) , this .with(|__s| __s . __node_ .clone()) , ) } ) ;
} { let __p = this .with(|__s| __s . __allocator_ .clone()) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<i32>, Value<i32>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { #[offset(0)] #[byte_size(8)] pub __node_ : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > , #[offset(8)] #[byte_size(8)] pub __allocator_ : Ptr< CxxAllocator<(Value<Vec<i8>>, Value<i32>)> > , }
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(this, __allocator_).write(other.with(|__s| __s . __allocator_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > = this .with(|__s| __s . __node_ .clone()) ;
;
;
field!(this , __node_) .write( other.with(|__s| __s . __node_ .clone()) ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<Vec<i8>>, Value<i32>)> > = this .with(|__s| __s . __allocator_ .clone()) ;
;
;
field!(this , __allocator_) .write( other.with(|__s| __s . __allocator_ .clone()) ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
( { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . __node_ .clone()) ).is_null() ) { ( { __cpp2rust_delete_11 ( LvalueRef ::bind ( this .with(|__s| __s . __allocator_ .clone()) ) , this .with(|__s| __s . __node_ .clone()) , ) } ) ;
} { let __p = this .with(|__s| __s . __allocator_ .clone()) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_hash_node_std_pair_const_int__int__>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<(Value<i32>, Value<i32>)>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(this, __allocator_).write(other.with(|__s| __s . __allocator_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<i32>, Value<i32>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > = this .with(|__s| __s . __node_ .clone()) ;
;
;
field!(this , __node_) .write( other.with(|__s| __s . __node_ .clone()) ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<i32>, Value<i32>)> > = this .with(|__s| __s . __allocator_ .clone()) ;
;
;
field!(this , __allocator_) .write( other.with(|__s| __s . __allocator_ .clone()) ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
( { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . __node_ .clone()) ).is_null() ) { ( { __cpp2rust_delete_12 ( LvalueRef ::bind ( this .with(|__s| __s . __allocator_ .clone()) ) , this .with(|__s| __s . __node_ .clone()) , ) } ) ;
} { let __p = this .with(|__s| __s . __allocator_ .clone()) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { __node_ : Ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<i32>, Value<i32>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, node)));
 } }); } pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, node)));
 } }); } pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, node)));
 } }); } pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { position : <std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_hash_link {
    #[offset(0)]
    #[byte_size(8)]
    pub next: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_link {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_hash_link {
    fn default() -> Self {
        {
            std___cpp2rust_hash_link {
                next: Ptr::<std___cpp2rust_hash_link>::null(),
            }
        }
    }
}
impl std___cpp2rust_hash_node_std_pair_const_int__int__ {
    pub fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<(Value<i32>, Value<i32>)>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        Constructor::construct(
            (field_ptr!(this, value)),
            (((args).clone()).bind_lvalue_const(),),
        );
    }
}
impl std___cpp2rust_hash_node_std_pair_const_int__int__ {
    pub fn constructor_1_2(this: Ptr<Self>, args: RvalueRef<(Value<i32>, Value<i32>)>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        Constructor::construct((field_ptr!(this, value)), (((args).clone()).bind_rvalue(),));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_hash_node_std_pair_const_int__int__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_hash_link,
    #[offset(8)]
    pub code: usize,
    #[offset(16)]
    #[byte_size(8)]
    pub value: (Value<i32>, Value<i32>),
}
impl Upcast<std___cpp2rust_hash_link> for std___cpp2rust_hash_node_std_pair_const_int__int__ {
    fn upcast(
        __p: Ptr<std___cpp2rust_hash_node_std_pair_const_int__int__>,
    ) -> Ptr<std___cpp2rust_hash_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_hash_node_std_pair_const_int__int__> for std___cpp2rust_hash_link {
    fn downcast(
        __p: Ptr<std___cpp2rust_hash_link>,
    ) -> Ptr<std___cpp2rust_hash_node_std_pair_const_int__int__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>(offset_of_field!(
                std___cpp2rust_hash_node_std_pair_const_int__int__,
                __base
            ))
        })
    }
}
pub fn __cpp2rust_next_bucket_count_24(mut n: usize) -> usize {
    if (n < 14_usize) {
        return (({
            let __idx0 = (n) as usize;
            small_25.with(|rc| rc.borrow()[__idx0])
        }) as usize);
    }
    let mut count: usize = (::std::mem::size_of::<[u32; 239]>() as usize)
        .wrapping_div((::std::mem::size_of::<u32>() as usize));
    let mut first: usize = 0_usize;
    'loop_: while (count > 0_usize) {
        let mut half: usize = (count).wrapping_div(2_usize);
        if ((({
            let __idx0 = ((first).wrapping_add(half)) as usize;
            primes_26.with(|rc| rc.borrow()[__idx0])
        }) as usize)
            < n)
        {
            first = { (first).wrapping_add((half).wrapping_add(1_usize)) };
            count = { (count).wrapping_sub((half).wrapping_add(1_usize)) };
        } else {
            count = half;
        }
    }
    return if (first
        < (::std::mem::size_of::<[u32; 239]>() as usize)
            .wrapping_div((::std::mem::size_of::<u32>() as usize)))
    {
        (({
            let __idx0 = (first) as usize;
            primes_26.with(|rc| rc.borrow()[__idx0])
        }) as usize)
    } else {
        (n | 1_usize)
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_hash_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(Value<i32>, Value<i32>)> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>(
                    offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__int__, __base),
                )
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_> {
        let this = this.as_pointer();
        field!(this, __link_).write(
            this.with(|__s| __s.__link_.clone())
                .with(|__s| __s.next.clone()),
        );
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ =
            (*this.upgrade().deref()).clone();
        field!(this, __link_).write(
            this.with(|__s| __s.__link_.clone())
                .with(|__s| __s.next.clone()),
        );
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<i32>);
    type Pointer = Ptr<(Value<i32>, Value<i32>)>;
    type Reference = LvalueRef<(Value<i32>, Value<i32>)>;
    type IteratorCategory = ForwardIteratorTag;
}
impl Default for std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ {
    fn default() -> Self {
        {
            std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ {
                __link_: Ptr::<std___cpp2rust_hash_link>::null(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ {}
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<i32>);
    type Pointer = Ptr<(Value<i32>, Value<i32>)>;
    type Reference = LvalueRef<Const<(Value<i32>, Value<i32>)>>;
    type IteratorCategory = ForwardIteratorTag;
}
pub fn operator_eq_27(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } == { b.with(|__s| __s.__link_.clone()) });
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(56)]
pub struct std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_
{
    #[offset(0)]
    #[byte_size(8)]
    head_: Ptr<std___cpp2rust_hash_link>,
    #[offset(8)]
    #[byte_size(8)]
    buckets_: Ptr<Ptr<std___cpp2rust_hash_link>>,
    #[offset(16)]
    bucket_count_: usize,
    #[offset(24)]
    size_: usize,
    #[offset(32)]
    max_load_factor_: f32,
    #[offset(40)]
    next_resize_: usize,
    #[offset(48)]
    #[byte_size(1)]
    hash_: std_hash_int_,
    #[offset(49)]
    #[byte_size(1)]
    equal_: std_equal_to_int_,
    #[offset(50)]
    #[byte_size(1)]
    allocator_: CxxAllocator<(Value<i32>, Value<i32>)>,
}
impl std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ { pub  fn constructor_1(this: Ptr<Self>, mut buckets: usize , hash: LvalueRef<Const<std_hash_int_ >>, equal: LvalueRef<Const<std_equal_to_int_ >>, allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)> >>, ) { let hash = hash.const_cast(); let equal = equal.const_cast(); let allocator = allocator.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(hash.read() ); field!(this, equal_).write(equal.read() ); field!(this, allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this.clone()) , 1_usize , ) } ) ;
( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , buckets , ) } ) , ) } ) ;
} pub  fn constructor_13(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ >>, ) { let other = other.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(other.with(|__s| __s . hash_ ) ); field!(this, equal_).write(other.with(|__s| __s . equal_ ) ); ( { __cpp2rust_copied_13 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_15(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ >, ) { let other = other.as_pointer(); field!(this, head_).write(other.with(|__s| __s . head_ .clone()) ); field!(this, buckets_).write(other.with(|__s| __s . buckets_ .clone()) ); field!(this, bucket_count_).write(other.with(|__s| __s . bucket_count_ ) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, max_load_factor_).write(other.with(|__s| __s . max_load_factor_ ) ); field!(this, next_resize_).write(other.with(|__s| __s . next_resize_ ) ); field!(this, hash_).write(other.with(|__s| __s . hash_ ) ); field!(this, equal_).write(other.with(|__s| __s . equal_ ) ); field!(this, allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); let __rhs = Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ;
field!(other, head_) .write( __rhs ) ;
field!(other, buckets_) .write( Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ) ;
field!(other, size_) .write( 0_usize ) ;
field!(other, next_resize_) .write( 0_usize ) ;
( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) } ) ;
} pub fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), Ptr::<std___cpp2rust_hash_link>::null() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . bucket_count_ ) , ) } ) ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_12 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); swap((field_ptr!(this , head_) ).bind_lvalue(), (field_ptr!(other , head_) ).bind_lvalue()) ;
swap((field_ptr!(this , buckets_) ).bind_lvalue(), (field_ptr!(other , buckets_) ).bind_lvalue()) ;
swap(((field_ptr!(this , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , max_load_factor_) ).bind_lvalue(), (field_ptr!(other , max_load_factor_) ).bind_lvalue()) ;
swap(((field_ptr!(this , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , hash_) ).bind_lvalue(), (field_ptr!(other , hash_) ).bind_lvalue()) ;
swap((field_ptr!(this , equal_) ).bind_lvalue(), (field_ptr!(other , equal_) ).bind_lvalue()) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_15 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} else { { let position : Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::begin_21 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_0: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));! ( ( { temporary!(__tmp_0 = Rc::new(RefCell::new(( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::end_24 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_eq_27 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_0.as_pointer() ) , ) } ) ) } { 'for_body: { { let __v: Value<(Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__insert_node ( LvalueRef::bind(this.clone()) , __v.as_pointer() , ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__new_75_struct_std_pair_const_int__int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).as_pointer() ) , ) } ) , ) } ) ;
} ;
} std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} } fn __key ( mut link : Ptr< std___cpp2rust_hash_link > , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__int__, __base))) , value) ) , ) } ) ).const_cast() ) ;
} fn __bucket ( this: LvalueRef<Const<Self>> , mut link : Ptr< std___cpp2rust_hash_link > , ) -> usize { let this = this.const_cast(); return ( (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__int__, __base))) .with(|__s| __s . code ) ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) ;
} fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this = this.as_pointer(); let mut count : usize = ( { __cpp2rust_next_bucket_count_24 ( n , ) } ) ;
;
;
if ( n != 0_usize ) { field!(this , next_resize_) .write( ( ( ( ( count as f64 ) * ( this .with(|__s| __s . max_load_factor_ ) as f64 ) ) ) as usize ) ) ;
} return count ;
} fn __grow ( this: LvalueRef<Self> , mut n : usize , ) { let this = this.as_pointer(); if ( ( this .with(|__s| __s . size_ ) ) . wrapping_add ( n ) <= this .with(|__s| __s . next_resize_ ) ) { ;
return ;
;
} let mut size : usize = ( this .with(|__s| __s . size_ ) ) . wrapping_add ( n ) ;
;
;
if ( ( this .with(|__s| __s . next_resize_ ) == 0_usize ) ) && ( ( size < 11_usize ) ) { size = 11_usize ;
} let mut needed : f64 = ( ( size as f64 ) / ( this .with(|__s| __s . max_load_factor_ ) as f64 ) ) ;
;
;
if ( needed >= ( this .with(|__s| __s . bucket_count_ ) as f64 ) ) { let mut count : usize = ( ( needed as usize ) ) . wrapping_add ( 1_usize ) ;
;
;
if ( count < ( this .with(|__s| __s . bucket_count_ ) ) . wrapping_mul ( 2_usize ) ) { count = ( this .with(|__s| __s . bucket_count_ ) ) . wrapping_mul ( 2_usize ) ;
} ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__rehash ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , count , ) } ) , ) } ) ;
} else { field!(this , next_resize_) .write( ( ( ( ( this .with(|__s| __s . bucket_count_ ) as f64 ) * ( this .with(|__s| __s . max_load_factor_ ) as f64 ) ) ) as usize ) ) ;
} } fn __attach ( this: LvalueRef<Self> , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > , mut code : usize , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); { ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__grow ( LvalueRef::bind(this.clone()) , 1_usize , ) } ) ;
field!(node , code) .write( code ) ;
( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__link_first ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ( code ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) , ) } ) ;
} field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __link_first ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_hash_link > , mut bucket : usize , ) { let this = this.as_pointer(); if ! ( ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() ) { field!(link , next) .write( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) .with(|__s| __s . next .clone()) ) ;
field!(( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) , next) .write( (link ).clone() ) ;
;
return ;
;
} field!(link , next) .write( this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ) ;
field!(this .with(|__s| __s . head_ .clone()) , next) .write( (link ).clone() ) ;
if ! ( ( link .with(|__s| __s . next .clone()) ).is_null() ) { elem!(this .with(|__s| __s . buckets_ .clone()) , ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__bucket ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . next .clone()) , ) } ) ) .write( (link ).clone() ) ;
} elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .write( this .with(|__s| __s . head_ .clone()) ) ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > , ) { let this = this.as_pointer(); let mut code : usize = ( { std_hash_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , hash_) ) , ((( { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast().read()) , ) } ) ;
;
;
{ { let mut found : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > = ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__find_88_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , code , ) } ) ;
;
;
if ! ( found ).is_null() { ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) } ) ;
__return .write ( (Rc::new(RefCell::new(({ let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), (found ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} } __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(this.clone()) , (node ).clone() , code , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
field!(this .with(|__s| __s . head_ .clone()) , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) } ) ;
let mut previous : Ptr< std___cpp2rust_hash_link > = Ptr::<std___cpp2rust_hash_link>::null() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = link .with(|__s| __s . next .clone()) ;
;
;
let mut bucket : usize = ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) } ) ;
;
;
{ ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__link_first ( LvalueRef::bind(this.clone()) , (link ).clone() , bucket , ) } ) ;
} previous = (link ).clone() ;
previous_bucket = bucket ;
link = (next ).clone() ;
} } fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); if ( ( count != this .with(|__s| __s . bucket_count_ ) ) ) || ( ( this .with(|__s| __s . buckets_ .clone()) ).is_null() ) { this .with(|__s| __s . buckets_ .clone()) .delete() ;
field!(this , buckets_) .write( Ptr::alloc_array((0..count ).map(|_| Ptr::<std___cpp2rust_hash_link>::null()).collect::<Box<[Ptr< std___cpp2rust_hash_link > ]>>()) ) ;
field!(this , bucket_count_) .write( count ) ;
} { let mut i : usize = 0_usize ;
;
;
'loop_: while ( i < count ) { 'for_body: { elem!(this .with(|__s| __s . buckets_ .clone()) , i ) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} i . prefix_inc () ;
} } } fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . head_ .clone()) , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
field!(this , size_) .write( 0_usize ) ;
( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) } ) ;
} fn __destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = link .with(|__s| __s . next .clone()) ;
;
;
( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__int__, __base))) , ) } ) ;
link = (next ).clone() ;
} field!(this .with(|__s| __s . head_ .clone()) , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . bucket_count_ ) , ) } ) ;
let mut last : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) ;
;
;
{ let mut link : Ptr< std___cpp2rust_hash_link > = other.with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > = ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__new_75_struct_std_pair_const_int__int__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__int__, __base))) , value) ) , ) } ) ;
;
;
field!(node , code) .write( (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__int__, __base))) .with(|__s| __s . code ) ) ;
field!(last , next) .write( (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
let mut bucket : usize = ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__bucket ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
;
;
if ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() { elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .write( (last ).clone() ) ;
} last = (node ).map_non_null(|__p| field_ptr!(__p, __base)) ;
} link = link .with(|__s| __s . next .clone()) ;
} } field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
field!(this , max_load_factor_) .write( other.with(|__s| __s . max_load_factor_ ) ) ;
field!(this , next_resize_) .write( other.with(|__s| __s . next_resize_ ) ) ;
} fn __new_75_struct_std_pair_const_int__int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<(Value<i32>, Value<i32>) >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_4 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_struct_std_pair_const_int__int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<i32>, Value<i32>) >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_5 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __find_88_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, mut code : usize , ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > { let this = this.const_cast(); let key = key.const_cast(); let mut bucket : usize = ( code ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) ;
;
;
if ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() { return Ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>::null() ;
} let mut link : Ptr< std___cpp2rust_hash_link > = ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && ( ({ ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) } )  } == { bucket  }) ) { let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > = (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__int__, __base))) ;
;
;
if ( ({ node .with(|__s| __s . code )  } == { code  }) ) && ( ( { std_equal_to_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ) { return node ;
} link = link .with(|__s| __s . next .clone()) ;
} return Ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>::null() ;
} }
impl Destructible for std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
this .with(|__s| __s . buckets_ .clone()) .delete() ;
this .with(|__s| __s . head_ .clone()) .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , hash_) .write( other.with(|__s| __s . hash_ ) ) ;
field!(this , equal_) .write( other.with(|__s| __s . equal_ ) ) ;
( { __cpp2rust_copy_allocator_21 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_17 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_19 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
field!(other, next_resize_) .write( 0_usize ) ;
( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) } ) ;
} else { ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} } return LvalueRef ::bind ( (this ).clone() ) ;
} }
libcc2rs::shared_static!(
    static small_25: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        1_u32, 2_u32, 2_u32, 3_u32, 5_u32, 5_u32, 7_u32, 7_u32, 11_u32, 11_u32, 11_u32, 11_u32,
        13_u32, 13_u32,
    ])));
);
libcc2rs::shared_static!(
    static primes_26: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        17_u32,
        19_u32,
        23_u32,
        29_u32,
        31_u32,
        37_u32,
        41_u32,
        43_u32,
        47_u32,
        53_u32,
        59_u32,
        61_u32,
        67_u32,
        71_u32,
        73_u32,
        79_u32,
        83_u32,
        89_u32,
        97_u32,
        103_u32,
        109_u32,
        113_u32,
        127_u32,
        137_u32,
        139_u32,
        149_u32,
        157_u32,
        167_u32,
        179_u32,
        193_u32,
        199_u32,
        211_u32,
        227_u32,
        241_u32,
        257_u32,
        277_u32,
        293_u32,
        313_u32,
        337_u32,
        359_u32,
        383_u32,
        409_u32,
        439_u32,
        467_u32,
        503_u32,
        541_u32,
        577_u32,
        619_u32,
        661_u32,
        709_u32,
        761_u32,
        823_u32,
        887_u32,
        953_u32,
        1031_u32,
        1109_u32,
        1193_u32,
        1289_u32,
        1381_u32,
        1493_u32,
        1613_u32,
        1741_u32,
        1879_u32,
        2029_u32,
        2179_u32,
        2357_u32,
        2549_u32,
        2753_u32,
        2971_u32,
        3209_u32,
        3469_u32,
        3739_u32,
        4027_u32,
        4349_u32,
        4703_u32,
        5087_u32,
        5503_u32,
        5953_u32,
        6427_u32,
        6949_u32,
        7517_u32,
        8123_u32,
        8783_u32,
        9497_u32,
        10273_u32,
        11113_u32,
        12011_u32,
        12983_u32,
        14033_u32,
        15173_u32,
        16411_u32,
        17749_u32,
        19183_u32,
        20753_u32,
        22447_u32,
        24281_u32,
        26267_u32,
        28411_u32,
        30727_u32,
        33223_u32,
        35933_u32,
        38873_u32,
        42043_u32,
        45481_u32,
        49201_u32,
        53201_u32,
        57557_u32,
        62233_u32,
        67307_u32,
        72817_u32,
        78779_u32,
        85229_u32,
        92203_u32,
        99733_u32,
        107897_u32,
        116731_u32,
        126271_u32,
        136607_u32,
        147793_u32,
        159871_u32,
        172933_u32,
        187091_u32,
        202409_u32,
        218971_u32,
        236897_u32,
        256279_u32,
        277261_u32,
        299951_u32,
        324503_u32,
        351061_u32,
        379787_u32,
        410857_u32,
        444487_u32,
        480881_u32,
        520241_u32,
        562841_u32,
        608903_u32,
        658753_u32,
        712697_u32,
        771049_u32,
        834181_u32,
        902483_u32,
        976369_u32,
        1056323_u32,
        1142821_u32,
        1236397_u32,
        1337629_u32,
        1447153_u32,
        1565659_u32,
        1693859_u32,
        1832561_u32,
        1982627_u32,
        2144977_u32,
        2320627_u32,
        2510653_u32,
        2716249_u32,
        2938679_u32,
        3179303_u32,
        3439651_u32,
        3721303_u32,
        4026031_u32,
        4355707_u32,
        4712381_u32,
        5098259_u32,
        5515729_u32,
        5967347_u32,
        6456007_u32,
        6984629_u32,
        7556579_u32,
        8175383_u32,
        8844859_u32,
        9569143_u32,
        10352717_u32,
        11200489_u32,
        12117689_u32,
        13109983_u32,
        14183539_u32,
        15345007_u32,
        16601593_u32,
        17961079_u32,
        19431899_u32,
        21023161_u32,
        22744717_u32,
        24607243_u32,
        26622317_u32,
        28802401_u32,
        31160981_u32,
        33712729_u32,
        36473443_u32,
        39460231_u32,
        42691603_u32,
        46187573_u32,
        49969847_u32,
        54061849_u32,
        58488943_u32,
        63278561_u32,
        68460391_u32,
        74066549_u32,
        80131819_u32,
        86693767_u32,
        93793069_u32,
        101473717_u32,
        109783337_u32,
        118773397_u32,
        128499677_u32,
        139022417_u32,
        150406843_u32,
        162723577_u32,
        176048909_u32,
        190465427_u32,
        206062531_u32,
        222936881_u32,
        241193053_u32,
        260944219_u32,
        282312799_u32,
        305431229_u32,
        330442829_u32,
        357502601_u32,
        386778277_u32,
        418451333_u32,
        452718089_u32,
        489790921_u32,
        529899637_u32,
        573292817_u32,
        620239453_u32,
        671030513_u32,
        725980837_u32,
        785430967_u32,
        849749479_u32,
        919334987_u32,
        994618837_u32,
        1076067617_u32,
        1164186217_u32,
        1259520799_u32,
        1362662261_u32,
        1474249943_u32,
        1594975441_u32,
        1725587117_u32,
        1866894511_u32,
    ])));
);
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ { #[offset(0)] #[byte_size(56)] pub __base : std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ , }
impl Upcast<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_> for std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ {  fn upcast(__p: Ptr< std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ > ) -> Ptr< std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___> for std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ {  fn downcast(__p: Ptr< std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ > ) -> Ptr< std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___>(offset_of_field!(std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___, __base))) } }
impl std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ { pub  fn constructor_1(this: Ptr<Self>, ) { { temporary!(__tmp_1: Value<std_hash_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_2: Value<std_equal_to_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_3: Value<CxxAllocator<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::constructor_1(field_ptr!(this, __base), 0_usize , LvalueRef::bind(temporary!(__tmp_1 = Rc::new(RefCell::new(<std_hash_int_ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_2 = Rc::new(RefCell::new(<std_equal_to_int_ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_3 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) } ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub fn at_4 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> LvalueRef<i32 > { let this = this.as_pointer(); let key = key.const_cast(); let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > = ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__find_88_int ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ( { std_hash_int_ :: operator_call ( LvalueRef::bind(field_ptr!(field_ptr!(this , __base) , hash_) ) , (key.read()) , ) } ) , ) } ) ;
;
;
if ( node ).is_null() { ( { throwing___throw_out_of_range_28 ( Ptr::<i8 >::from_string_literal(b"unordered_map::at" ) , ) } ) ;
} return LvalueRef ::bind ( ((*node .upgrade().deref()) . value ).1 .as_pointer() ) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::constructor_13(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::constructor_15(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(32)]
pub struct std___cpp2rust_tree_link {
    #[offset(0)]
    #[byte_size(8)]
    pub parent: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    #[byte_size(8)]
    pub left: Ptr<std___cpp2rust_tree_link>,
    #[offset(16)]
    #[byte_size(8)]
    pub right: Ptr<std___cpp2rust_tree_link>,
    #[offset(24)]
    pub red: bool,
}
impl std___cpp2rust_tree_link {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tree_link {
    fn default() -> Self {
        {
            std___cpp2rust_tree_link {
                parent: Ptr::<std___cpp2rust_tree_link>::null(),
                left: Ptr::<std___cpp2rust_tree_link>::null(),
                right: Ptr::<std___cpp2rust_tree_link>::null(),
                red: true,
            }
        }
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<Const<(Value<i32>, Value<i32>)>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(
            (field_ptr!(this, value)),
            (((args).clone()).bind_lvalue_const(),),
        );
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub fn constructor_1_2(this: Ptr<Self>, args: RvalueRef<(Value<i32>, Value<i32>)>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((field_ptr!(this, value)), (((args).clone()).bind_rvalue(),));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std___cpp2rust_tree_node_std_pair_const_int__int__ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(28)]
    #[byte_size(8)]
    pub value: (Value<i32>, Value<i32>),
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_int__int__ {
    fn upcast(
        __p: Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__>,
    ) -> Ptr<std___cpp2rust_tree_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_int__int__> for std___cpp2rust_tree_link {
    fn downcast(
        __p: Ptr<std___cpp2rust_tree_link>,
    ) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>(offset_of_field!(
                std___cpp2rust_tree_node_std_pair_const_int__int__,
                __base
            ))
        })
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { pub  fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<Const<(Value<Vec<i8>>, Value<i32>) >>, ) { let args = args.const_cast(); field!(this, __base).write(<std___cpp2rust_tree_link >::default() ); Constructor::construct((field_ptr!(this, value)), (((args ).clone()).bind_lvalue_const(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { pub  fn constructor_1_2(this: Ptr<Self>, args: RvalueRef<(Value<Vec<i8>>, Value<i32>) >, ) { let args = args.as_pointer(); field!(this, __base).write(<std___cpp2rust_tree_link >::default() ); Constructor::construct((field_ptr!(this, value)), (((args ).clone()).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, CopyAssignable, MoveAssignable)]
#[byte_size(72)]
pub struct std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__
{
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(32)]
    #[byte_size(40)]
    pub value: (Value<Vec<i8>>, Value<i32>),
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ {  fn upcast(__p: Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > ) -> Ptr< std___cpp2rust_tree_link >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__> for std___cpp2rust_tree_link {  fn downcast(__p: Ptr< std___cpp2rust_tree_link > ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base))) } }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { pub  fn constructor_6(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ >, ) { let _a0 = _a0.as_pointer(); field!(this, __base).write(((*_a0.upgrade().deref()) . __base ).clone() ); Constructor::construct((field_ptr!(this, value)), ((field_ptr!(_a0 , value) ).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } }
pub fn __cpp2rust_tree_next_29(
    mut link: Ptr<std___cpp2rust_tree_link>,
) -> Ptr<std___cpp2rust_tree_link> {
    if !((link.with(|__s| __s.right.clone())).is_null()) {
        link = link.with(|__s| __s.right.clone());
        'loop_: while !((link.with(|__s| __s.left.clone())).is_null()) {
            link = link.with(|__s| __s.left.clone());
        }
        return link;
    }
    let mut parent: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.parent.clone());
    'loop_: while ({ (link).clone() } == { parent.with(|__s| __s.right.clone()) }) {
        link = (parent).clone();
        parent = parent.with(|__s| __s.parent.clone());
    }
    return if ({ link.with(|__s| __s.right.clone()) } != { (parent).clone() }) {
        (parent).clone()
    } else {
        (link).clone()
    };
}
pub fn __cpp2rust_tree_previous_30(
    mut link: Ptr<std___cpp2rust_tree_link>,
) -> Ptr<std___cpp2rust_tree_link> {
    if (link.with(|__s| __s.red))
        && (((link.with(|__s| __s.parent.clone())).is_null())
            || ({
                link.with(|__s| __s.parent.clone())
                    .with(|__s| __s.parent.clone())
            } == { (link).clone() }))
    {
        return link.with(|__s| __s.right.clone());
    }
    if !((link.with(|__s| __s.left.clone())).is_null()) {
        link = link.with(|__s| __s.left.clone());
        'loop_: while !((link.with(|__s| __s.right.clone())).is_null()) {
            link = link.with(|__s| __s.right.clone());
        }
        return link;
    }
    let mut parent: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.parent.clone());
    'loop_: while ({ (link).clone() } == { parent.with(|__s| __s.left.clone()) }) {
        link = (parent).clone();
        parent = parent.with(|__s| __s.parent.clone());
    }
    return parent;
}
pub fn __cpp2rust_tree_replace_31(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut from: Ptr<std___cpp2rust_tree_link>,
    mut to: Ptr<std___cpp2rust_tree_link>,
) {
    let mut parent: Ptr<std___cpp2rust_tree_link> = from.with(|__s| __s.parent.clone());
    if ({ (parent).clone() } == { (header).clone() }) {
        field!(header, parent).write((to).clone());
    } else if ({ (from).clone() } == { parent.with(|__s| __s.left.clone()) }) {
        field!(parent, left).write((to).clone());
    } else {
        field!(parent, right).write((to).clone());
    }
    if !((to).is_null()) {
        field!(to, parent).write((parent).clone());
    }
}
pub fn __cpp2rust_tree_rotate_left_32(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.right.clone());
    field!(link, right).write(up.with(|__s| __s.left.clone()));
    if !((up.with(|__s| __s.left.clone())).is_null()) {
        field!(up.with(|__s| __s.left.clone()), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_31((header).clone(), (link).clone(), (up).clone()) });
    field!(up, left).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_rotate_right_33(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.left.clone());
    field!(link, left).write(up.with(|__s| __s.right.clone()));
    if !((up.with(|__s| __s.right.clone())).is_null()) {
        field!(up.with(|__s| __s.right.clone()), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_31((header).clone(), (link).clone(), (up).clone()) });
    field!(up, right).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_insert_34(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut parent: Ptr<std___cpp2rust_tree_link>,
    mut left: bool,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    field!(link, parent).write((parent).clone());
    field!(link, left).write(Ptr::<std___cpp2rust_tree_link>::null());
    field!(link, right).write(Ptr::<std___cpp2rust_tree_link>::null());
    field!(link, red).write(true);
    if ({ (parent).clone() } == { (header).clone() }) {
        field!(header, parent).write((link).clone());
        field!(header, left).write((link).clone());
        field!(header, right).write((link).clone());
    } else if left {
        field!(parent, left).write((link).clone());
        if ({ (parent).clone() } == { header.with(|__s| __s.left.clone()) }) {
            field!(header, left).write((link).clone());
        }
    } else {
        field!(parent, right).write((link).clone());
        if ({ (parent).clone() } == { header.with(|__s| __s.right.clone()) }) {
            field!(header, right).write((link).clone());
        }
    }
    'loop_: while ({ (link).clone() } != { header.with(|__s| __s.parent.clone()) })
        && (link.with(|__s| __s.parent.clone()).with(|__s| __s.red))
    {
        parent = link.with(|__s| __s.parent.clone());
        let mut grandparent: Ptr<std___cpp2rust_tree_link> = parent.with(|__s| __s.parent.clone());
        let mut parent_left: bool =
            ({ (parent).clone() } == { grandparent.with(|__s| __s.left.clone()) });
        let mut uncle: Ptr<std___cpp2rust_tree_link> = if parent_left {
            grandparent.with(|__s| __s.right.clone())
        } else {
            grandparent.with(|__s| __s.left.clone())
        };
        if (!((uncle).is_null())) && (uncle.with(|__s| __s.red)) {
            field!(parent, red).write(false);
            field!(uncle, red).write(false);
            field!(grandparent, red).write(true);
            link = (grandparent).clone();
            continue 'loop_;
        }
        if parent_left {
            if ({ (link).clone() } == { parent.with(|__s| __s.right.clone()) }) {
                ({ __cpp2rust_tree_rotate_left_32((header).clone(), (parent).clone()) });
                link = (parent).clone();
                parent = link.with(|__s| __s.parent.clone());
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            ({ __cpp2rust_tree_rotate_right_33((header).clone(), (grandparent).clone()) });
        } else {
            if ({ (link).clone() } == { parent.with(|__s| __s.left.clone()) }) {
                ({ __cpp2rust_tree_rotate_right_33((header).clone(), (parent).clone()) });
                link = (parent).clone();
                parent = link.with(|__s| __s.parent.clone());
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            ({ __cpp2rust_tree_rotate_left_32((header).clone(), (grandparent).clone()) });
        }
    }
    field!(header.with(|__s| __s.parent.clone()), red).write(false);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(Value<i32>, Value<i32>)> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>(
                    offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__int__, __base),
                )
            }),
            value
        ));
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<(Value<i32>, Value<i32>)> {
        let this = this.const_cast();
        return (field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>(
                    offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__int__, __base),
                )
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_> {
        let this = this.as_pointer();
        let __rhs = ({ __cpp2rust_tree_next_29(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ =
            (*this.upgrade().deref()).clone();
        let __rhs = ({ __cpp2rust_tree_next_29(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<i32>);
    type Pointer = Ptr<(Value<i32>, Value<i32>)>;
    type Reference = LvalueRef<(Value<i32>, Value<i32>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    fn default() -> Self {
        {
            std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
                __link_: Ptr::<std___cpp2rust_tree_link>::null(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
    ) {
        let other = other.const_cast();
        field!(this, __link_).write(other.with(|__s| __s.__link_.clone()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<i32>);
    type Pointer = Ptr<(Value<i32>, Value<i32>)>;
    type Reference = LvalueRef<Const<(Value<i32>, Value<i32>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, mut link: Ptr< std___cpp2rust_tree_link > , ) { field!(this, __link_).write((link ).clone() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(Value<Vec<i8>>, Value<i32>) > { let this = this.const_cast(); return LvalueRef ::bind ( field_ptr!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base))) , value) ) ;
} pub fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > { let this = this.as_pointer(); let __rhs = ( { __cpp2rust_tree_next_29 ( this .with(|__s| __s . __link_ .clone()) , ) } ) ;
field!(this , __link_) .write( __rhs ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = this.as_pointer(); let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ = (( * this .upgrade().deref() ) ).clone() ;
;
;
let __rhs = ( { __cpp2rust_tree_next_29 ( this .with(|__s| __s . __link_ .clone()) , ) } ) ;
field!(this , __link_) .write( __rhs ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<i32>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<i32>) > ; type Reference = LvalueRef<(Value<Vec<i8>>, Value<i32>) >; type IteratorCategory = BidirectionalIteratorTag ; }
impl Default for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { fn default() -> Self { { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { __link_ : Ptr::<std___cpp2rust_tree_link>::null() , } } } }
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_ { pub  fn constructor_3_1(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ >>, ) { let other = other.const_cast(); field!(this, __link_).write(other.with(|__s| __s . __link_ .clone()) ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_ { pub  fn constructor_2(this: Ptr<Self>, mut link: Ptr< std___cpp2rust_tree_link > , ) { field!(this, __link_).write((link ).clone() ); } pub fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> Ptr< (Value<Vec<i8>>, Value<i32>) > { let this = this.const_cast(); return ( field_ptr!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base))) , value) ) ;
} }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<i32>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<i32>) > ; type Reference = LvalueRef<Const<(Value<Vec<i8>>, Value<i32>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
pub fn operator_eq_35(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } == { b.with(|__s| __s.__link_.clone()) });
}
pub fn operator_eq_36(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } == { b.with(|__s| __s.__link_.clone()) });
}
pub fn operator_eq_37(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } == { b.with(|__s| __s.__link_.clone()) });
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_
{
    #[offset(0)]
    #[byte_size(8)]
    header_: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    compare_: std_less_int_,
    #[offset(17)]
    #[byte_size(1)]
    allocator_: CxxAllocator<(Value<i32>, Value<i32>)>,
}
impl std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_int_ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); ( { __cpp2rust_copied_13 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(other.with(|__s| __s . header_ .clone()) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); field!(this, allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind((other ).clone()) , ) } ) ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn find_54 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__find_81_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__lower_bound_79_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_10 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_15 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_4: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));! ( ( { temporary!(__tmp_4 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_eq_35 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_4.as_pointer() ) , ) } ) ) } { 'for_body: { { temporary!(__tmp_5: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_5 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__new_75_struct_std_pair_const_int__int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).as_pointer() ) , ) } ) , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__int__, __base))) , value) ) , ) } ) ).const_cast() ) ;
} fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
left = ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ;
link = if left { link .with(|__s| __s . left .clone()) } else { link .with(|__s| __s . right .clone()) } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone())  }) { return parent ;
} previous = ( { __cpp2rust_tree_previous_30 ( (parent ).clone() , ) } ) ;
} return if ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( previous , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); let mut left : bool = ( ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( (parent ).clone() , ) } ) ).const_cast() ) , ) } ) ) ;
;
;
( { __cpp2rust_tree_insert_34 ( this .with(|__s| __s . header_ .clone()) , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::lower_bound_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) } ) ;
__return .write ( (Rc::new(RefCell::new(((position ).clone()))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); { return { temporary!(__tmp_6: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));((*((*temporary!(__tmp_6, ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_6.as_pointer() , node , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . header_ .clone()) , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) { ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . right .clone()) , ) } ) ;
let mut left : Ptr< std___cpp2rust_tree_link > = link .with(|__s| __s . left .clone()) ;
;
;
( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__int__, __base))) , ) } ) ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__new_75_const_struct_std_pair_const_int__int__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__int__, __base))) , value) ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( from .with(|__s| __s . red ) ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs = ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__copy ( LvalueRef::bind(this.clone()) , from .with(|__s| __s . right .clone()) , (link ).clone() , ) } ) ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = from .with(|__s| __s . left .clone()) ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if ( other.with(|__s| __s . size_ ) == 0_usize ) { ;
return ;
;
} let __rhs = ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__copy ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , this .with(|__s| __s . header_ .clone()) , ) } ) ;
field!(this .with(|__s| __s . header_ .clone()) , parent) .write( __rhs ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ) ;
} field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ) ;
} field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
} fn __new_75_const_struct_std_pair_const_int__int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<i32>, Value<i32>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > { let this = this.const_cast(); let args = args.const_cast(); return ( { __cpp2rust_new_node_6 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_struct_std_pair_const_int__int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<i32>, Value<i32>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_7 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __lower_bound_79_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} fn __find_81_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__lower_bound_79_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
;
;
return if ( ({ (bound ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( (bound ).clone() , ) } ) ).const_cast() ) , ) } ) ) { this .with(|__s| __s . header_ .clone()) } else { (bound ).clone() } ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
this .with(|__s| __s . header_ .clone()) .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
( { __cpp2rust_copy_allocator_21 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_17 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_19 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else { ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_
{
    #[offset(0)]
    #[byte_size(8)]
    header_: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    compare_: std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___,
    #[offset(17)]
    #[byte_size(1)]
    allocator_: CxxAllocator<(Value<Vec<i8>>, Value<i32>)>,
}
impl std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); ( { __cpp2rust_copied_14 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(other.with(|__s| __s . header_ .clone()) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); field!(this, allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__reset ( LvalueRef::bind((other ).clone()) , ) } ) ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_22 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_ { let this = this.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn find_55 ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_ { let this = this.const_cast(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__find_81_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<i8> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__lower_bound_79_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_11 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_16 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_7: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));! ( ( { temporary!(__tmp_7 = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::end_21 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_eq_37 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_7.as_pointer() ) , ) } ) ) } { 'for_body: { { temporary!(__tmp_8: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_8 = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__new_75_struct_std_pair_const_class_std_basic_string_char___int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).as_pointer() ) , ) } ) , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<Vec<i8> >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base))) , value) ) , ) } ) ).const_cast() ) ;
} fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
left = ( { std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ;
link = if left { link .with(|__s| __s . left .clone()) } else { link .with(|__s| __s . right .clone()) } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone())  }) { return parent ;
} previous = ( { __cpp2rust_tree_previous_30 ( (parent ).clone() , ) } ) ;
} return if ( { std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__key ( previous , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = this.as_pointer(); let mut left : bool = ( ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__key ( (parent ).clone() , ) } ) ).const_cast() ) , ) } ) ) ;
;
;
( { __cpp2rust_tree_insert_34 ( this .with(|__s| __s . header_ .clone()) , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ = ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::lower_bound_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) } ) ;
__return .write ( (Rc::new(RefCell::new(((position ).clone()))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = this.as_pointer(); { return { temporary!(__tmp_9: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));((*((*temporary!(__tmp_9, ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_9.as_pointer() , node , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . header_ .clone()) , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) { ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__destroy ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . right .clone()) , ) } ) ;
let mut left : Ptr< std___cpp2rust_tree_link > = link .with(|__s| __s . left .clone()) ;
;
;
( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base))) , ) } ) ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__new_75_const_struct_std_pair_const_class_std_basic_string_char___int__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base))) , value) ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( from .with(|__s| __s . red ) ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs = ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__copy ( LvalueRef::bind(this.clone()) , from .with(|__s| __s . right .clone()) , (link ).clone() , ) } ) ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = from .with(|__s| __s . left .clone()) ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if ( other.with(|__s| __s . size_ ) == 0_usize ) { ;
return ;
;
} let __rhs = ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__copy ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , this .with(|__s| __s . header_ .clone()) , ) } ) ;
field!(this .with(|__s| __s . header_ .clone()) , parent) .write( __rhs ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ) ;
} field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ) ;
} field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
} fn __new_75_const_struct_std_pair_const_class_std_basic_string_char___int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<Vec<i8>>, Value<i32>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > { let this = this.const_cast(); let args = args.const_cast(); return ( { __cpp2rust_new_node_8 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_struct_std_pair_const_class_std_basic_string_char___int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<Vec<i8>>, Value<i32>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_9 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __lower_bound_79_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( ( { std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} fn __find_81_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__lower_bound_79_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
;
;
return if ( ({ (bound ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__key ( (bound ).clone() , ) } ) ).const_cast() ) , ) } ) ) { this .with(|__s| __s . header_ .clone()) } else { (bound ).clone() } ;
} }
impl Destructible for std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
this .with(|__s| __s . header_ .clone()) .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
( { __cpp2rust_copy_allocator_22 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_18 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_20 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else { ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_int__int__value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_int_,
}
impl std_map_int__int__value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ , }
impl Upcast<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_> for std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ {  fn upcast(__p: Ptr< std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ > ) -> Ptr< std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___> for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ {  fn downcast(__p: Ptr< std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ > ) -> Ptr< std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___>(offset_of_field!(std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___, __base))) } }
impl std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ {
    pub fn constructor_1(this: Ptr<Self>) {
        std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::constructor_1(field_ptr!(this, __base)) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
    pub fn at_5(this: LvalueRef<Self>, key: LvalueRef<Const<i32>>) -> LvalueRef<i32> {
        let this = this.as_pointer();
        let key = key.const_cast();
        let position: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_> =
            Rc::new(RefCell::new(
                ({
                    std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::find_54 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , )
                }),
            ));
        if {
            temporary!(__tmp_10: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_10 = Rc::new(RefCell::new(
                        ({
                            std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind(field_ptr!(this , __base) ) , )
                        })
                    ))
                );
                operator_eq_35(
                    LvalueRef::bind(position.as_pointer()),
                    LvalueRef::bind(__tmp_10.as_pointer()),
                )
            })
        } {
            ({ throwing___throw_out_of_range_28(Ptr::<i8>::from_string_literal(b"map::at")) });
        }
        return LvalueRef::bind(
            (*({
                std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::operator_arrow(
                    LvalueRef::bind(position.as_pointer()),
                )
            })
            .upgrade()
            .deref())
            .1
            .as_pointer(),
        );
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<
            Const<std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___>,
        >,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_std_basic_string_char___int__value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___,
}
impl std_map_std_basic_string_char___int__value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ , }
impl Upcast<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_> for std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ {  fn upcast(__p: Ptr< std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ > ) -> Ptr< std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___> for std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ {  fn downcast(__p: Ptr< std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ > ) -> Ptr< std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___>(offset_of_field!(std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___, __base))) } }
impl std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { pub  fn constructor_1(this: Ptr<Self>, ) { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::constructor_1(field_ptr!(this, __base)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub fn at_6 ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> LvalueRef<Const<i32 >> { let this = this.const_cast(); let key = key.const_cast(); let position : Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::find_55 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) )) ;
;
;
if { temporary!(__tmp_11: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_11 = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::end_22 ( LvalueRef::bind(field_ptr!(this , __base) ) , ) } ) ))); operator_eq_36 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_11.as_pointer() ) , ) } ) } { ( { throwing___throw_out_of_range_28 ( Ptr::<i8 >::from_string_literal(b"map::at" ) , ) } ) ;
} return LvalueRef ::bind ( (( * ( { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_ :: operator_arrow ( LvalueRef::bind(position .as_pointer() ) , ) } ) .upgrade().deref() ) ).1 .as_pointer() ) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct std_bad_optional_access {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_exception,
}
impl std_bad_optional_access {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_optional_access>(c"St19bad_optional_access"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std_bad_optional_access>(offset_of_field!(
                std_bad_optional_access,
                __base
            ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_bad_optional_access>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std_bad_optional_access>(offset_of_field!(
                std_bad_optional_access,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std_bad_optional_access>(offset_of_field!(
                std_bad_optional_access,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_bad_optional_access::what(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<std_bad_optional_access>(offset_of_field!(
                    std_bad_optional_access,
                    __base
                )),
            ))
        },
    };
    pub fn what_virtual(this: LvalueRef<Const<std_bad_optional_access>>) -> Ptr<i8> {
        std_exception::what_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std_exception> for std_bad_optional_access {
    fn upcast(__p: Ptr<std_bad_optional_access>) -> Ptr<std_exception> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_bad_optional_access> for std_exception {
    fn downcast(__p: Ptr<std_exception>) -> Ptr<std_bad_optional_access> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_bad_optional_access>(offset_of_field!(
                std_bad_optional_access,
                __base
            ))
        })
    }
}
impl Polymorphic for std_bad_optional_access {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_bad_optional_access>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std_bad_optional_access {
    fn delete_virtual(__p: Ptr<std_bad_optional_access>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_bad_optional_access {
    fn destroy_virtual(this: LvalueRef<std_bad_optional_access>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_bad_optional_access {
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"bad optional access");
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_bad_optional_access>>) {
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_optional_access::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std_bad_optional_access>) {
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_optional_access::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_exception::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_optional_access::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_nullopt_t {}
impl std_nullopt_t {
    pub fn constructor_1(this: Ptr<Self>, mut _a0: i32) {}
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_optional_int_ {
    #[offset(0)]
    #[byte_size(8)]
    value_: Ptr<i32>,
}
impl std_optional_int_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn value_32(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = this.as_pointer();
        ({ std_optional_int_::check(LvalueRef::bind(this.clone())) });
        return LvalueRef::bind(this.with(|__s| __s.value_.clone()));
    }
    fn check(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        if (this.with(|__s| __s.value_.clone())).is_null() {
            ({ throwing___throw_bad_optional_access_38() });
        }
    }
}
impl Destructible for std_optional_int_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        this.with(|__s| __s.value_.clone()).delete();
    }
}
impl Default for std_optional_int_ {
    fn default() -> Self {
        {
            std_optional_int_ {
                value_: Ptr::<i32>::null(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_cpp2rust_optional_unusable {}
impl std_cpp2rust_optional_unusable {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct std_bad_variant_access {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_exception,
}
impl std_bad_variant_access {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_variant_access>(c"St18bad_variant_access"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std_bad_variant_access>(offset_of_field!(
                std_bad_variant_access,
                __base
            ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_bad_variant_access>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std_bad_variant_access>(offset_of_field!(
                std_bad_variant_access,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std_bad_variant_access>(offset_of_field!(
                std_bad_variant_access,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_bad_variant_access::what(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<std_bad_variant_access>(offset_of_field!(
                    std_bad_variant_access,
                    __base
                )),
            ))
        },
    };
    pub fn what_virtual(this: LvalueRef<Const<std_bad_variant_access>>) -> Ptr<i8> {
        std_exception::what_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std_exception> for std_bad_variant_access {
    fn upcast(__p: Ptr<std_bad_variant_access>) -> Ptr<std_exception> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_bad_variant_access> for std_exception {
    fn downcast(__p: Ptr<std_exception>) -> Ptr<std_bad_variant_access> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_bad_variant_access>(offset_of_field!(
                std_bad_variant_access,
                __base
            ))
        })
    }
}
impl Polymorphic for std_bad_variant_access {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_bad_variant_access>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std_bad_variant_access {
    fn delete_virtual(__p: Ptr<std_bad_variant_access>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_bad_variant_access {
    fn destroy_virtual(this: LvalueRef<std_bad_variant_access>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_bad_variant_access {
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"std::get: wrong index for variant");
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_bad_variant_access>>) {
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_variant_access::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std_bad_variant_access>) {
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_variant_access::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_exception::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_variant_access::__VTABLE_0));
    }
}
libcc2rs::shared_static!(
    pub static variant_npos_39: Value<usize> = Rc::new(RefCell::new((-1_i32 as usize)));
);
impl std_variant_int__char_ {
    pub fn constructor_1_1(this: Ptr<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        field!(this, __all).write(<std___cpp2rust_alternatives_0__int__char_>::default());
        field!(this, index_).write(0_usize);
        ({ __cpp2rust_alternative_40(LvalueRef::bind(field_ptr!(this, __all))) })
            .as_pointer()
            .write(Ptr::alloc(0_i32));
    }
}
libcc2rs::shared_static!(
    static __copies_41: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
libcc2rs::shared_static!(
    static __moves_44: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
libcc2rs::shared_static!(
    static __copy_assigns_47: Value<bool> = Rc::new(RefCell::new((true) && ((true) && (true))));
);
libcc2rs::shared_static!(
    static __move_assigns_50: Value<bool> = Rc::new(RefCell::new((true) && ((true) && (true))));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std_variant_int__char_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __all: std___cpp2rust_alternatives_0__int__char_,
    #[offset(16)]
    index_: usize,
}
impl std_variant_int__char_ {
    pub fn index(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return this.with(|__s| __s.index_);
    }
    fn __destroy_20_0(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            if (this.with(|__s| __s.index_) == (0_u64 as usize)) {
                field!(this, index_).write((18446744073709551615 as usize));
                (({ __cpp2rust_alternative_40(LvalueRef::bind(field_ptr!(this, __all))) })
                    .as_pointer()
                    .read())
                .delete();
                ({ __cpp2rust_alternative_40(LvalueRef::bind(field_ptr!(this, __all))) })
                    .as_pointer()
                    .write(Ptr::<i32>::null());
            } else {
                ({ std_variant_int__char_::__destroy_20_1(LvalueRef::bind(this.clone())) });
            }
        }
    }
    fn __destroy_20_1(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            if (this.with(|__s| __s.index_) == (1_u64 as usize)) {
                field!(this, index_).write((18446744073709551615 as usize));
                (({
                    __cpp2rust_alternative_53(LvalueRef::bind(field_ptr!(
                        field_ptr!(this, __all),
                        __base
                    )))
                })
                .as_pointer()
                .read())
                .delete();
                ({
                    __cpp2rust_alternative_53(LvalueRef::bind(field_ptr!(
                        field_ptr!(this, __all),
                        __base
                    )))
                })
                .as_pointer()
                .write(Ptr::<i8>::null());
            } else {
                ({ std_variant_int__char_::__destroy_20_2(LvalueRef::bind(this.clone())) });
            }
        }
    }
    fn __destroy_20_2(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {}
    }
}
impl Destructible for std_variant_int__char_ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        ({ std_variant_int__char_::__destroy_20_0(LvalueRef::bind(this.clone())) });
    }
}
pub fn __cpp2rust_index_among_54() -> usize {
    {
        return (1_usize).wrapping_add((({ __cpp2rust_index_among_55() }) as usize));
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_index_among_55() -> usize {
    {
        return 0_usize;
    }
    panic!("ub: non-void function does not return a value")
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(16)]
pub struct std___cpp2rust_alternatives_0__int__char_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_alternatives_1__char_,
    #[offset(8)]
    #[byte_size(8)]
    pub value: Ptr<i32>,
}
impl Upcast<std___cpp2rust_alternatives_1__char_> for std___cpp2rust_alternatives_0__int__char_ {
    fn upcast(
        __p: Ptr<std___cpp2rust_alternatives_0__int__char_>,
    ) -> Ptr<std___cpp2rust_alternatives_1__char_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_alternatives_0__int__char_> for std___cpp2rust_alternatives_1__char_ {
    fn downcast(
        __p: Ptr<std___cpp2rust_alternatives_1__char_>,
    ) -> Ptr<std___cpp2rust_alternatives_0__int__char_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_alternatives_0__int__char_>(offset_of_field!(
                std___cpp2rust_alternatives_0__int__char_,
                __base
            ))
        })
    }
}
impl Upcast<std___cpp2rust_alternatives_2_> for std___cpp2rust_alternatives_0__int__char_ {
    fn upcast(
        __p: Ptr<std___cpp2rust_alternatives_0__int__char_>,
    ) -> Ptr<std___cpp2rust_alternatives_2_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std___cpp2rust_alternatives_0__int__char_> for std___cpp2rust_alternatives_2_ {
    fn downcast(
        __p: Ptr<std___cpp2rust_alternatives_2_>,
    ) -> Ptr<std___cpp2rust_alternatives_0__int__char_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_alternatives_1__char_>(offset_of_field!(
                std___cpp2rust_alternatives_1__char_,
                __base
            ))
            .derived_ptr::<std___cpp2rust_alternatives_0__int__char_>(offset_of_field!(
                std___cpp2rust_alternatives_0__int__char_,
                __base
            ))
        })
    }
}
impl std___cpp2rust_alternatives_0__int__char_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_alternatives_0__int__char_ {
    fn default() -> Self {
        {
            std___cpp2rust_alternatives_0__int__char_ {
                __base: <std___cpp2rust_alternatives_1__char_>::default(),
                value: Ptr::<i32>::null(),
            }
        }
    }
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct std___cpp2rust_alternatives_1__char_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_alternatives_2_,
    #[offset(0)]
    #[byte_size(8)]
    pub value: Ptr<i8>,
}
impl Upcast<std___cpp2rust_alternatives_2_> for std___cpp2rust_alternatives_1__char_ {
    fn upcast(
        __p: Ptr<std___cpp2rust_alternatives_1__char_>,
    ) -> Ptr<std___cpp2rust_alternatives_2_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_alternatives_1__char_> for std___cpp2rust_alternatives_2_ {
    fn downcast(
        __p: Ptr<std___cpp2rust_alternatives_2_>,
    ) -> Ptr<std___cpp2rust_alternatives_1__char_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_alternatives_1__char_>(offset_of_field!(
                std___cpp2rust_alternatives_1__char_,
                __base
            ))
        })
    }
}
impl std___cpp2rust_alternatives_1__char_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_alternatives_1__char_ {
    fn default() -> Self {
        {
            std___cpp2rust_alternatives_1__char_ {
                __base: <std___cpp2rust_alternatives_2_>::default(),
                value: Ptr::<i8>::null(),
            }
        }
    }
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(1)]
pub struct std___cpp2rust_alternatives_2_ {}
impl std___cpp2rust_alternatives_2_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_alternatives_2_ {
    fn default() -> Self {
        { std___cpp2rust_alternatives_2_ {} }
    }
}
pub fn __cpp2rust_alternative_40(
    all: LvalueRef<std___cpp2rust_alternatives_0__int__char_>,
) -> LvalueRef<Ptr<i32>> {
    let all = all.as_pointer();
    return LvalueRef::bind(field_ptr!(all, value));
}
pub fn __cpp2rust_alternative_53(
    all: LvalueRef<std___cpp2rust_alternatives_1__char_>,
) -> LvalueRef<Ptr<i8>> {
    let all = all.as_pointer();
    return LvalueRef::bind(field_ptr!(all, value));
}
impl std_variant_int__char_ {}
pub fn get_56(v: LvalueRef<std_variant_int__char_>) -> LvalueRef<i8> {
    let v = v.as_pointer();
    if (({ std_variant_int__char_::index(LvalueRef::bind((v).clone())) }) != (1_u64 as usize)) {
        ({ throwing___throw_bad_variant_access_57() });
    }
    return LvalueRef::bind(
        (({
            __cpp2rust_alternative_53(LvalueRef::bind(field_ptr!(field_ptr!(v, __all), __base)))
        })
        .as_pointer()
        .read()),
    );
}
pub fn get_58(v: LvalueRef<std_variant_int__char_>) -> LvalueRef<i8> {
    let v = v.as_pointer();
    return LvalueRef::bind(({ get_56(LvalueRef::bind((v).clone())) }).as_pointer());
}
pub fn expect_59(mut n: Ptr<i8>, f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["St12out_of_range", "St9exception"], || {
        ({ (*f.borrow()).call() });
        printf!(b"%s: none\n", (n).clone());
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_out_of_range>>("St12out_of_range") {
                printf!(b"%s: ok\n", (n).clone());
            } else if let Some(__thrown) = __caught.get::<Ptr<std_exception>>("St9exception") {
                printf!(b"%s: other\n", (n).clone());
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn expect_60(mut n: Ptr<i8>, f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["St12out_of_range", "St9exception"], || {
        ({ (*f.borrow()).call() });
        printf!(b"%s: none\n", (n).clone());
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_out_of_range>>("St12out_of_range") {
                printf!(b"%s: ok\n", (n).clone());
            } else if let Some(__thrown) = __caught.get::<Ptr<std_exception>>("St9exception") {
                printf!(b"%s: other\n", (n).clone());
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn expect_61(mut n: Ptr<i8>, f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["St12out_of_range", "St9exception"], || {
        ({ (*f.borrow()).call() });
        printf!(b"%s: none\n", (n).clone());
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_out_of_range>>("St12out_of_range") {
                printf!(b"%s: ok\n", (n).clone());
            } else if let Some(__thrown) = __caught.get::<Ptr<std_exception>>("St9exception") {
                printf!(b"%s: other\n", (n).clone());
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn expect_62(mut n: Ptr<i8>, f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["St12out_of_range", "St9exception"], || {
        ({ (*f.borrow()).call() });
        printf!(b"%s: none\n", (n).clone());
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_out_of_range>>("St12out_of_range") {
                printf!(b"%s: ok\n", (n).clone());
            } else if let Some(__thrown) = __caught.get::<Ptr<std_exception>>("St9exception") {
                printf!(b"%s: other\n", (n).clone());
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn expect_63(mut n: Ptr<i8>, f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["St12out_of_range", "St9exception"], || {
        ({ (*f.borrow()).call() });
        printf!(b"%s: none\n", (n).clone());
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_out_of_range>>("St12out_of_range") {
                printf!(b"%s: ok\n", (n).clone());
            } else if let Some(__thrown) = __caught.get::<Ptr<std_exception>>("St9exception") {
                printf!(b"%s: other\n", (n).clone());
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn expect_64(mut n: Ptr<i8>, f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["St12out_of_range", "St9exception"], || {
        ({ (*f.borrow()).call() });
        printf!(b"%s: none\n", (n).clone());
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_out_of_range>>("St12out_of_range") {
                printf!(b"%s: ok\n", (n).clone());
            } else if let Some(__thrown) = __caught.get::<Ptr<std_exception>>("St9exception") {
                printf!(b"%s: other\n", (n).clone());
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn expect_65(mut n: Ptr<i8>, f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["St12out_of_range", "St9exception"], || {
        ({ (*f.borrow()).call() });
        printf!(b"%s: none\n", (n).clone());
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_out_of_range>>("St12out_of_range") {
                printf!(b"%s: ok\n", (n).clone());
            } else if let Some(__thrown) = __caught.get::<Ptr<std_exception>>("St9exception") {
                printf!(b"%s: other\n", (n).clone());
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn expect_66(mut n: Ptr<i8>, f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["St12out_of_range", "St9exception"], || {
        ({ (*f.borrow()).call() });
        printf!(b"%s: none\n", (n).clone());
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_out_of_range>>("St12out_of_range") {
                printf!(b"%s: ok\n", (n).clone());
            } else if let Some(__thrown) = __caught.get::<Ptr<std_exception>>("St9exception") {
                printf!(b"%s: other\n", (n).clone());
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn expect_67(mut n: Ptr<i8>, f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["St12out_of_range", "St9exception"], || {
        ({ (*f.borrow()).call() });
        printf!(b"%s: none\n", (n).clone());
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_out_of_range>>("St12out_of_range") {
                printf!(b"%s: ok\n", (n).clone());
            } else if let Some(__thrown) = __caught.get::<Ptr<std_exception>>("St9exception") {
                printf!(b"%s: other\n", (n).clone());
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn expect_68(mut n: Ptr<i8>, f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["St12out_of_range", "St9exception"], || {
        ({ (*f.borrow()).call() });
        printf!(b"%s: none\n", (n).clone());
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_out_of_range>>("St12out_of_range") {
                printf!(b"%s: ok\n", (n).clone());
            } else if let Some(__thrown) = __caught.get::<Ptr<std_exception>>("St9exception") {
                printf!(b"%s: other\n", (n).clone());
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn expect_69(mut n: Ptr<i8>, f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["St12out_of_range", "St9exception"], || {
        ({ (*f.borrow()).call() });
        printf!(b"%s: none\n", (n).clone());
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_out_of_range>>("St12out_of_range") {
                printf!(b"%s: ok\n", (n).clone());
            } else if let Some(__thrown) = __caught.get::<Ptr<std_exception>>("St9exception") {
                printf!(b"%s: other\n", (n).clone());
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn expect_70(mut n: Ptr<i8>, f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["St16invalid_argument", "St9exception"], || {
        ({ (*f.borrow()).call() });
        printf!(b"%s: none\n", (n).clone());
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) =
                __caught.get::<Ptr<std_invalid_argument>>("St16invalid_argument")
            {
                printf!(b"%s: ok\n", (n).clone());
            } else if let Some(__thrown) = __caught.get::<Ptr<std_exception>>("St9exception") {
                printf!(b"%s: other\n", (n).clone());
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn expect_71(mut n: Ptr<i8>, f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["St12out_of_range", "St9exception"], || {
        ({ (*f.borrow()).call() });
        printf!(b"%s: none\n", (n).clone());
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_out_of_range>>("St12out_of_range") {
                printf!(b"%s: ok\n", (n).clone());
            } else if let Some(__thrown) = __caught.get::<Ptr<std_exception>>("St9exception") {
                printf!(b"%s: other\n", (n).clone());
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn expect_72(mut n: Ptr<i8>, f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["St16invalid_argument", "St9exception"], || {
        ({ (*f.borrow()).call() });
        printf!(b"%s: none\n", (n).clone());
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) =
                __caught.get::<Ptr<std_invalid_argument>>("St16invalid_argument")
            {
                printf!(b"%s: ok\n", (n).clone());
            } else if let Some(__thrown) = __caught.get::<Ptr<std_exception>>("St9exception") {
                printf!(b"%s: other\n", (n).clone());
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn expect_73(mut n: Ptr<i8>, f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["St16invalid_argument", "St9exception"], || {
        ({ (*f.borrow()).call() });
        printf!(b"%s: none\n", (n).clone());
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) =
                __caught.get::<Ptr<std_invalid_argument>>("St16invalid_argument")
            {
                printf!(b"%s: ok\n", (n).clone());
            } else if let Some(__thrown) = __caught.get::<Ptr<std_exception>>("St9exception") {
                printf!(b"%s: other\n", (n).clone());
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn expect_74(mut n: Ptr<i8>, f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["St12out_of_range", "St9exception"], || {
        ({ (*f.borrow()).call() });
        printf!(b"%s: none\n", (n).clone());
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_out_of_range>>("St12out_of_range") {
                printf!(b"%s: ok\n", (n).clone());
            } else if let Some(__thrown) = __caught.get::<Ptr<std_exception>>("St9exception") {
                printf!(b"%s: other\n", (n).clone());
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn expect_75(mut n: Ptr<i8>, f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["St19bad_optional_access", "St9exception"], || {
        ({ (*f.borrow()).call() });
        printf!(b"%s: none\n", (n).clone());
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) =
                __caught.get::<Ptr<std_bad_optional_access>>("St19bad_optional_access")
            {
                printf!(b"%s: ok\n", (n).clone());
            } else if let Some(__thrown) = __caught.get::<Ptr<std_exception>>("St9exception") {
                printf!(b"%s: other\n", (n).clone());
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn expect_76(mut n: Ptr<i8>, f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["St18bad_variant_access", "St9exception"], || {
        ({ (*f.borrow()).call() });
        printf!(b"%s: none\n", (n).clone());
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) =
                __caught.get::<Ptr<std_bad_variant_access>>("St18bad_variant_access")
            {
                printf!(b"%s: ok\n", (n).clone());
            } else if let Some(__thrown) = __caught.get::<Ptr<std_exception>>("St9exception") {
                printf!(b"%s: other\n", (n).clone());
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn expect_77(mut n: Ptr<i8>, f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["St12bad_any_cast", "St9exception"], || {
        ({ (*f.borrow()).call() });
        printf!(b"%s: none\n", (n).clone());
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_bad_any_cast>>("St12bad_any_cast") {
                printf!(b"%s: ok\n", (n).clone());
            } else if let Some(__thrown) = __caught.get::<Ptr<std_exception>>("St9exception") {
                printf!(b"%s: other\n", (n).clone());
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn expect_78(mut n: Ptr<i8>, f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["St17bad_function_call", "St9exception"], || {
        ({ (*f.borrow()).call() });
        printf!(b"%s: none\n", (n).clone());
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) =
                __caught.get::<Ptr<std_bad_function_call>>("St17bad_function_call")
            {
                printf!(b"%s: ok\n", (n).clone());
            } else if let Some(__thrown) = __caught.get::<Ptr<std_exception>>("St9exception") {
                printf!(b"%s: other\n", (n).clone());
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn expect_79(mut n: Ptr<i8>, f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["St8bad_cast", "St9exception"], || {
        ({ (*f.borrow()).call() });
        printf!(b"%s: none\n", (n).clone());
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_bad_cast>>("St8bad_cast") {
                printf!(b"%s: ok\n", (n).clone());
            } else if let Some(__thrown) = __caught.get::<Ptr<std_exception>>("St9exception") {
                printf!(b"%s: other\n", (n).clone());
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn expect_80(mut n: Ptr<i8>, f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["St12length_error", "St9exception"], || {
        ({ (*f.borrow()).call() });
        printf!(b"%s: none\n", (n).clone());
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_length_error>>("St12length_error") {
                printf!(b"%s: ok\n", (n).clone());
            } else if let Some(__thrown) = __caught.get::<Ptr<std_exception>>("St9exception") {
                printf!(b"%s: other\n", (n).clone());
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn expect_81(mut n: Ptr<i8>, f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["St9bad_alloc", "St9exception"], || {
        ({ (*f.borrow()).call() });
        printf!(b"%s: none\n", (n).clone());
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_bad_alloc>>("St9bad_alloc") {
                printf!(b"%s: ok\n", (n).clone());
            } else if let Some(__thrown) = __caught.get::<Ptr<std_exception>>("St9exception") {
                printf!(b"%s: other\n", (n).clone());
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct B {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<B_VTable>,
}
pub struct B_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<B>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<B>),
    pub __destroy: fn(Ptr<B>),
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
    };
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
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<B>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&B::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&B::__VTABLE_0));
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
#[byte_size(8)]
pub struct D {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: B,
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
    };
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
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<D>>) {
        let _a0 = _a0.const_cast();
        B::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&D::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<D>) {
        let _a0 = _a0.as_pointer();
        B::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&D::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        B::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&D::__VTABLE_0));
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(v, (CxxVector<i32>), |v| CxxVector::construct(
        (v.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([1,])))).decay()),
            1
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    let s: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"ab")).to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_s = DestroyGuard::new(&s);
    object!(
        m,
        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::constructor_1()
    );
    object!(cm, std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___::constructor_1());
    let a: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[i32]>::from(std::array::from_fn::<
        _,
        2,
        _,
    >(|_| 0_i32))));
    object!(um, std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___::constructor_1());
    ({
        expect_59(
            Ptr::<i8>::from_string_literal(b"vector::at"),
            lambda!(
                {
                    let v: Ptr<CxxVector<i32>> = v.as_pointer();
                },
                || {
                    ({ throwing_vector_at_82(LvalueRef::bind((v).clone()), 3_usize) })
                        .as_pointer()
                        .write(1);
                }
            ),
        )
    });
    ({
        expect_60(
            Ptr::<i8>::from_string_literal(b"string::at"),
            lambda!(
                {
                    let s: Ptr<Vec<i8>> = s.as_pointer();
                },
                || {
                    ({ throwing_basic_string_at_83(LvalueRef::bind((s).clone()), 3_usize) })
                        .as_pointer()
                        .write(('c' as i8));
                }
            ),
        )
    });
    ({
        expect_61(
            Ptr::<i8>::from_string_literal(b"map::at"),
            lambda!(
                {
                    let m: Ptr<
                        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___,
                    > = m.as_pointer();
                },
                || {
                    {
                        temporary!(__tmp_12: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        (( { temporary!(__tmp_12 = Rc::new(RefCell::new(3 ))); std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::at_5 ( LvalueRef::bind((m ).clone()) , LvalueRef ::bind ( __tmp_12.as_pointer() ) , ) } ) ).as_pointer() .write( 1 )
                    };
                }
            ),
        )
    });
    ({
        expect_62(
            Ptr::<i8>::from_string_literal(b"const map::at"),
            lambda!(
                {
                    let cm : Ptr< std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ > = cm .as_pointer() ;
                },
                || {
                    {
                        temporary!(__tmp_13: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        printf!( b"%d\n" , ((( { temporary!(__tmp_13 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"x" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))); std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___::at_6 ( LvalueRef::bind((cm ).clone()) , LvalueRef ::bind ( __tmp_13.as_pointer() ) , ) } ) ).const_cast().read()) )
                    };
                }
            ),
        )
    });
    ({
        expect_63(
            Ptr::<i8>::from_string_literal(b"umap::at"),
            lambda!(
                {
                    let um : Ptr< std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ > = um .as_pointer() ;
                },
                || {
                    {
                        temporary!(__tmp_14: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        ({
                            temporary!(__tmp_14 = Rc::new(RefCell::new(3)));
                            std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___::at_4 ( LvalueRef::bind((um ).clone()) , LvalueRef ::bind ( __tmp_14.as_pointer() ) , )
                        })
                    };
                }
            ),
        )
    });
    ({
        expect_64(
            Ptr::<i8>::from_string_literal(b"array::at"),
            lambda!(
                {
                    let a: Ptr<Box<[i32]>> = a.as_pointer();
                },
                || {
                    ({ array_at_84(LvalueRef::bind((a).clone()), 5_usize) })
                        .as_pointer()
                        .write(1);
                }
            ),
        )
    });
    ({
        expect_65(
            Ptr::<i8>::from_string_literal(b"substr"),
            lambda!(
                {
                    let s: Ptr<Vec<i8>> = s.as_pointer();
                },
                || {
                    {
                        temporary!(__tmp_15: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        {
                            temporary!(
                                __tmp_15,
                                ({
                                    throwing_basic_string_substr_85(
                                        __tmp_15.as_pointer(),
                                        LvalueRef::bind((s).clone()),
                                        4_usize,
                                        usize::MAX,
                                    )
                                })
                            );
                        }
                    };
                }
            ),
        )
    });
    ({
        expect_66(
            Ptr::<i8>::from_string_literal(b"string::erase"),
            lambda!(
                {
                    let s: Ptr<Vec<i8>> = s.as_pointer();
                },
                || {
                    ({
                        throwing_basic_string_erase_86(
                            LvalueRef::bind((s).clone()),
                            9_usize,
                            usize::MAX,
                        )
                    });
                }
            ),
        )
    });
    ({
        expect_67(
            Ptr::<i8>::from_string_literal(b"string::insert"),
            lambda!(
                {
                    let s: Ptr<Vec<i8>> = s.as_pointer();
                },
                || {
                    ({
                        throwing_basic_string_insert_87(
                            LvalueRef::bind((s).clone()),
                            9_usize,
                            Ptr::<i8>::from_string_literal(b"x"),
                        )
                    });
                }
            ),
        )
    });
    ({
        expect_68(
            Ptr::<i8>::from_string_literal(b"string::replace"),
            lambda!(
                {
                    let s: Ptr<Vec<i8>> = s.as_pointer();
                },
                || {
                    ({
                        throwing_basic_string_replace_88(
                            LvalueRef::bind((s).clone()),
                            9_usize,
                            1_usize,
                            Ptr::<i8>::from_string_literal(b"x"),
                        )
                    });
                }
            ),
        )
    });
    ({
        expect_69(
            Ptr::<i8>::from_string_literal(b"string::compare"),
            lambda!(
                {
                    let s: Ptr<Vec<i8>> = s.as_pointer();
                },
                || {
                    ({
                        throwing_basic_string_compare_89(
                            LvalueRef::bind((s).clone()),
                            9_usize,
                            1_usize,
                            Ptr::<i8>::from_string_literal(b"x"),
                        )
                    });
                }
            ),
        )
    });
    ({
        expect_70(
            Ptr::<i8>::from_string_literal(b"stoi"),
            FnPtr::<fn()>::new(|| {
                {
                    temporary!(__tmp_16: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    ({
                        temporary!(
                            __tmp_16 = Rc::new(RefCell::new({
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"zz")).to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            }))
                        );
                        stoi_90(
                            LvalueRef::bind(__tmp_16.as_pointer()),
                            Ptr::<usize>::null(),
                            10,
                        )
                    })
                };
            }),
        )
    });
    ({
        expect_71(
            Ptr::<i8>::from_string_literal(b"stoi range"),
            FnPtr::<fn()>::new(|| {
                {
                    temporary!(__tmp_17: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    ({
                        temporary!(
                            __tmp_17 = Rc::new(RefCell::new({
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"99999999999")).to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            }))
                        );
                        stoi_90(
                            LvalueRef::bind(__tmp_17.as_pointer()),
                            Ptr::<usize>::null(),
                            10,
                        )
                    })
                };
            }),
        )
    });
    ({
        expect_72(
            Ptr::<i8>::from_string_literal(b"stod"),
            FnPtr::<fn()>::new(|| {
                {
                    temporary!(__tmp_18: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    ({
                        temporary!(
                            __tmp_18 = Rc::new(RefCell::new({
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"zz")).to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            }))
                        );
                        stod_91(LvalueRef::bind(__tmp_18.as_pointer()), Ptr::<usize>::null())
                    })
                };
            }),
        )
    });
    ({
        expect_73(
            Ptr::<i8>::from_string_literal(b"stoul"),
            FnPtr::<fn()>::new(|| {
                {
                    temporary!(__tmp_19: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    ({
                        temporary!(
                            __tmp_19 = Rc::new(RefCell::new({
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"")).to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            }))
                        );
                        stoul_92(
                            LvalueRef::bind(__tmp_19.as_pointer()),
                            Ptr::<usize>::null(),
                            10,
                        )
                    })
                };
            }),
        )
    });
    ({
        expect_74(
            Ptr::<i8>::from_string_literal(b"stoull"),
            FnPtr::<fn()>::new(|| {
                {
                    temporary!(__tmp_20: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    ({
                        temporary!(
                            __tmp_20 = Rc::new(RefCell::new({
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"99999999999999999999999"))
                                        .to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            }))
                        );
                        stoull_93(
                            LvalueRef::bind(__tmp_20.as_pointer()),
                            Ptr::<usize>::null(),
                            10,
                        )
                    })
                };
            }),
        )
    });
    ({
        expect_75(
            Ptr::<i8>::from_string_literal(b"optional"),
            FnPtr::<fn()>::new(|| {
                let o: Value<std_optional_int_> =
                    Rc::new(RefCell::new(<std_optional_int_>::default()));
                let _dtor_o = DestroyGuard::new(&o);
                ({ std_optional_int_::value_32(LvalueRef::bind(o.as_pointer())) });
            }),
        )
    });
    ({
        expect_76(
            Ptr::<i8>::from_string_literal(b"variant"),
            FnPtr::<fn()>::new(|| {
                object!(x, std_variant_int__char_::constructor_1_1());
                ({ get_58(LvalueRef::bind(x.as_pointer())) });
            }),
        )
    });
    ({
        expect_77(
            Ptr::<i8>::from_string_literal(b"any"),
            FnPtr::<fn()>::new(|| {
                object!(x, (std_any), |x| {
                    temporary!(__tmp_21: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    std_any::constructor_4_1(
                        x.clone(),
                        RvalueRef::bind(temporary!(__tmp_21 = Rc::new(RefCell::new(3)))),
                    )
                });
                ({ any_cast_2(LvalueRef::bind(x.as_pointer())) });
            }),
        )
    });
    ({
        expect_78(
            Ptr::<i8>::from_string_literal(b"function"),
            FnPtr::<fn()>::new(|| {
                let f: Value<std_function_void____> =
                    Rc::new(RefCell::new(<std_function_void____>::default()));
                let _dtor_f = DestroyGuard::new(&f);
                std_function_void____::operator_call(LvalueRef::bind(f.as_pointer()));
            }),
        )
    });
    ({
        expect_79(
            Ptr::<i8>::from_string_literal(b"dynamic_cast"),
            FnPtr::<fn()>::new(|| {
                object!(b, B::constructor_1());
                let r: Ptr<B> = b.as_pointer();
                ({ dynamic_cast_or_throw_94(LvalueRef::bind((r).clone())) });
            }),
        )
    });
    ({
        expect_80(
            Ptr::<i8>::from_string_literal(b"reserve"),
            lambda!(
                {
                    let v: Ptr<CxxVector<i32>> = v.as_pointer();
                },
                || {
                    ({
                        throwing_vector_reserve_95(LvalueRef::bind((v).clone()), {
                            ((*v.upgrade().deref()).max_size() as usize).wrapping_add(1_usize)
                        })
                    });
                }
            ),
        )
    });
    ({
        expect_81(
            Ptr::<i8>::from_string_literal(b"bad_alloc"),
            FnPtr::<fn()>::new(|| {
                ::libcc2rs::throw(
                    {
                        let __p = Ptr::alloc(<std_bad_alloc as ZeroInitialization>::zero_init());
                        std_bad_alloc::constructor_1(__p.clone());
                        __p
                    },
                    "std::bad_alloc",
                    [
                        ("St9bad_alloc", |__p| Box::new(__p)),
                        ("St9exception", |__p| {
                            Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                        }),
                    ],
                );
            }),
        )
    });
    {
        temporary!(__tmp_22: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d %d\n",
            ({
                temporary!(
                    __tmp_22 = Rc::new(RefCell::new({
                        let mut __bytes = (Ptr::<i8>::from_string_literal(b"12")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                );
                stoi_90(
                    LvalueRef::bind(__tmp_22.as_pointer()),
                    Ptr::<usize>::null(),
                    10,
                )
            }),
            (({ throwing_vector_at_82(LvalueRef::bind(v.as_pointer()), 0_usize,) })
                .as_pointer()
                .read())
        )
    };
    match ::libcc2rs::catch::<()>(&["St9exception"], || {
        ({ throwing_vector_at_82(LvalueRef::bind(v.as_pointer()), 7_usize) });
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_exception>>("St9exception") {
                let e: Ptr<std_exception> = (__thrown).clone();
                printf!(
                    b"%s\n",
                    ({ std_exception::what_virtual(LvalueRef::bind((e).clone()),) })
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["St9exception"], || {
        {
            temporary!(__tmp_23: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_23 = Rc::new(RefCell::new({
                        let mut __bytes = (Ptr::<i8>::from_string_literal(b"q")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                );
                stoi_90(
                    LvalueRef::bind(__tmp_23.as_pointer()),
                    Ptr::<usize>::null(),
                    10,
                )
            })
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_exception>>("St9exception") {
                let e: Ptr<std_exception> = (__thrown).clone();
                printf!(
                    b"%s\n",
                    ({ std_exception::what_virtual(LvalueRef::bind((e).clone()),) })
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    0
}
pub fn array_at_84(self_: LvalueRef<Box<[i32]>>, mut n: usize) -> LvalueRef<i32> {
    let self_ = self_.as_pointer();
    if (n >= (2_u64 as usize)) {
        ({ throwing___throw_out_of_range_28(Ptr::<i8>::from_string_literal(b"array::at")) });
    }
    return LvalueRef::bind(self_.decay().offset(n));
}
pub fn type_info_of_0(mut name: Ptr<i8>) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        ({ throwing___throw_bad_typeid_98() });
    }
    {
        let mut node: Ptr<Node_96> = (*first_97.with(Value::clone).borrow()).clone();
        'loop_: while !((node).is_null()) {
            'for_body: {
                if ({
                    let mut __it1 =
                        ({ std_type_info::name(LvalueRef::bind(field_ptr!(node, info))) })
                            .to_c_string_iterator();
                    let mut __it2 = (name).to_c_string_iterator();
                    loop {
                        let __c1 = __it1.next();
                        let __c2 = __it2.next();
                        if __c1 != __c2 {
                            break (__c1.unwrap_or(0) as u8 as i32)
                                - (__c2.unwrap_or(0) as u8 as i32);
                        }
                        if __c1.is_none() {
                            break 0;
                        }
                    }
                } == 0)
                {
                    return LvalueRef::bind(field_ptr!(node, info));
                }
            }
            node = node.with(|__s| __s.next.clone());
        }
    }
    let __rhs = {
        let __p = Ptr::alloc(<Node_96 as ZeroInitialization>::zero_init());
        {
            std_type_info::constructor_1(field_ptr!(__p.clone(), info), (name).clone());
            (field_ptr!(__p.clone(), next)).write((*first_97.with(Value::clone).borrow()).clone());
        };
        __p
    };
    first_97.with(|rc| *rc.borrow_mut() = __rhs);
    return LvalueRef::bind(field_ptr!((*first_97.with(Value::clone).borrow()), info));
}
pub fn dynamic_cast_or_throw_94(object: LvalueRef<B>) -> LvalueRef<D> {
    let object = object.as_pointer();
    {
        let mut p: Ptr<D> = {
            let __p = (object).clone();
            if __p.is_null() {
                Ptr::<D>::null()
            } else {
                let __p = __p.clone();
                let __f = __p.with(|__s| __s.__vptr).get().__cast;
                __f(__p.clone(), ::std::any::TypeId::of::<D>())
                    .map_or(Ptr::<D>::null(), |__r| *__r.downcast().unwrap())
            }
        };
        if !(p).is_null() {
            return LvalueRef::bind(p);
        }
    }
    ({ throwing___throw_bad_cast_99() });
    panic!("ub: non-void function does not return a value")
}
pub fn throwing___throw_invalid_argument_100(mut what: Ptr<i8>) {
    ::libcc2rs::throw(
        {
            let __p = Ptr::alloc(<std_invalid_argument as ZeroInitialization>::zero_init());
            std_invalid_argument::constructor_2(__p.clone(), (what).clone());
            __p
        },
        "std::invalid_argument",
        [
            ("St16invalid_argument", |__p| Box::new(__p)),
            ("St11logic_error", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
            }),
            ("St9exception", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)))
            }),
        ],
    );
}
pub fn throwing___throw_length_error_101(mut what: Ptr<i8>) {
    ::libcc2rs::throw(
        {
            let __p = Ptr::alloc(<std_length_error as ZeroInitialization>::zero_init());
            std_length_error::constructor_2(__p.clone(), (what).clone());
            __p
        },
        "std::length_error",
        [
            ("St12length_error", |__p| Box::new(__p)),
            ("St11logic_error", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
            }),
            ("St9exception", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)))
            }),
        ],
    );
}
pub fn throwing___throw_out_of_range_28(mut what: Ptr<i8>) {
    ::libcc2rs::throw(
        {
            let __p = Ptr::alloc(<std_out_of_range as ZeroInitialization>::zero_init());
            std_out_of_range::constructor_2(__p.clone(), (what).clone());
            __p
        },
        "std::out_of_range",
        [
            ("St12out_of_range", |__p| Box::new(__p)),
            ("St11logic_error", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
            }),
            ("St9exception", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)))
            }),
        ],
    );
}
pub fn throwing___throw_bad_cast_99() {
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
pub fn throwing___throw_bad_typeid_98() {
    ::libcc2rs::throw(
        {
            let __p = Ptr::alloc(<std_bad_typeid as ZeroInitialization>::zero_init());
            std_bad_typeid::constructor_1(__p.clone());
            __p
        },
        "std::bad_typeid",
        [
            ("St10bad_typeid", |__p| Box::new(__p)),
            ("St9exception", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
            }),
        ],
    );
}
pub fn throwing___throw_bad_function_call_23() {
    ::libcc2rs::throw(
        {
            let __p = Ptr::alloc(<std_bad_function_call as ZeroInitialization>::zero_init());
            std_bad_function_call::constructor_1(__p.clone());
            __p
        },
        "std::bad_function_call",
        [
            ("St17bad_function_call", |__p| Box::new(__p)),
            ("St9exception", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
            }),
        ],
    );
}
pub fn throwing___throw_bad_optional_access_38() {
    ::libcc2rs::throw(
        {
            let __p = Ptr::alloc(<std_bad_optional_access as ZeroInitialization>::zero_init());
            std_bad_optional_access::constructor_1(__p.clone());
            __p
        },
        "std::bad_optional_access",
        [
            ("St19bad_optional_access", |__p| Box::new(__p)),
            ("St9exception", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
            }),
        ],
    );
}
pub fn throwing___throw_bad_variant_access_57() {
    ::libcc2rs::throw(
        {
            let __p = Ptr::alloc(<std_bad_variant_access as ZeroInitialization>::zero_init());
            std_bad_variant_access::constructor_1(__p.clone());
            __p
        },
        "std::bad_variant_access",
        [
            ("St18bad_variant_access", |__p| Box::new(__p)),
            ("St9exception", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
            }),
        ],
    );
}
pub fn throwing___throw_bad_any_cast_3() {
    ::libcc2rs::throw(
        {
            let __p = Ptr::alloc(<std_bad_any_cast as ZeroInitialization>::zero_init());
            std_bad_any_cast::constructor_1(__p.clone());
            __p
        },
        "std::bad_any_cast",
        [
            ("St12bad_any_cast", |__p| Box::new(__p)),
            ("St8bad_cast", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
            }),
            ("St9exception", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)))
            }),
        ],
    );
}
pub fn basic_string_replace_102(
    self_: LvalueRef<Vec<i8>>,
    mut pos: usize,
    mut count: usize,
    mut chars: Ptr<i8>,
) -> LvalueRef<Vec<i8>> {
    let self_ = self_.as_pointer();
    let copy: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = (chars).to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_copy = DestroyGuard::new(&copy);
    return LvalueRef::bind(
        ({
            throwing_basic_string_replace_103(
                LvalueRef::bind((self_).clone()),
                pos,
                count,
                (copy.decay()),
                { ((*copy.borrow()).len() - 1) },
            )
        })
        .as_pointer(),
    );
}
pub fn basic_string_compare_104(
    self_: LvalueRef<Const<Vec<i8>>>,
    mut pos: usize,
    mut count: usize,
    mut chars: Ptr<i8>,
) -> i32 {
    let self_ = self_.const_cast();
    return {
        temporary!(__tmp_24: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (*temporary!(
            __tmp_24,
            ({
                throwing_basic_string_substr_85(
                    __tmp_24.as_pointer(),
                    LvalueRef::bind((self_).clone()),
                    pos,
                    count,
                )
            })
        )
        .upgrade()
        .deref())
        .compare_chars(&(chars).to_c_bytes()) as i32
    };
}
pub fn stod_91(string: LvalueRef<Const<Vec<i8>>>, mut end: Ptr<usize>) -> f64 {
    let string = string.const_cast();
    let mut begin: Ptr<i8> = (string.decay());
    let after: Value<Ptr<i8>> = Rc::new(RefCell::new(Ptr::<i8>::null()));
    let mut saved: i32 = (libcc2rs::cpp2rust_errno().read());
    libcc2rs::cpp2rust_errno().write(0);
    let mut value: f64 = libcc2rs::c_strtod(((begin).clone()), (after.as_pointer()));
    if ({ (*after.borrow()).clone() } == { (begin).clone() }) {
        ({ throwing___throw_invalid_argument_100(Ptr::<i8>::from_string_literal(b"stod")) });
    }
    if ((libcc2rs::cpp2rust_errno().read()) == libc::ERANGE) {
        ({ throwing___throw_out_of_range_28(Ptr::<i8>::from_string_literal(b"stod")) });
    }
    libcc2rs::cpp2rust_errno().write(saved);
    if !((end).is_null()) {
        end.write({ ((((*after.borrow()).clone() - (begin).clone()) as i64) as usize) });
    }
    return value;
}
pub fn stoul_92(string: LvalueRef<Const<Vec<i8>>>, mut end: Ptr<usize>, mut base: i32) -> u64 {
    let string = string.const_cast();
    let mut begin: Ptr<i8> = (string.decay());
    let after: Value<Ptr<i8>> = Rc::new(RefCell::new(Ptr::<i8>::null()));
    let mut saved: i32 = (libcc2rs::cpp2rust_errno().read());
    libcc2rs::cpp2rust_errno().write(0);
    let mut value: u64 = libcc2rs::c_strtoul(((begin).clone()), (after.as_pointer()), (base));
    if ({ (*after.borrow()).clone() } == { (begin).clone() }) {
        ({ throwing___throw_invalid_argument_100(Ptr::<i8>::from_string_literal(b"stoul")) });
    }
    if ((libcc2rs::cpp2rust_errno().read()) == libc::ERANGE) {
        ({ throwing___throw_out_of_range_28(Ptr::<i8>::from_string_literal(b"stoul")) });
    }
    libcc2rs::cpp2rust_errno().write(saved);
    if !((end).is_null()) {
        end.write({ ((((*after.borrow()).clone() - (begin).clone()) as i64) as usize) });
    }
    return value;
}
pub fn stoull_93(string: LvalueRef<Const<Vec<i8>>>, mut end: Ptr<usize>, mut base: i32) -> u64 {
    let string = string.const_cast();
    let mut begin: Ptr<i8> = (string.decay());
    let after: Value<Ptr<i8>> = Rc::new(RefCell::new(Ptr::<i8>::null()));
    let mut saved: i32 = (libcc2rs::cpp2rust_errno().read());
    libcc2rs::cpp2rust_errno().write(0);
    let mut value: u64 = libcc2rs::c_strtoul(((begin).clone()), (after.as_pointer()), (base));
    if ({ (*after.borrow()).clone() } == { (begin).clone() }) {
        ({ throwing___throw_invalid_argument_100(Ptr::<i8>::from_string_literal(b"stoull")) });
    }
    if ((libcc2rs::cpp2rust_errno().read()) == libc::ERANGE) {
        ({ throwing___throw_out_of_range_28(Ptr::<i8>::from_string_literal(b"stoull")) });
    }
    libcc2rs::cpp2rust_errno().write(saved);
    if !((end).is_null()) {
        end.write({ ((((*after.borrow()).clone() - (begin).clone()) as i64) as usize) });
    }
    return value;
}
pub fn stoi_90(string: LvalueRef<Const<Vec<i8>>>, mut end: Ptr<usize>, mut base: i32) -> i32 {
    let string = string.const_cast();
    let mut begin: Ptr<i8> = (string.decay());
    let after: Value<Ptr<i8>> = Rc::new(RefCell::new(Ptr::<i8>::null()));
    let mut saved: i32 = (libcc2rs::cpp2rust_errno().read());
    libcc2rs::cpp2rust_errno().write(0);
    let mut value: i64 = libcc2rs::c_strtol(((begin).clone()), (after.as_pointer()), (base));
    if ({ (*after.borrow()).clone() } == { (begin).clone() }) {
        ({ throwing___throw_invalid_argument_100(Ptr::<i8>::from_string_literal(b"stoi")) });
    }
    if ((libcc2rs::cpp2rust_errno().read()) == libc::ERANGE) || (value != ((value as i32) as i64)) {
        ({ throwing___throw_out_of_range_28(Ptr::<i8>::from_string_literal(b"stoi")) });
    }
    libcc2rs::cpp2rust_errno().write(saved);
    if !((end).is_null()) {
        end.write({ ((((*after.borrow()).clone() - (begin).clone()) as i64) as usize) });
    }
    return (value as i32);
}
pub fn throwing_basic_string_at_83(self_: LvalueRef<Vec<i8>>, mut pos: usize) -> LvalueRef<i8> {
    let self_ = self_.as_pointer();
    if ({ pos } >= { ((*self_.upgrade().deref()).len() - 1) }) {
        {
            temporary!(__tmp_26: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_27: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_25: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                throwing___throw_out_of_range_28(
                    (temporary!(
                        __tmp_25 = Rc::new(RefCell::new(
                            ({
                                let mut __tmp2 = ({
                                    let mut __s = ({
                                        let mut __tmp2 = ({
                                            let mut __s = (Ptr::<i8>::from_string_literal(
                                                b"basic_string::at: __n (which is ",
                                            ))
                                            .to_c_bytes();
                                            __s.extend_from_slice(
                                                (&(*temporary!(
                                                    __tmp_26 = Rc::new(RefCell::new(
                                                        (pos as u64)
                                                            .format_into(
                                                                &mut std::fmt::NumBuffer::new()
                                                            )
                                                            .bytes()
                                                            .map(|__b| __b as i8)
                                                            .chain([0])
                                                            .collect::<Vec<_>>()
                                                    ))
                                                )
                                                .upgrade()
                                                .deref())),
                                            );
                                            __s
                                        });
                                        __tmp2.pop();
                                        (Ptr::<i8>::from_string_literal(
                                            b") >= this->size() (which is ",
                                        ))
                                        .with_c_str(|__s| __tmp2.extend_from_slice(__s));
                                        __tmp2.push(0);
                                        __tmp2
                                    });
                                    __s.append_chars(
                                        (*temporary!(
                                            __tmp_27 = Rc::new(RefCell::new(
                                                ({
                                                    (((*self_.upgrade().deref()).len() - 1) as u64)
                                                })
                                                .format_into(&mut std::fmt::NumBuffer::new())
                                                .bytes()
                                                .map(|__b| __b as i8)
                                                .chain([0])
                                                .collect::<Vec<_>>()
                                            ))
                                        )
                                        .upgrade()
                                        .deref())
                                        .chars(),
                                    );
                                    __s
                                });
                                __tmp2.pop();
                                (Ptr::<i8>::from_string_literal(b")"))
                                    .with_c_str(|__s| __tmp2.extend_from_slice(__s));
                                __tmp2.push(0);
                                __tmp2
                            })
                        ))
                    )
                    .decay()),
                )
            })
        };
    }
    return LvalueRef::bind(self_.decay().offset(pos));
}
pub fn check_position_105(self_: LvalueRef<Const<Vec<i8>>>, mut pos: usize, mut name: Ptr<i8>) {
    let self_ = self_.const_cast();
    if ({ pos } > { ((*self_.upgrade().deref()).len() - 1) }) {
        {
            temporary!(__tmp_29: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_30: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_28: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                throwing___throw_out_of_range_28(
                    (temporary!(
                        __tmp_28 = Rc::new(RefCell::new(
                            ({
                                let mut __tmp2 = ({
                                    let mut __s = ({
                                        let mut __tmp2 = ({
                                            let mut __s = ({
                                                let mut __tmp2 = ({
                                                    let mut __tmp2 = ({
                                                        let mut __bytes =
                                                            (Ptr::<i8>::from_string_literal(
                                                                b"basic_string::",
                                                            ))
                                                            .to_c_bytes();
                                                        __bytes.push(0);
                                                        __bytes
                                                    });
                                                    __tmp2.pop();
                                                    (name).with_c_str(|__s| {
                                                        __tmp2.extend_from_slice(__s)
                                                    });
                                                    __tmp2.push(0);
                                                    __tmp2
                                                });
                                                __tmp2.pop();
                                                (Ptr::<i8>::from_string_literal(
                                                    b": __pos (which is ",
                                                ))
                                                .with_c_str(|__s| __tmp2.extend_from_slice(__s));
                                                __tmp2.push(0);
                                                __tmp2
                                            });
                                            __s.append_chars(
                                                (*temporary!(
                                                    __tmp_29 = Rc::new(RefCell::new(
                                                        (pos as u64)
                                                            .format_into(
                                                                &mut std::fmt::NumBuffer::new()
                                                            )
                                                            .bytes()
                                                            .map(|__b| __b as i8)
                                                            .chain([0])
                                                            .collect::<Vec<_>>()
                                                    ))
                                                )
                                                .upgrade()
                                                .deref())
                                                .chars(),
                                            );
                                            __s
                                        });
                                        __tmp2.pop();
                                        (Ptr::<i8>::from_string_literal(
                                            b") > this->size() (which is ",
                                        ))
                                        .with_c_str(|__s| __tmp2.extend_from_slice(__s));
                                        __tmp2.push(0);
                                        __tmp2
                                    });
                                    __s.append_chars(
                                        (*temporary!(
                                            __tmp_30 = Rc::new(RefCell::new(
                                                ({
                                                    (((*self_.upgrade().deref()).len() - 1) as u64)
                                                })
                                                .format_into(&mut std::fmt::NumBuffer::new())
                                                .bytes()
                                                .map(|__b| __b as i8)
                                                .chain([0])
                                                .collect::<Vec<_>>()
                                            ))
                                        )
                                        .upgrade()
                                        .deref())
                                        .chars(),
                                    );
                                    __s
                                });
                                __tmp2.pop();
                                (Ptr::<i8>::from_string_literal(b")"))
                                    .with_c_str(|__s| __tmp2.extend_from_slice(__s));
                                __tmp2.push(0);
                                __tmp2
                            })
                        ))
                    )
                    .decay()),
                )
            })
        };
    }
}
pub fn throwing_basic_string_substr_85(
    __return: Ptr<Vec<i8>>,
    self_: LvalueRef<Const<Vec<i8>>>,
    mut pos: usize,
    mut n: usize,
) {
    let self_ = self_.const_cast();
    ({
        check_position_105(
            LvalueRef::bind((self_).clone()),
            pos,
            Ptr::<i8>::from_string_literal(b"substr"),
        )
    });
    __return.write({
        let mut __tmp1 = (*self_.upgrade().deref())[(pos)
            ..::std::cmp::min(
                (pos).saturating_add((n)),
                (*self_.upgrade().deref()).len().saturating_sub(1),
            )]
            .to_vec();
        __tmp1.push(0);
        __tmp1
    });
    return;
}
pub fn throwing_basic_string_erase_86(
    self_: LvalueRef<Vec<i8>>,
    mut pos: usize,
    mut n: usize,
) -> LvalueRef<Vec<i8>> {
    let self_ = self_.as_pointer();
    ({
        check_position_105(
            LvalueRef::bind((self_).clone()),
            pos,
            Ptr::<i8>::from_string_literal(b"erase"),
        )
    });
    return LvalueRef::bind({
        self_.with_mut(|__v: &mut Vec<i8>| __v.replace_chars((pos), (n), &[]));
        (self_).clone()
    });
}
pub fn throwing_basic_string_insert_87(
    self_: LvalueRef<Vec<i8>>,
    mut pos: usize,
    mut other: Ptr<i8>,
) -> LvalueRef<Vec<i8>> {
    let self_ = self_.as_pointer();
    ({
        check_position_105(
            LvalueRef::bind((self_).clone()),
            pos,
            Ptr::<i8>::from_string_literal(b"insert"),
        )
    });
    return LvalueRef::bind({
        let __s = (other).to_c_bytes();
        self_.with_mut(|__v: &mut Vec<i8>| __v.insert_chars((pos), &__s));
        (self_).clone()
    });
}
pub fn throwing_basic_string_replace_88(
    self_: LvalueRef<Vec<i8>>,
    mut pos: usize,
    mut n: usize,
    mut other: Ptr<i8>,
) -> LvalueRef<Vec<i8>> {
    let self_ = self_.as_pointer();
    ({
        check_position_105(
            LvalueRef::bind((self_).clone()),
            pos,
            Ptr::<i8>::from_string_literal(b"replace"),
        )
    });
    return LvalueRef::bind(
        ({ basic_string_replace_102(LvalueRef::bind((self_).clone()), pos, n, other) })
            .as_pointer(),
    );
}
pub fn throwing_basic_string_replace_103(
    self_: LvalueRef<Vec<i8>>,
    mut pos: usize,
    mut n: usize,
    mut other: Ptr<i8>,
    mut count: usize,
) -> LvalueRef<Vec<i8>> {
    let self_ = self_.as_pointer();
    ({
        check_position_105(
            LvalueRef::bind((self_).clone()),
            pos,
            Ptr::<i8>::from_string_literal(b"replace"),
        )
    });
    return LvalueRef::bind({
        let __s = (other).with_slice((count), |__s| __s.to_vec());
        self_.with_mut(|__v: &mut Vec<i8>| __v.replace_chars((pos), (n), &__s));
        (self_).clone()
    });
}
pub fn throwing_basic_string_compare_89(
    self_: LvalueRef<Const<Vec<i8>>>,
    mut pos: usize,
    mut n: usize,
    mut other: Ptr<i8>,
) -> i32 {
    let self_ = self_.const_cast();
    ({
        check_position_105(
            LvalueRef::bind((self_).clone()),
            pos,
            Ptr::<i8>::from_string_literal(b"compare"),
        )
    });
    return ({ basic_string_compare_104(LvalueRef::bind((self_).clone()), pos, n, other) });
}
pub fn throwing_vector_at_82(self_: LvalueRef<CxxVector<i32>>, mut n: usize) -> LvalueRef<i32> {
    let self_ = self_.as_pointer();
    if ({ n } >= { (*self_.upgrade().deref()).size() }) {
        {
            temporary!(__tmp_32: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_33: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_31: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                throwing___throw_out_of_range_28(
                    (temporary!(
                        __tmp_31 = Rc::new(RefCell::new(
                            ({
                                let mut __tmp2 = ({
                                    let mut __s = ({
                                        let mut __tmp2 = ({
                                            let mut __s = (Ptr::<i8>::from_string_literal(
                                                b"vector::_M_range_check: __n (which is ",
                                            ))
                                            .to_c_bytes();
                                            __s.extend_from_slice(
                                                (&(*temporary!(
                                                    __tmp_32 = Rc::new(RefCell::new(
                                                        (n as u64)
                                                            .format_into(
                                                                &mut std::fmt::NumBuffer::new()
                                                            )
                                                            .bytes()
                                                            .map(|__b| __b as i8)
                                                            .chain([0])
                                                            .collect::<Vec<_>>()
                                                    ))
                                                )
                                                .upgrade()
                                                .deref())),
                                            );
                                            __s
                                        });
                                        __tmp2.pop();
                                        (Ptr::<i8>::from_string_literal(
                                            b") >= this->size() (which is ",
                                        ))
                                        .with_c_str(|__s| __tmp2.extend_from_slice(__s));
                                        __tmp2.push(0);
                                        __tmp2
                                    });
                                    __s.append_chars(
                                        (*temporary!(
                                            __tmp_33 = Rc::new(RefCell::new(
                                                ({ (((*self_.upgrade().deref()).size()) as u64) })
                                                    .format_into(&mut std::fmt::NumBuffer::new())
                                                    .bytes()
                                                    .map(|__b| __b as i8)
                                                    .chain([0])
                                                    .collect::<Vec<_>>()
                                            ))
                                        )
                                        .upgrade()
                                        .deref())
                                        .chars(),
                                    );
                                    __s
                                });
                                __tmp2.pop();
                                (Ptr::<i8>::from_string_literal(b")"))
                                    .with_c_str(|__s| __tmp2.extend_from_slice(__s));
                                __tmp2.push(0);
                                __tmp2
                            })
                        ))
                    )
                    .decay()),
                )
            })
        };
    }
    return LvalueRef::bind(({ (*self_.upgrade().deref()).element((n)) }));
}
pub fn throwing_vector_reserve_95(self_: LvalueRef<CxxVector<i32>>, mut n: usize) {
    let self_ = self_.as_pointer();
    if ({ n } > { (*self_.upgrade().deref()).max_size() }) {
        ({ throwing___throw_length_error_101(Ptr::<i8>::from_string_literal(b"vector::reserve")) });
    }
    CxxVector::reserve(((self_).clone()).bind_lvalue(), (n));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct Node_96 {
    #[offset(0)]
    #[byte_size(8)]
    pub info: std_type_info,
    #[offset(8)]
    #[byte_size(8)]
    pub next: Ptr<Node_96>,
}
libcc2rs::shared_static!(
    static first_97: Value<Ptr<Node_96>> = Rc::new(RefCell::new(Ptr::<Node_96>::null()));
);
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    type IndirectionResult = LvalueRef<(Value<i32>, Value<i32>)>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Value<i32>, Value<i32>)> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = t.as_pointer(); let u = u.as_pointer(); swap(((t ).clone()).bind_lvalue(), ((u ).clone()).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { type IndirectionResult = LvalueRef<(Value<Vec<i8>>, Value<i32>) >; fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(Value<Vec<i8>>, Value<i32>) > { let a = a.const_cast(); LvalueRef ::bind ( (( { Self :: operator_deref ( LvalueRef::bind((a ).clone()) , ) } ) ).as_pointer() ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { type PrefixIncrementResult = LvalueRef<Self >; fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = a.as_pointer(); LvalueRef ::bind ( (( { Self :: operator_inc_6 ( LvalueRef::bind((a ).clone()) , ) } ) ).as_pointer() ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { type PostfixIncrementResult = Self ; fn postfix_increment ( __return: Ptr< Self > , a: LvalueRef<Self >, ) { let a = a.as_pointer(); __return .write ( ( { Self :: operator_post_inc_7 ( LvalueRef::bind((a ).clone()) , 0 , ) } ) ) ;
} }
impl Swappable for std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_hash_iterator_std_pair_const_int__int___false_
{
    type IndirectionResult = LvalueRef<(Value<i32>, Value<i32>)>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Value<i32>, Value<i32>)> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_hash_iterator_std_pair_const_int__int___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_hash_iterator_std_pair_const_int__int___false_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_hash_int_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_equal_to_int_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_hash_iterator_std_pair_const_int__int___false_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_hash_iterator_std_pair_const_int__int___false_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
impl CopyAssignable for std_function_void____ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_function_void____::copy_assign is never defined")
    }
}
impl MoveAssignable for std_function_void____ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_function_void____::move_assign is never defined")
    }
}
impl CopyAssignable for std_optional_int_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_optional_int_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_optional_int_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_optional_int_::move_assign is never defined")
    }
}
impl CopyAssignable for std_variant_int__char_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_variant_int__char_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_variant_int__char_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_variant_int__char_::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = variant_npos_39.with(|_| ());
    let _ = __copies_41.with(|_| ());
    let _ = __moves_44.with(|_| ());
    let _ = __copy_assigns_47.with(|_| ());
    let _ = __move_assigns_50.with(|_| ());
}
