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
        return field!(this, name_).cloned();
    }
    pub fn before(this: LvalueRef<Const<Self>>, other: LvalueRef<Const<std_type_info>>) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return ({
            std_type_info::__compare(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        }) < 0;
    }
    pub fn hash_code(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        let mut hash: usize = 14695981039346656037_u64 as usize;
        {
            let mut c: Ptr<i8> = field!(this, name_).cloned();
            'loop_: while ((c.read()) as i32) != 0 {
                'for_body: {
                    hash = (({ hash } ^ { ((c.read()) as u8) as usize }) as u64)
                        .wrapping_mul(1099511628211_u64 as u64) as usize;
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
        return ({
            std_type_info::__compare(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        }) == 0;
    }
    pub fn operator_ne(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return ({
            std_type_info::__compare(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        }) != 0;
    }
    fn __compare(this: LvalueRef<Const<Self>>, other: LvalueRef<Const<std_type_info>>) -> i32 {
        let this = this.const_cast();
        let other = other.const_cast();
        let mut a: Ptr<i8> = field!(this, name_).cloned();
        let mut b: Ptr<i8> = field!(other, name_).cloned();
        'loop_: while (((a.read()) as i32) != 0) && ({ (a.read()) as i32 } == { (b.read()) as i32 })
        {
            a.prefix_inc();
            b.prefix_inc();
        }
        return { ((a.read()) as u8) as i32 } - { ((b.read()) as u8) as i32 };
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
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct std_bad_array_new_length {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_bad_alloc,
}
impl std_bad_array_new_length {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_array_new_length>(c"St20bad_array_new_length"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_bad_alloc>(offset_of_field!(std_bad_alloc, __base))
                .derived_ptr::<std_bad_array_new_length>(offset_of_field!(
                    std_bad_array_new_length,
                    __base
                ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_bad_array_new_length>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_bad_alloc>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std_bad_alloc>(offset_of_field!(std_bad_alloc, __base))
                .derived_ptr::<std_bad_array_new_length>(offset_of_field!(
                    std_bad_array_new_length,
                    __base
                ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_bad_alloc>(offset_of_field!(std_bad_alloc, __base))
                .derived_ptr::<std_bad_array_new_length>(offset_of_field!(
                    std_bad_array_new_length,
                    __base
                ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_bad_array_new_length::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_bad_alloc>(offset_of_field!(std_bad_alloc, __base))
                    .derived_ptr::<std_bad_array_new_length>(offset_of_field!(
                        std_bad_array_new_length,
                        __base
                    )),
            ))
        },
    };
    pub fn what_virtual(this: LvalueRef<Const<std_bad_array_new_length>>) -> Ptr<i8> {
        std_exception::what_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
        ))
    }
}
impl std_bad_array_new_length {
    fn delete_virtual(__p: Ptr<std_bad_array_new_length>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_bad_array_new_length {
    fn destroy_virtual(this: LvalueRef<std_bad_array_new_length>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_bad_array_new_length {
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"std::bad_array_new_length");
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_bad_alloc::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_bad_array_new_length::__VTABLE_0));
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_bad_array_new_length>>) {
        let _a0 = _a0.const_cast();
        std_bad_alloc::constructor_2(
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
            .write(VPtr::new(&std_bad_array_new_length::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std_bad_array_new_length>) {
        let _a0 = _a0.as_pointer();
        std_bad_alloc::constructor_3(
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
            .write(VPtr::new(&std_bad_array_new_length::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_hash_std_type_index_ {}
impl std_hash_std_type_index_ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        index: LvalueRef<Const<std_type_index>>,
    ) -> usize {
        let this = this.const_cast();
        let index = index.const_cast();
        return { std_type_index::hash_code(LvalueRef::bind((index).clone())) };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_plus_void_ {}
impl std_plus_void_ {
    pub fn operator_call_1_double_double(
        this: LvalueRef<Const<Self>>,
        a: RvalueRef<f64>,
        b: RvalueRef<f64>,
    ) -> f64 {
        let this = this.const_cast();
        let a = a.as_pointer();
        let b = b.as_pointer();
        return { a.read() } + { b.read() };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_multiplies_void_ {}
impl std_multiplies_void_ {
    pub fn operator_call_1_double_double(
        this: LvalueRef<Const<Self>>,
        a: RvalueRef<f64>,
        b: RvalueRef<f64>,
    ) -> f64 {
        let this = this.const_cast();
        let a = a.as_pointer();
        let b = b.as_pointer();
        return { a.read() } * { b.read() };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_equal_to_std_type_index_ {}
impl std_equal_to_std_type_index_ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<std_type_index>>,
        b: LvalueRef<Const<std_type_index>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return {
            std_type_index::operator_eq(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
        };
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
pub struct std___cpp2rust_mapped {}pub fn __cpp2rust_new_node_0 ( allocator: LvalueRef<Const<CxxAllocator<(Value<std_type_index>, Value<std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__>)> >>, args_1: RvalueRef<std___cpp2rust_mapped >, args_2: RvalueRef<std_type_index >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____ >{
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____::constructor_2_1(__p.clone(), {  *args_1.upgrade().deref()   }, RvalueRef::bind((args_2 ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_1 ( allocator: LvalueRef<Const<CxxAllocator<(Value<std_type_index>, Value<std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__>)> >>, args: RvalueRef<(Value<std_type_index>, Value<std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__>) >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____ >{
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____::constructor_1_2(__p.clone(), RvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_2(
    allocator: LvalueRef<
        Const<
            CxxAllocator<(
                Value<std_type_index>,
                Value<std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__>,
            )>,
        >,
    >,
    mut object : Ptr< std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____ >,
) {
    let allocator = allocator.const_cast();
    {
        {
            let __p = (object).clone();
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
pub fn __cpp2rust_copied_3(
    __return: Ptr<
        CxxAllocator<(
            Value<std_type_index>,
            Value<std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__>,
        )>,
    >,
    allocator: LvalueRef<
        Const<
            CxxAllocator<(
                Value<std_type_index>,
                Value<std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__>,
            )>,
        >,
    >,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_4(
    a: LvalueRef<
        Const<
            CxxAllocator<(
                Value<std_type_index>,
                Value<std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__>,
            )>,
        >,
    >,
    b: LvalueRef<
        Const<
            CxxAllocator<(
                Value<std_type_index>,
                Value<std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__>,
            )>,
        >,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_5(
    a: LvalueRef<
        Const<
            CxxAllocator<(
                Value<std_type_index>,
                Value<std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__>,
            )>,
        >,
    >,
    b: LvalueRef<
        Const<
            CxxAllocator<(
                Value<std_type_index>,
                Value<std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__>,
            )>,
        >,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_move_allocator_6(
    allocator: LvalueRef<
        CxxAllocator<(
            Value<std_type_index>,
            Value<std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__>,
        )>,
    >,
    other: LvalueRef<
        CxxAllocator<(
            Value<std_type_index>,
            Value<std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__>,
        )>,
    >,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry___
{}
impl std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry___ { pub fn key ( value: LvalueRef<Const<(Value<std_type_index>, Value<std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__>) >>, ) -> LvalueRef<Const<std_type_index >> { let value = value.const_cast(); return LvalueRef ::bind ( ( *value.upgrade().deref()  ).0 .as_pointer() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____ { #[offset(0)] #[byte_size(8)] pub __node_ : Ptr< std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____ > , #[offset(8)] #[byte_size(8)] pub __allocator_ : Ptr< CxxAllocator<(Value<std_type_index>, Value<std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__>)> > , }
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____ >, ) { let other = other.as_pointer(); field!(this, __node_).write(field!(other, __node_).cloned() ); field!(this, __allocator_).write(field!(other, __allocator_).cloned() ); field!(other, __node_) .write( Ptr::<std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<std_type_index>, Value<std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____ > = field!(this , __node_).cloned() ;
;
;
field!(this , __node_) .write( field!(other, __node_).cloned() ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<std_type_index>, Value<std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__>)> > = field!(this , __allocator_).cloned() ;
;
;
field!(this , __allocator_) .write( field!(other, __allocator_).cloned() ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
if   this != ( other )   {   { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); if ! ( ( field!(this , __node_).cloned() ).is_null() ) {   { __cpp2rust_delete_2 ( LvalueRef ::bind ( field!(this , __allocator_).cloned() ) , field!(this , __node_).cloned() , ) }   ;
} { let __p = field!(this , __allocator_).cloned() ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____ { __node_ : Ptr::<std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<std_type_index>, Value<std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, node)));
 } }); } pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______ { position : <std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____ >::default() , } } } }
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
impl std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____ { }
impl std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____ { pub  fn constructor_1_2(this: Ptr<Self>, args: RvalueRef<(Value<std_type_index>, Value<std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__>) >, ) { let args = args.as_pointer(); field!(this, __base).write(<std___cpp2rust_hash_link >::default() ); field!(this, code).write(0_usize ); move_keyed_pair( field_ptr!(this, value) , ((args ).clone()).bind_rvalue()) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } }
impl std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____ { pub  fn constructor_2_1(this: Ptr<Self>, mut _a0: std___cpp2rust_mapped , key: RvalueRef<std_type_index >, ) { let key = key.as_pointer(); field!(this, __base).write(<std___cpp2rust_hash_link >::default() ); field!(this, code).write(0_usize ); { ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write(( *key.upgrade().deref()  ).clone() ) ;
std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__::construct((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())) ;
} ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(32)]
pub struct std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____
{
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_hash_link,
    #[offset(8)]
    pub code: usize,
    #[offset(16)]
    #[byte_size(16)]
    pub value: (
        Value<std_type_index>,
        Value<std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__>,
    ),
}
impl std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____ { pub  fn constructor_6(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____ >, ) { let _a0 = _a0.as_pointer(); field!(this, __base).write({ (*_a0.upgrade().deref()) . __base .clone() } ); field!(this, code).write({ (*_a0.upgrade().deref()) . code  } ); move_keyed_pair( field_ptr!(this, value) , (field_ptr!(_a0 , value) ).bind_rvalue()) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } }
pub fn __cpp2rust_next_bucket_count_7(mut n: usize) -> usize {
    if n < 14_usize {
        return ({
            let __idx0 = (n) as usize;
            small_8.with(|rc| rc.borrow()[__idx0])
        }) as usize;
    }
    let mut count: usize = (::std::mem::size_of::<[u32; 239]>() as usize)
        .wrapping_div(::std::mem::size_of::<u32>() as usize);
    let mut first: usize = 0_usize;
    'loop_: while count > 0_usize {
        let mut half: usize = (count).wrapping_div(2_usize);
        if (({
            let __idx0 = ((first).wrapping_add(half)) as usize;
            primes_9.with(|rc| rc.borrow()[__idx0])
        }) as usize)
            < n
        {
            first = { (first).wrapping_add((half).wrapping_add(1_usize)) };
            count = { (count).wrapping_sub((half).wrapping_add(1_usize)) };
        } else {
            count = half;
        }
    }
    return if first
        < (::std::mem::size_of::<[u32; 239]>() as usize)
            .wrapping_div(::std::mem::size_of::<u32>() as usize)
    {
        ({
            let __idx0 = (first) as usize;
            primes_9.with(|rc| rc.borrow()[__idx0])
        }) as usize
    } else {
        n | 1_usize
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, mut link: Ptr< std___cpp2rust_hash_link > , ) { field!(this, __link_).write((link ).clone() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(Value<std_type_index>, Value<std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__>) > { let this = this.const_cast(); return LvalueRef ::bind ( field_ptr!((field!(this , __link_).cloned() ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____, __base))) , value) ) ;
} pub fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> Ptr< (Value<std_type_index>, Value<std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__>) > { let this = this.const_cast(); return   field_ptr!((field!(this , __link_).cloned() ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____, __base))) , value)   ;
} pub fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ > { let this = this.as_pointer(); field!(this , __link_) .write( field!(field!(this , __link_).cloned() , next).cloned() ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ { let this = this.as_pointer(); let mut old : std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ = (  * this .upgrade().deref()   ).clone() ;
;
;
field!(this , __link_) .write( field!(field!(this , __link_).cloned() , next).cloned() ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ { type DifferenceType = isize ; type ValueType = (Value<std_type_index>, Value<std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__>) ; type Pointer = Ptr< (Value<std_type_index>, Value<std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__>) > ; type Reference = LvalueRef<(Value<std_type_index>, Value<std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__>) >; type IteratorCategory = ForwardIteratorTag ; }
impl Default for std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ { fn default() -> Self { { std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ { __link_ : Ptr::<std___cpp2rust_hash_link>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____true_ { }
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____true_ { type DifferenceType = isize ; type ValueType = (Value<std_type_index>, Value<std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__>) ; type Pointer = Ptr< (Value<std_type_index>, Value<std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__>) > ; type Reference = LvalueRef<Const<(Value<std_type_index>, Value<std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__>) >>; type IteratorCategory = ForwardIteratorTag ; }
pub fn operator_eq_10(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ >>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } == { field!(b, __link_).cloned() };
}
pub fn operator_ne_11(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ >>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } != { field!(b, __link_).cloned() };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_hash_local_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ { #[offset(0)] #[byte_size(8)] pub __base : std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ , #[offset(8)] pub __bucket_ : usize , #[offset(16)] pub __bucket_count_ : usize , }
impl std___cpp2rust_hash_local_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ { }
impl IteratorTraits for std___cpp2rust_hash_local_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ { type DifferenceType = isize ; type ValueType = (Value<std_type_index>, Value<std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__>) ; type Pointer = Ptr< (Value<std_type_index>, Value<std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__>) > ; type Reference = LvalueRef<(Value<std_type_index>, Value<std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__>) >; type IteratorCategory = ForwardIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_hash_local_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____true_ { #[offset(0)] #[byte_size(8)] pub __base : std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____true_ , #[offset(8)] pub __bucket_ : usize , #[offset(16)] pub __bucket_count_ : usize , }
impl std___cpp2rust_hash_local_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____true_ { }
impl IteratorTraits for std___cpp2rust_hash_local_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____true_ { type DifferenceType = isize ; type ValueType = (Value<std_type_index>, Value<std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__>) ; type Pointer = Ptr< (Value<std_type_index>, Value<std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__>) > ; type Reference = LvalueRef<Const<(Value<std_type_index>, Value<std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__>) >>; type IteratorCategory = ForwardIteratorTag ; }
#[derive(TypeTraits, CppRecord)]
#[byte_size(56)]
pub struct std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_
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
    hash_: std_hash_std_type_index_,
    #[offset(49)]
    #[byte_size(1)]
    equal_: std_equal_to_std_type_index_,
    #[offset(50)]
    #[byte_size(1)]
    allocator_: CxxAllocator<(
        Value<std_type_index>,
        Value<std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__>,
    )>,
}
impl std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_ { pub  fn constructor_1(this: Ptr<Self>, mut buckets: usize , hash: LvalueRef<Const<std_hash_std_type_index_ >>, equal: LvalueRef<Const<std_equal_to_std_type_index_ >>, allocator: LvalueRef<Const<CxxAllocator<(Value<std_type_index>, Value<std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__>)> >>, ) { let hash = hash.const_cast(); let equal = equal.const_cast(); let allocator = allocator.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(hash.read() ); field!(this, equal_).write(equal.read() ); field!(this, allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } });   { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::__reset ( LvalueRef::bind(this.clone()) , 1_usize , ) }   ;
  { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::__reset ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , buckets , ) }   , ) }   ;
} pub  fn constructor_15(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_ >, ) { let other = other.as_pointer(); field!(this, head_).write(field!(other, head_).cloned() ); field!(this, buckets_).write(field!(other, buckets_).cloned() ); field!(this, bucket_count_).write(field!(other, bucket_count_).read() ); field!(this, size_).write(field!(other, size_).read() ); field!(this, max_load_factor_).write(field!(other, max_load_factor_).read() ); field!(this, next_resize_).write(field!(other, next_resize_).read() ); field!(this, hash_).write(field!(other, hash_).read() ); field!(this, equal_).write(field!(other, equal_).read() ); field!(this, allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); let __rhs = Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ;
field!(other, head_) .write( __rhs ) ;
field!(other, buckets_) .write( Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ) ;
field!(other, size_) .write( 0_usize ) ;
field!(other, next_resize_) .write( 0_usize ) ;
  { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) }   ;
} pub fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_::constructor_2(__v.as_pointer(), field!(field!(this , head_).cloned() , next).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_::constructor_2(__v.as_pointer(), Ptr::<std___cpp2rust_hash_link>::null() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer();   { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::__reset ( LvalueRef::bind(this.clone()) , field!(this , bucket_count_).read() , ) }   ;
} pub fn find_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<std_type_index >>, ) -> std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_::constructor_2(__v.as_pointer(), (  { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::__find_91_class_std_type_index ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) ,   { std_hash_std_type_index_ :: operator_call ( LvalueRef::bind(field_ptr!(this , hash_) ) , LvalueRef ::bind ( (key ).clone() ) , ) }   , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____ > , ) { let this = this.const_cast();   { __cpp2rust_delete_2 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); swap((field_ptr!(this , head_) ).bind_lvalue(), (field_ptr!(other , head_) ).bind_lvalue()) ;
swap((field_ptr!(this , buckets_) ).bind_lvalue(), (field_ptr!(other , buckets_) ).bind_lvalue()) ;
swap(((field_ptr!(this , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , max_load_factor_) ).bind_lvalue(), (field_ptr!(other , max_load_factor_) ).bind_lvalue()) ;
swap(((field_ptr!(this , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , hash_) ).bind_lvalue(), (field_ptr!(other , hash_) ).bind_lvalue()) ;
swap((field_ptr!(this , equal_) ).bind_lvalue(), (field_ptr!(other , equal_) ).bind_lvalue()) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   { __cpp2rust_same_allocator_4 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} else { { let position : Value<std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ > = Rc::new(RefCell::new(  { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::begin_21 ( LvalueRef::bind((other ).clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_0: Value<std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_0 = Rc::new(RefCell::new(  { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::end_24 ( LvalueRef::bind((other ).clone()) , ) }   ))); operator_ne_11 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_0.as_pointer() ) , ) }   } { 'for_body: { { let __v: Value<(Value<std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));   { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::__insert_node ( LvalueRef::bind(this.clone()) , __v.as_pointer() ,   { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::__new_77_struct_std_pair_const_class_std_type_index__class_std_unique_ptr_struct_Registry_Entry___ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).as_pointer() ) , ) }   , ) }   ;
} ;
} std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} } fn __key ( mut link : Ptr< std___cpp2rust_hash_link > , ) -> LvalueRef<Const<std_type_index >> { return LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry___::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____, __base))) , value) ) , ) }   ).const_cast() ) ;
} fn __bucket ( this: LvalueRef<Const<Self>> , mut link : Ptr< std___cpp2rust_hash_link > , ) -> usize { let this = this.const_cast(); return ( field!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____, __base))) , code).read() ) . wrapping_rem ( field!(this , bucket_count_).read() ) ;
} fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this = this.as_pointer(); let mut count : usize =   { __cpp2rust_next_bucket_count_7 ( n , ) }   ;
;
;
if   n != 0_usize   { field!(this , next_resize_) .write(   (   ( count as f64 ) * ( field!(this , max_load_factor_).read() as f64 )   ) as usize   ) ;
} return count ;
} fn __grow ( this: LvalueRef<Self> , mut n : usize , ) { let this = this.as_pointer(); if   ( field!(this , size_).read() ) . wrapping_add ( n ) <= field!(this , next_resize_).read()   { ;
return ;
;
} let mut size : usize = ( field!(this , size_).read() ) . wrapping_add ( n ) ;
;
;
if (   field!(this , next_resize_).read() == 0_usize   ) && (   size < 11_usize   ) { size = 11_usize ;
} let mut needed : f64 =   ( size as f64 ) / ( field!(this , max_load_factor_).read() as f64 )   ;
;
;
if   needed >= ( field!(this , bucket_count_).read() as f64 )   { let mut count : usize = (   needed as usize   ) . wrapping_add ( 1_usize ) ;
;
;
if   count < ( field!(this , bucket_count_).read() ) . wrapping_mul ( 2_usize )   { count = ( field!(this , bucket_count_).read() ) . wrapping_mul ( 2_usize ) ;
} ( { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::__rehash ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , count , ) }   , ) } ) ;
} else { field!(this , next_resize_) .write(   (   ( field!(this , bucket_count_).read() as f64 ) * ( field!(this , max_load_factor_).read() as f64 )   ) as usize   ) ;
} } fn __attach ( this: LvalueRef<Self> , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____ > , mut code : usize , mut hint : Ptr< std___cpp2rust_hash_link > , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ { let this = this.as_pointer(); {   { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::__grow ( LvalueRef::bind(this.clone()) , 1_usize , ) }   ;
field!(node , code) .write( code ) ;
  { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::__link_first ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ( code ) . wrapping_rem ( field!(this , bucket_count_).read() ) , ) }   ;
} field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __link_first ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_hash_link > , mut bucket : usize , ) { let this = this.as_pointer(); if ! ( (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() ) { field!(link , next) .write( field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next).cloned() ) ;
field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next) .write( (link ).clone() ) ;
;
return ;
;
} field!(link , next) .write( field!(field!(this , head_).cloned() , next).cloned() ) ;
field!(field!(this , head_).cloned() , next) .write( (link ).clone() ) ;
if ! ( ( field!(link , next).cloned() ).is_null() ) { let __rhs = (link ).clone() ;
elem!(field!(this , buckets_).cloned() ,   { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::__bucket ( LvalueRef::bind(this.clone()) , field!(link , next).cloned() , ) }   ) .write( __rhs ) ;
} elem!(field!(this , buckets_).cloned() , bucket ) .write( field!(this , head_).cloned() ) ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____ > , ) { let this = this.as_pointer(); let mut code : usize =   { std_hash_std_type_index_ :: operator_call ( LvalueRef::bind(field_ptr!(this , hash_) ) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry___::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
{ { let mut found : Ptr< std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____ > =   { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::__find_91_class_std_type_index ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry___::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , code , ) }   ;
;
;
if ! ( found ).is_null() {   { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) }   ;
__return .write ( (Rc::new(RefCell::new( { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_::constructor_2(__v.as_pointer(), (found ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() }  )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} } __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::__attach ( LvalueRef::bind(this.clone()) , (node ).clone() , code , Ptr::<std___cpp2rust_hash_link>::null() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(this , head_).cloned() , next).cloned() ;
;
;
field!(field!(this , head_).cloned() , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
  { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) }   ;
let mut previous : Ptr< std___cpp2rust_hash_link > = Ptr::<std___cpp2rust_hash_link>::null() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = field!(link , next).cloned() ;
;
;
let mut bucket : usize =   { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) }   ;
;
;
{   { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::__link_first ( LvalueRef::bind(this.clone()) , (link ).clone() , bucket , ) }   ;
} previous = (link ).clone() ;
previous_bucket = bucket ;
link = (next ).clone() ;
} } fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); if (   count != field!(this , bucket_count_).read()   ) || ( ( field!(this , buckets_).cloned() ).is_null() ) { field!(this , buckets_).cloned() .delete() ;
let __rhs = Ptr::alloc_array((0..( { checked_array_size_12 ( count , ) } ) ).map(|_| Ptr::<std___cpp2rust_hash_link>::null()).collect::<Box<[Ptr< std___cpp2rust_hash_link > ]>>()) ;
field!(this , buckets_) .write( __rhs ) ;
field!(this , bucket_count_) .write( count ) ;
} { let mut i : usize = 0_usize ;
;
;
'loop_: while   i < count   { 'for_body: { elem!(field!(this , buckets_).cloned() , i ) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} i . prefix_inc () ;
} } } fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); field!(field!(this , head_).cloned() , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
field!(this , size_) .write( 0_usize ) ;
  { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) }   ;
} fn __destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(this , head_).cloned() , next).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = field!(link , next).cloned() ;
;
;
  { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____, __base))) , ) }   ;
link = (next ).clone() ;
} field!(field!(this , head_).cloned() , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} fn __new_77_struct_std___cpp2rust_mapped_class_std_type_index ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<std_type_index >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); return   { __cpp2rust_new_node_0 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , ) }   ;
} fn __new_77_struct_std_pair_const_class_std_type_index__class_std_unique_ptr_struct_Registry_Entry___ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<std_type_index>, Value<std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__>) >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_1 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __find_91_class_std_type_index ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_type_index >>, mut code : usize , ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____ > { let this = this.const_cast(); let key = key.const_cast(); let mut bucket : usize = ( code ) . wrapping_rem ( field!(this , bucket_count_).read() ) ;
;
;
if (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() { return Ptr::<std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____>::null() ;
} let mut link : Ptr< std___cpp2rust_hash_link > = field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next).cloned() ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && (  {   { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) }    } == { bucket  }  ) { let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____ > = (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____, __base))) ;
;
;
if (  { field!(node , code).read()  } == { code  }  ) && (   { std_equal_to_std_type_index_ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ) { return node ;
} link = field!(link , next).cloned() ;
} return Ptr::<std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____>::null() ;
} }
impl Destructible for std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer();   { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , buckets_).cloned() .delete() ;
field!(this , head_).cloned() .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl MoveAssignable for std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   {   { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
if   { __cpp2rust_takes_memory_5 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { __cpp2rust_move_allocator_6 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
field!(other, next_resize_) .write( 0_usize ) ;
  { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) }   ;
} else {   { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} } return LvalueRef ::bind ( (this ).clone() ) ;
} }
thread_local!(
    static small_8: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        1_u32, 2_u32, 2_u32, 3_u32, 5_u32, 5_u32, 7_u32, 7_u32, 11_u32, 11_u32, 11_u32, 11_u32,
        13_u32, 13_u32,
    ])));
);
thread_local!(
    static primes_9: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([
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
#[derive(TypeTraits, CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(56)]
pub struct std_unordered_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____ { #[offset(0)] #[byte_size(56)] pub __base : std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_ , }
impl std_unordered_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____ { pub  fn constructor_1(this: Ptr<Self>, ) { { temporary!(__tmp_1: Value<std_hash_std_type_index_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_2: Value<std_equal_to_std_type_index_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_3: Value<CxxAllocator<(Value<std_type_index>, Value<std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::constructor_1(field_ptr!(this, __base), 0_usize , LvalueRef::bind(temporary!(__tmp_1 = Rc::new(RefCell::new(<std_hash_std_type_index_ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_2 = Rc::new(RefCell::new(<std_equal_to_std_type_index_ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_3 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) } ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub fn operator_index_4 ( this: LvalueRef<Self> , key: RvalueRef<std_type_index >, ) -> LvalueRef<std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__ > { let this = this.as_pointer(); let key = key.as_pointer(); let mut code : usize =   { std_hash_std_type_index_ :: operator_call ( LvalueRef::bind(field_ptr!(field_ptr!(this , __base) , hash_) ) , LvalueRef ::bind ( (key ).clone() ) , ) }   ;
;
;
let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____ > =   { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::__find_91_class_std_type_index ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , code , ) }   ;
;
;
if ( node ).is_null() { { temporary!(__tmp_4: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));node =   { temporary!(__tmp_4 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::__new_77_struct_std___cpp2rust_mapped_class_std_type_index ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_4.as_pointer() ) , RvalueRef ::bind ( (key ).clone() ) , ) }   } ;
  { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (node ).clone() , code , Ptr::<std___cpp2rust_hash_link>::null() , ) }   ;
} return LvalueRef ::bind ( ((*node .upgrade().deref()) . value ).1 .as_pointer() ) ;
} pub fn at_5 ( this: LvalueRef<Self> , key: LvalueRef<Const<std_type_index >>, ) -> LvalueRef<std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__ > { let this = this.as_pointer(); let key = key.const_cast(); let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____ > =   { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::__find_91_class_std_type_index ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) ,   { std_hash_std_type_index_ :: operator_call ( LvalueRef::bind(field_ptr!(field_ptr!(this , __base) , hash_) ) , LvalueRef ::bind ( (key ).clone() ) , ) }   , ) }   ;
;
;
if ( node ).is_null() {   { throwing___throw_out_of_range_13 ( Ptr::<i8 >::from_string_literal(b"unordered_map::at" ) , ) }   ;
} return LvalueRef ::bind ( ((*node .upgrade().deref()) . value ).1 .as_pointer() ) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_unordered_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::constructor_15(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise)]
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
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_logic_error>>) {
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
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_logic_error>) {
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
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field_ref!(this, __what).decay();
    }
}
impl Destructible for std_logic_error {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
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
        std_logic_error::constructor_3(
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
        std_logic_error::constructor_4(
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
        std_logic_error::constructor_3(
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
        std_logic_error::constructor_4(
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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_Registry_Entry_ {}
impl std_default_delete_Registry_Entry_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<Registry_Entry>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(8usize > 0_usize, "sizeof(T) > 0");;
        {
            let __p = (p).clone();
            if !__p.is_null() {
                let __p = __p.clone();
                let __f = __p.with(|__s| __s.__vptr).get().__delete;
                __f(__p);
            }
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_Widget_Impl_ {}
impl std_default_delete_Widget_Impl_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<Widget_Impl>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(4usize > 0_usize, "sizeof(T) > 0");;
        p.delete();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_Registry_Typed_std_basic_string_char___ {}
impl std_default_delete_Registry_Typed_std_basic_string_char___ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        mut p: Ptr<Registry_Typed_std_basic_string_char__>,
    ) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(40usize > 0_usize, "sizeof(T) > 0");;
        {
            let __p = (p).clone();
            if !__p.is_null() {
                let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
                let __f = __p.with(|__s| __s.__vptr).get().__delete;
                __f(__p);
            }
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_Registry_Typed_int__ {}
impl std_default_delete_Registry_Typed_int__ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<Registry_Typed_int_>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(16usize > 0_usize, "sizeof(T) > 0");;
        {
            let __p = (p).clone();
            if !__p.is_null() {
                let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
                let __f = __p.with(|__s| __s.__vptr).get().__delete;
                __f(__p);
            }
        };
    }
}
impl std___unique_ptr_data_Registry_Entry_ptr__std_default_delete_Registry_Entry___true_ {
    pub fn constructor_4_1(
        this: Ptr<Self>,
        mut p: Ptr<Registry_Entry>,
        _a1: LvalueRef<
            std___unique_ptr_data_Registry_Entry_ptr__std_default_delete_Registry_Entry___true_,
        >,
        _a2: TrueType,
    ) {
        let _a1 = _a1.as_pointer();
        let _a2: Value<TrueType> = Rc::new(RefCell::new(_a2));
        field!(this, pointer_).write((p).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_Registry_Entry_ptr__std_default_delete_Registry_Entry___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<Registry_Entry>,
}
impl std___unique_ptr_data_Registry_Entry_ptr__std_default_delete_Registry_Entry___true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<Registry_Entry>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_Registry_Entry_> =
            Rc::new(RefCell::new(<std_default_delete_Registry_Entry_>::default()));
        std_default_delete_Registry_Entry_::operator_call(
            LvalueRef::bind(deleter.as_pointer()),
            (p).clone(),
        );
    }
    pub fn __reset(this: LvalueRef<Self>, mut p: Ptr<Registry_Entry>) {
        let this = this.as_pointer();
        let mut old: Ptr<Registry_Entry> = field!(this, pointer_).cloned();
        field!(this, pointer_).write((p).clone());
        if !((old).is_null()) {
            {
                std___unique_ptr_data_Registry_Entry_ptr__std_default_delete_Registry_Entry___true_::__destroy ( LvalueRef::bind(this.clone()) , (old ).clone() , )
            };
        }
    }
    pub fn __assign_8_struct_Registry_Typed_class_std_basic_string_char____ptr_struct_std_default_delete_struct_Registry_Typed_class_std_basic_string_char______1(
        this: LvalueRef<Self>,
        mut p: Ptr<Registry_Entry>,
        _a1: LvalueRef<std___unique_ptr_data_Registry_Typed_std_basic_string_char___ptr__std_default_delete_Registry_Typed_std_basic_string_char_____true_ >,
    ) {
        let this = this.as_pointer();
        let _a1 = _a1.as_pointer();
        {
            std___unique_ptr_data_Registry_Entry_ptr__std_default_delete_Registry_Entry___true_::__reset ( LvalueRef::bind(this.clone()) , (p ).clone() , )
        };
    }
    pub fn __assign_8_struct_Registry_Typed_int__ptr_struct_std_default_delete_struct_Registry_Typed_int____1(
        this: LvalueRef<Self>,
        mut p: Ptr<Registry_Entry>,
        _a1: LvalueRef<std___unique_ptr_data_Registry_Typed_int__ptr__std_default_delete_Registry_Typed_int____true_ >,
    ) {
        let this = this.as_pointer();
        let _a1 = _a1.as_pointer();
        {
            std___unique_ptr_data_Registry_Entry_ptr__std_default_delete_Registry_Entry___true_::__reset ( LvalueRef::bind(this.clone()) , (p ).clone() , )
        };
    }
}
impl Default
    for std___unique_ptr_data_Registry_Entry_ptr__std_default_delete_Registry_Entry___true_
{
    fn default() -> Self {
        {
            std___unique_ptr_data_Registry_Entry_ptr__std_default_delete_Registry_Entry___true_ {
                pointer_: Ptr::<Registry_Entry>::null(),
            }
        }
    }
}
impl std___unique_ptr_data_Widget_Impl_ptr__std_default_delete_Widget_Impl___true_ {
    pub fn constructor_4_1(
        this: Ptr<Self>,
        mut p: Ptr<Widget_Impl>,
        _a1: LvalueRef<
            std___unique_ptr_data_Widget_Impl_ptr__std_default_delete_Widget_Impl___true_,
        >,
        _a2: TrueType,
    ) {
        let _a1 = _a1.as_pointer();
        let _a2: Value<TrueType> = Rc::new(RefCell::new(_a2));
        field!(this, pointer_).write((p).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_Widget_Impl_ptr__std_default_delete_Widget_Impl___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<Widget_Impl>,
}
impl std___unique_ptr_data_Widget_Impl_ptr__std_default_delete_Widget_Impl___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<Widget_Impl>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<Widget_Impl>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_Widget_Impl_> =
            Rc::new(RefCell::new(<std_default_delete_Widget_Impl_>::default()));
        std_default_delete_Widget_Impl_::operator_call(
            LvalueRef::bind(deleter.as_pointer()),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_Registry_Typed_std_basic_string_char___ptr__std_default_delete_Registry_Typed_std_basic_string_char_____true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<Registry_Typed_std_basic_string_char__>,
}
impl std___unique_ptr_data_Registry_Typed_std_basic_string_char___ptr__std_default_delete_Registry_Typed_std_basic_string_char_____true_ { pub  fn constructor_2(this: Ptr<Self>, mut p: Ptr< Registry_Typed_std_basic_string_char__ > , ) { field!(this, pointer_).write((p ).clone() ); } pub fn __destroy ( this: LvalueRef<Self> , mut p : Ptr< Registry_Typed_std_basic_string_char__ > , ) { let this = this.as_pointer(); let deleter : Value<std_default_delete_Registry_Typed_std_basic_string_char___ > = Rc::new(RefCell::new(<std_default_delete_Registry_Typed_std_basic_string_char___ >::default() )) ;
;
;
std_default_delete_Registry_Typed_std_basic_string_char___ :: operator_call ( LvalueRef::bind(deleter .as_pointer() ) , (p ).clone() , ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_Registry_Typed_int__ptr__std_default_delete_Registry_Typed_int____true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<Registry_Typed_int_>,
}
impl std___unique_ptr_data_Registry_Typed_int__ptr__std_default_delete_Registry_Typed_int____true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<Registry_Typed_int_>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<Registry_Typed_int_>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_Registry_Typed_int__> = Rc::new(RefCell::new(
            <std_default_delete_Registry_Typed_int__>::default(),
        ));
        std_default_delete_Registry_Typed_int__::operator_call(
            LvalueRef::bind(deleter.as_pointer()),
            (p).clone(),
        );
    }
}
impl std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__ {
    pub fn construct(this: Ptr<Self>) {
        field!(this, data_).write(<std___unique_ptr_data_Registry_Entry_ptr__std_default_delete_Registry_Entry___true_ >::default() );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_Registry_Entry_ptr__std_default_delete_Registry_Entry___true_,
}
impl std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__ {
    pub fn constructor_6(
        this: Ptr<Self>,
        other: RvalueRef<std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__>,
    ) {
        let other = other.as_pointer();
        std___unique_ptr_data_Registry_Entry_ptr__std_default_delete_Registry_Entry___true_::constructor_4_1(field_ptr!(this, data_),   { std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__::release ( LvalueRef::bind((other ).clone()) , ) }   , LvalueRef::bind(field_ptr!(other , data_) ), TrueType ) ;
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Registry_Entry> {
        let this = this.const_cast();
        return LvalueRef::bind(field!(field!(this, data_), pointer_).cloned());
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<Registry_Entry> {
        let this = this.const_cast();
        return field!(field!(this, data_), pointer_).cloned();
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<Registry_Entry> {
        let this = this.as_pointer();
        let mut p: Ptr<Registry_Entry> = field!(field!(this, data_), pointer_).cloned();
        field!(field!(this, data_), pointer_).write(Ptr::<Registry_Entry>::null());
        return p;
    }
    pub fn operator_assign_12_struct_Registry_Typed_class_std_basic_string_char____struct_std_default_delete_struct_Registry_Typed_class_std_basic_string_char_____(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unique_ptr_Registry_Typed_std_basic_string_char____std_default_delete_Registry_Typed_std_basic_string_char____ >,
    ) -> LvalueRef<std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            std___unique_ptr_data_Registry_Entry_ptr__std_default_delete_Registry_Entry___true_::__assign_8_struct_Registry_Typed_class_std_basic_string_char____ptr_struct_std_default_delete_struct_Registry_Typed_class_std_basic_string_char______1 ( LvalueRef::bind(field_ptr!(this , data_) ) , (  { std_unique_ptr_Registry_Typed_std_basic_string_char____std_default_delete_Registry_Typed_std_basic_string_char____::release ( LvalueRef::bind((other ).clone()) , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) , LvalueRef ::bind ( field_ptr!(other , data_) ) , )
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_assign_12_struct_Registry_Typed_int__struct_std_default_delete_struct_Registry_Typed_int___(
        this: LvalueRef<Self>,
        other: RvalueRef<
            std_unique_ptr_Registry_Typed_int___std_default_delete_Registry_Typed_int___,
        >,
    ) -> LvalueRef<std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            std___unique_ptr_data_Registry_Entry_ptr__std_default_delete_Registry_Entry___true_::__assign_8_struct_Registry_Typed_int__ptr_struct_std_default_delete_struct_Registry_Typed_int____1 ( LvalueRef::bind(field_ptr!(this , data_) ) , (  { std_unique_ptr_Registry_Typed_int___std_default_delete_Registry_Typed_int___::release ( LvalueRef::bind((other ).clone()) , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) , LvalueRef ::bind ( field_ptr!(other , data_) ) , )
        };
        return LvalueRef::bind((this).clone());
    }
}
impl Destructible for std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if !((field!(field!(this, data_), pointer_).cloned()).is_null()) {
            {
                std___unique_ptr_data_Registry_Entry_ptr__std_default_delete_Registry_Entry___true_::__destroy ( LvalueRef::bind(field_ptr!(this , data_) ) , field!(field!(this , data_), pointer_).cloned() , )
            };
        }
        field!(field!(this, data_), pointer_).write(Ptr::<Registry_Entry>::null());
    }
}
impl std_unique_ptr_Widget_Impl__std_default_delete_Widget_Impl__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<Widget_Impl>) {
        std___unique_ptr_data_Widget_Impl_ptr__std_default_delete_Widget_Impl___true_::constructor_2(field_ptr!(this, data_), (p ).clone() ) ;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_Widget_Impl__std_default_delete_Widget_Impl__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_Widget_Impl_ptr__std_default_delete_Widget_Impl___true_,
}
impl std_unique_ptr_Widget_Impl__std_default_delete_Widget_Impl__ {
    pub fn constructor_6(
        this: Ptr<Self>,
        other: RvalueRef<std_unique_ptr_Widget_Impl__std_default_delete_Widget_Impl__>,
    ) {
        let other = other.as_pointer();
        std___unique_ptr_data_Widget_Impl_ptr__std_default_delete_Widget_Impl___true_::constructor_4_1(field_ptr!(this, data_),   { std_unique_ptr_Widget_Impl__std_default_delete_Widget_Impl__::release ( LvalueRef::bind((other ).clone()) , ) }   , LvalueRef::bind(field_ptr!(other , data_) ), TrueType ) ;
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<Widget_Impl> {
        let this = this.const_cast();
        return field!(field!(this, data_), pointer_).cloned();
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<Widget_Impl> {
        let this = this.as_pointer();
        let mut p: Ptr<Widget_Impl> = field!(field!(this, data_), pointer_).cloned();
        field!(field!(this, data_), pointer_).write(Ptr::<Widget_Impl>::null());
        return p;
    }
}
impl Destructible for std_unique_ptr_Widget_Impl__std_default_delete_Widget_Impl__ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if !((field!(field!(this, data_), pointer_).cloned()).is_null()) {
            {
                std___unique_ptr_data_Widget_Impl_ptr__std_default_delete_Widget_Impl___true_::__destroy ( LvalueRef::bind(field_ptr!(this , data_) ) , field!(field!(this , data_), pointer_).cloned() , )
            };
        }
        field!(field!(this, data_), pointer_).write(Ptr::<Widget_Impl>::null());
    }
}
impl std_unique_ptr_Registry_Typed_std_basic_string_char____std_default_delete_Registry_Typed_std_basic_string_char____ { pub  fn constructor_3_1(this: Ptr<Self>, mut p: Ptr< Registry_Typed_std_basic_string_char__ > , ) { std___unique_ptr_data_Registry_Typed_std_basic_string_char___ptr__std_default_delete_Registry_Typed_std_basic_string_char_____true_::constructor_2(field_ptr!(this, data_), (p ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_Registry_Typed_std_basic_string_char____std_default_delete_Registry_Typed_std_basic_string_char____ { #[offset(0)] #[byte_size(8)] data_ : std___unique_ptr_data_Registry_Typed_std_basic_string_char___ptr__std_default_delete_Registry_Typed_std_basic_string_char_____true_ , }
impl std_unique_ptr_Registry_Typed_std_basic_string_char____std_default_delete_Registry_Typed_std_basic_string_char____ { pub fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> Ptr< Registry_Typed_std_basic_string_char__ > { let this = this.const_cast(); return field!(field!(this , data_), pointer_).cloned() ;
} pub fn release ( this: LvalueRef<Self> , ) -> Ptr< Registry_Typed_std_basic_string_char__ > { let this = this.as_pointer(); let mut p : Ptr< Registry_Typed_std_basic_string_char__ > = field!(field!(this , data_), pointer_).cloned() ;
;
;
field!(field!(this , data_), pointer_) .write( Ptr::<Registry_Typed_std_basic_string_char__>::null() ) ;
return p ;
} }
impl Destructible for std_unique_ptr_Registry_Typed_std_basic_string_char____std_default_delete_Registry_Typed_std_basic_string_char____ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); if ! ( ( field!(field!(this , data_), pointer_).cloned() ).is_null() ) {   { std___unique_ptr_data_Registry_Typed_std_basic_string_char___ptr__std_default_delete_Registry_Typed_std_basic_string_char_____true_::__destroy ( LvalueRef::bind(field_ptr!(this , data_) ) , field!(field!(this , data_), pointer_).cloned() , ) }   ;
} field!(field!(this , data_), pointer_) .write( Ptr::<Registry_Typed_std_basic_string_char__>::null() ) ;
} }
impl std_unique_ptr_Registry_Typed_int___std_default_delete_Registry_Typed_int___ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<Registry_Typed_int_>) {
        std___unique_ptr_data_Registry_Typed_int__ptr__std_default_delete_Registry_Typed_int____true_::constructor_2(field_ptr!(this, data_), (p ).clone() ) ;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_Registry_Typed_int___std_default_delete_Registry_Typed_int___ { #[offset(0)] #[byte_size(8)] data_ : std___unique_ptr_data_Registry_Typed_int__ptr__std_default_delete_Registry_Typed_int____true_ , }
impl std_unique_ptr_Registry_Typed_int___std_default_delete_Registry_Typed_int___ {
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<Registry_Typed_int_> {
        let this = this.const_cast();
        return field!(field!(this, data_), pointer_).cloned();
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<Registry_Typed_int_> {
        let this = this.as_pointer();
        let mut p: Ptr<Registry_Typed_int_> = field!(field!(this, data_), pointer_).cloned();
        field!(field!(this, data_), pointer_).write(Ptr::<Registry_Typed_int_>::null());
        return p;
    }
}
impl Destructible for std_unique_ptr_Registry_Typed_int___std_default_delete_Registry_Typed_int___ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if !((field!(field!(this, data_), pointer_).cloned()).is_null()) {
            {
                std___unique_ptr_data_Registry_Typed_int__ptr__std_default_delete_Registry_Typed_int____true_::__destroy ( LvalueRef::bind(field_ptr!(this , data_) ) , field!(field!(this , data_), pointer_).cloned() , )
            };
        }
        field!(field!(this, data_), pointer_).write(Ptr::<Registry_Typed_int_>::null());
    }
}
pub fn make_unique_15(
    __return: Ptr< std_unique_ptr_Registry_Typed_std_basic_string_char____std_default_delete_Registry_Typed_std_basic_string_char____ >,
    args_0: RvalueRef<i32>,
    args_1: RvalueRef<i8>,
) {
    let args_0 = args_0.as_pointer();
    let args_1 = args_1.as_pointer();
    std_unique_ptr_Registry_Typed_std_basic_string_char____std_default_delete_Registry_Typed_std_basic_string_char____::constructor_3_1(__return.clone(), { let __p = Ptr::alloc(<Registry_Typed_std_basic_string_char__  as ZeroInitialization>::zero_init()); Registry_Typed_std_basic_string_char__::constructor_1_1(__p.clone(), RvalueRef::bind((args_0 ).clone() ), RvalueRef::bind((args_1 ).clone() )) ;
__p } ) ;
    return;
}
pub fn make_unique_16(
    __return: Ptr<std_unique_ptr_Registry_Typed_int___std_default_delete_Registry_Typed_int___>,
    args: RvalueRef<i32>,
) {
    let args = args.as_pointer();
    std_unique_ptr_Registry_Typed_int___std_default_delete_Registry_Typed_int___::constructor_3_1(
        __return.clone(),
        {
            let __p = Ptr::alloc(<Registry_Typed_int_ as ZeroInitialization>::zero_init());
            Registry_Typed_int_::constructor_1_1(__p.clone(), RvalueRef::bind((args).clone()));
            __p
        },
    );
    return;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_type_index {
    #[offset(0)]
    #[byte_size(8)]
    info_: Ptr<std_type_info>,
}
impl std_type_index {
    pub fn constructor_1(this: Ptr<Self>, info: LvalueRef<Const<std_type_info>>) {
        let info = info.const_cast();
        field!(this, info_).write((info).clone());
    }
    pub fn name(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return { std_type_info::name(LvalueRef::bind(field!(this, info_).cloned())) };
    }
    pub fn hash_code(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return { std_type_info::hash_code(LvalueRef::bind(field!(this, info_).cloned())) };
    }
    pub fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_index>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return {
            std_type_info::operator_eq(
                LvalueRef::bind(field!(this, info_).cloned()),
                LvalueRef::bind(field!(other, info_).cloned()),
            )
        };
    }
    pub fn operator_ne(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_index>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return {
            std_type_info::operator_ne(
                LvalueRef::bind(field!(this, info_).cloned()),
                LvalueRef::bind(field!(other, info_).cloned()),
            )
        };
    }
    pub fn operator_lt(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_index>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return {
            std_type_info::before(
                LvalueRef::bind(field!(this, info_).cloned()),
                LvalueRef::bind(field!(other, info_).cloned()),
            )
        };
    }
    pub fn operator_gt(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_index>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return {
            std_type_info::before(
                LvalueRef::bind(field!(other, info_).cloned()),
                LvalueRef::bind(field!(this, info_).cloned()),
            )
        };
    }
    pub fn operator_le(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_index>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return !({
            std_type_info::before(
                LvalueRef::bind(field!(other, info_).cloned()),
                LvalueRef::bind(field!(this, info_).cloned()),
            )
        });
    }
    pub fn operator_ge(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_index>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return !({
            std_type_info::before(
                LvalueRef::bind(field!(this, info_).cloned()),
                LvalueRef::bind(field!(other, info_).cloned()),
            )
        });
    }
}
impl InplaceFunction_int__int___48_ {
    pub fn constructor_2_1(this: Ptr<Self>, f: RvalueRef<FnPtr<fn(i32) -> i32>>) {
        let f = f.as_pointer();
        field!(this, buffer_).write((0..48).map(|_| 0_u8).collect::<Box<[u8]>>());
        field!(this, invoke_).write(FnPtr::<fn(AnyPtr, RvalueRef<i32>) -> i32>::null());
        field!(this, manage_).write(FnPtr::<fn(AnyPtr, AnyPtr, i32)>::null());
        const _: () = assert!(8usize <= (48_u64 as usize), "sizeof(D) <= Size");;
        {
            let __p = ((array_field_ptr!(this, buffer_)).to_any())
                .reinterpret_cast::<FnPtr<fn(i32) -> i32>>();
            (__p.clone()).write((*f.upgrade().deref()).move_from());
            __p
        };
        let __rhs = FnPtr::<fn(AnyPtr, RvalueRef<i32>) -> i32>::new(
            |mut p: AnyPtr, args: RvalueRef<i32>| -> i32 {
                {
                    let args = args.as_pointer();
                    return {
                        ({
                            (*p.reinterpret_cast::<FnPtr<fn(i32) -> i32>>()
                                .upgrade()
                                .deref())
                            .clone()
                        })
                        .call(args.read())
                    };
                }
            },
        );
        field!(this, invoke_).write(__rhs);
        let __rhs = FnPtr::<fn(AnyPtr, AnyPtr, i32)>::new(
            |mut to: AnyPtr, mut from: AnyPtr, mut op: i32| {
                if op == 0 {
                    {
                        let __p = (to).reinterpret_cast::<FnPtr<fn(i32) -> i32>>();
                        (__p.clone()).write(
                            (*from
                                .reinterpret_cast::<FnPtr<fn(i32) -> i32>>()
                                .upgrade()
                                .deref())
                            .copy_from(),
                        );
                        __p
                    };
                } else {
                }
            },
        );
        field!(this, manage_).write(__rhs);
    }
}
impl InplaceFunction_int__int___48_ {
    pub fn constructor_2_2(this: Ptr<Self>, f: RvalueRef<FnPtr<fn(i32) -> i32>>) {
        let f = f.as_pointer();
        field!(this, buffer_).write((0..48).map(|_| 0_u8).collect::<Box<[u8]>>());
        field!(this, invoke_).write(FnPtr::<fn(AnyPtr, RvalueRef<i32>) -> i32>::null());
        field!(this, manage_).write(FnPtr::<fn(AnyPtr, AnyPtr, i32)>::null());
        const _: () = assert!(32usize <= (48_u64 as usize), "sizeof(D) <= Size");;
        {
            let __p = ((array_field_ptr!(this, buffer_)).to_any())
                .reinterpret_cast::<FnPtr<fn(i32) -> i32>>();
            (__p.clone()).write((*f.upgrade().deref()).move_from());
            __p
        };
        let __rhs = FnPtr::<fn(AnyPtr, RvalueRef<i32>) -> i32>::new(
            |mut p: AnyPtr, args: RvalueRef<i32>| -> i32 {
                {
                    let args = args.as_pointer();
                    return {
                        ({
                            (*p.reinterpret_cast::<FnPtr<fn(i32) -> i32>>()
                                .upgrade()
                                .deref())
                            .clone()
                        })
                        .call(args.read())
                    };
                }
            },
        );
        field!(this, invoke_).write(__rhs);
        let __rhs = FnPtr::<fn(AnyPtr, AnyPtr, i32)>::new(
            |mut to: AnyPtr, mut from: AnyPtr, mut op: i32| {
                if op == 0 {
                    {
                        let __p = (to).reinterpret_cast::<FnPtr<fn(i32) -> i32>>();
                        (__p.clone()).write({
                            (*from
                                .reinterpret_cast::<FnPtr<fn(i32) -> i32>>()
                                .upgrade()
                                .deref())
                            .copy_from()
                        });
                        __p
                    };
                } else {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(
                        to.reinterpret_cast::<FnPtr<fn(i32) -> i32>>(),
                    ));
                }
            },
        );
        field!(this, manage_).write(__rhs);
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(64)]
pub struct InplaceFunction_int__int___48_ {
    #[offset(0)]
    #[byte_size(48)]
    #[array_len(48)]
    buffer_: Box<[u8]>,
    #[offset(48)]
    #[byte_size(8)]
    invoke_: FnPtr<fn(AnyPtr, RvalueRef<i32>) -> i32>,
    #[offset(56)]
    #[byte_size(8)]
    manage_: FnPtr<fn(AnyPtr, AnyPtr, i32)>,
}
impl InplaceFunction_int__int___48_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_3(this: Ptr<Self>, o: LvalueRef<Const<InplaceFunction_int__int___48_>>) {
        let o = o.const_cast();
        field!(this, buffer_).write((0..48).map(|_| 0_u8).collect::<Box<[u8]>>());
        field!(this, invoke_).write(field!(o, invoke_).cloned());
        field!(this, manage_).write(field!(o, manage_).cloned());
        if !(field!(this, manage_).cloned()).is_null() {
            {
                field!(this, manage_).cloned().call(
                    (array_field_ptr!(this, buffer_)).to_any(),
                    (array_field_ptr!(o, buffer_)).to_any(),
                    0,
                )
            };
        }
    }
    pub fn copy_assign(
        this: LvalueRef<Self>,
        o: ParameterObject<InplaceFunction_int__int___48_>,
    ) -> LvalueRef<InplaceFunction_int__int___48_> {
        let o = o.as_pointer();
        let this = this.as_pointer();
        {
            <InplaceFunction_int__int___48_ as Destructible>::destroy(LvalueRef::bind(this.clone()))
        };
        {
            let __p = ((this).to_any()).reinterpret_cast::<InplaceFunction_int__int___48_>();
            InplaceFunction_int__int___48_::constructor_3(
                __p.clone(),
                LvalueRef::bind((o).clone()),
            );
            __p
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_call(this: LvalueRef<Self>, args: i32) -> i32 {
        let this = this.as_pointer();
        let args: Value<i32> = Rc::new(RefCell::new(args));
        return {
            field!(this, invoke_).cloned().call(
                (array_field_ptr!(this, buffer_)).to_any(),
                RvalueRef::bind(args.as_pointer()),
            )
        };
    }
}
impl Destructible for InplaceFunction_int__int___48_ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if !(field!(this, manage_).cloned()).is_null() {
            {
                field!(this, manage_).cloned().call(
                    (array_field_ptr!(this, buffer_)).to_any(),
                    AnyPtr::default(),
                    1,
                )
            };
        }
    }
}
impl CopyAssignable for InplaceFunction_int__int___48_ {
    fn copy_assign(this: LvalueRef<Self>, src: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        object!(
            __o,
            InplaceFunction_int__int___48_::constructor_3(LvalueRef::bind(src.const_cast()))
        );
        InplaceFunction_int__int___48_::copy_assign(
            this.clone(),
            ParameterObject::bind(Ptr::clone(&__o.as_pointer())),
        );
        this
    }
}
impl MoveAssignable for InplaceFunction_int__int___48_ {
    fn move_assign(this: LvalueRef<Self>, src: RvalueRef<Self>) -> LvalueRef<Self> {
        object!(
            __o,
            InplaceFunction_int__int___48_::constructor_3(LvalueRef::bind(src.as_pointer()))
        );
        InplaceFunction_int__int___48_::copy_assign(
            this.clone(),
            ParameterObject::bind(Ptr::clone(&__o.as_pointer())),
        );
        this
    }
}
impl Default for InplaceFunction_int__int___48_ {
    fn default() -> Self {
        {
            InplaceFunction_int__int___48_ {
                buffer_: (0..48).map(|_| 0_u8).collect::<Box<[u8]>>(),
                invoke_: FnPtr::<fn(AnyPtr, RvalueRef<i32>) -> i32>::null(),
                manage_: FnPtr::<fn(AnyPtr, AnyPtr, i32)>::null(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(48)]
pub struct InplaceFunction_void_____32_ {
    #[offset(0)]
    #[byte_size(32)]
    #[array_len(32)]
    buffer_: Box<[u8]>,
    #[offset(32)]
    #[byte_size(8)]
    invoke_: FnPtr<fn(AnyPtr)>,
    #[offset(40)]
    #[byte_size(8)]
    manage_: FnPtr<fn(AnyPtr, AnyPtr, i32)>,
}
impl InplaceFunction_void_____32_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !(field!(this, invoke_).cloned()).is_null();
    }
}
impl Destructible for InplaceFunction_void_____32_ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if !(field!(this, manage_).cloned()).is_null() {
            {
                field!(this, manage_).cloned().call(
                    (array_field_ptr!(this, buffer_)).to_any(),
                    AnyPtr::default(),
                    1,
                )
            };
        }
    }
}
impl Default for InplaceFunction_void_____32_ {
    fn default() -> Self {
        {
            InplaceFunction_void_____32_ {
                buffer_: (0..32).map(|_| 0_u8).collect::<Box<[u8]>>(),
                invoke_: FnPtr::<fn(AnyPtr)>::null(),
                manage_: FnPtr::<fn(AnyPtr, AnyPtr, i32)>::null(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct Hook {
    #[offset(0)]
    #[byte_size(8)]
    pub prev: Ptr<Hook>,
    #[offset(8)]
    #[byte_size(8)]
    pub next: Ptr<Hook>,
}
impl Hook {
    pub fn unlink(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(field!(this, prev).cloned(), next).write(field!(this, next).cloned());
        field!(field!(this, next).cloned(), prev).write(field!(this, prev).cloned());
        let __rhs = {
            field!(this, next).write((this).clone());
            field!(this, next).cloned()
        };
        field!(this, prev).write(__rhs);
    }
    pub fn before(this: LvalueRef<Self>, h: LvalueRef<Hook>) {
        let this = this.as_pointer();
        let h = h.as_pointer();
        field!(this, prev).write(field!(h, prev).cloned());
        field!(this, next).write((h).clone());
        field!(field!(h, prev).cloned(), next).write((this).clone());
        field!(h, prev).write((this).clone());
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, prev).write((this).clone());
        field!(this, next).write((this).clone());
    }
}
impl Destructible for Hook {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        {
            Hook::unlink(LvalueRef::bind(this.clone()))
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct Task {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: Hook,
    #[offset(16)]
    #[byte_size(32)]
    pub name: Vec<i8>,
    #[offset(48)]
    pub priority: i32,
}
impl Task {
    pub fn constructor_1(this: Ptr<Self>, n: ParameterObject<Vec<i8>>, mut p: i32) {
        let n = n.as_pointer();
        Hook::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(this, name).write(n.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, name)));
            }
        });
        field!(this, priority).write(p);
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<Task>) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write(field_ptr!(_a0, __base).with(Clone::clone));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(this, name).write(field!(_a0, name).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, name)));
            }
        });
        field!(this, priority).write({ (*_a0.upgrade().deref()).priority });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct TaskList_iterator {
    #[offset(0)]
    #[byte_size(8)]
    pub h: Ptr<Hook>,
}
impl TaskList_iterator {
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Task> {
        let this = this.const_cast();
        return LvalueRef::bind(
            (field!(this, h).cloned()).derived_ptr::<Task>(offset_of_field!(Task, __base)),
        );
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<Task> {
        let this = this.const_cast();
        return (field!(this, h).cloned())
            .map_non_null(|__p| __p.derived_ptr::<Task>(offset_of_field!(Task, __base)));
    }
    pub fn operator_inc_3(this: LvalueRef<Self>) -> LvalueRef<TaskList_iterator> {
        let this = this.as_pointer();
        field!(this, h).write(field!(field!(this, h).cloned(), next).cloned());
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_4(this: LvalueRef<Self>, mut _a0: i32) -> TaskList_iterator {
        let this = this.as_pointer();
        let mut c: TaskList_iterator = (*this.upgrade().deref()).clone();
        TaskList_iterator::operator_inc_3(LvalueRef::bind((this).clone()));
        return c;
    }
    pub fn operator_dec(this: LvalueRef<Self>) -> LvalueRef<TaskList_iterator> {
        let this = this.as_pointer();
        field!(this, h).write(field!(field!(this, h).cloned(), prev).cloned());
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_eq(this: LvalueRef<Const<Self>>, mut o: TaskList_iterator) -> bool {
        let this = this.const_cast();
        return { field!(this, h).cloned() } == { (o.h).clone() };
    }
    pub fn operator_ne(this: LvalueRef<Const<Self>>, mut o: TaskList_iterator) -> bool {
        let this = this.const_cast();
        return { field!(this, h).cloned() } != { (o.h).clone() };
    }
}
impl IteratorTraits for TaskList_iterator {
    type DifferenceType = isize;
    type ValueType = Task;
    type Pointer = Ptr<Task>;
    type Reference = LvalueRef<Task>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
#[byte_size(16)]
pub struct TaskList {
    #[offset(0)]
    #[byte_size(16)]
    head_: Hook,
}
impl TaskList {
    pub fn push(this: LvalueRef<Self>, t: LvalueRef<Task>) {
        let this = this.as_pointer();
        let t = t.as_pointer();
        let it: Value<TaskList_iterator> = Rc::new(RefCell::new({
            TaskList::begin(LvalueRef::bind(this.clone()))
        }));
        'loop_: while ({
            TaskList_iterator::operator_ne(LvalueRef::bind(it.as_pointer()), {
                TaskList::end(LvalueRef::bind(this.clone()))
            })
        }) && ({
            field!(
                { TaskList_iterator::operator_arrow(LvalueRef::bind(it.as_pointer()),) },
                priority
            )
            .read()
        } >= { field!(t, priority).read() })
        {
            TaskList_iterator::operator_inc_3(LvalueRef::bind(it.as_pointer()));
        }
        ({
            Hook::before(
                LvalueRef::bind(field_ptr!(t, __base)),
                LvalueRef::bind({ (*it.borrow()).h.clone() }),
            )
        });
    }
    pub fn begin(this: LvalueRef<Self>) -> TaskList_iterator {
        let this = this.as_pointer();
        return TaskList_iterator {
            h: field!(field!(this, head_), next).cloned(),
        };
    }
    pub fn end(this: LvalueRef<Self>) -> TaskList_iterator {
        let this = this.as_pointer();
        return TaskList_iterator {
            h: (field_ptr!(this, head_)),
        };
    }
    pub fn constructor_1(this: Ptr<Self>) {
        Hook::constructor_1(field_ptr!(this, head_));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, head_)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Expr_Vec_ {}
impl Expr_Vec_ {
    pub fn self_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Vec_>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            ((this).clone()).derived_ptr::<Vec_>(offset_of_field!(Vec_, __base)),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Expr_Binary_Vec__Vec__std_multiplies_void___ {}
impl Expr_Binary_Vec__Vec__std_multiplies_void___ {
    pub fn self_(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<Binary_Vec__Vec__std_multiplies_void__>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            ((this).clone()).derived_ptr::<Binary_Vec__Vec__std_multiplies_void__>(
                offset_of_field!(Binary_Vec__Vec__std_multiplies_void__, __base),
            ),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Expr_Binary_Vec__Binary_Vec__Vec__std_multiplies_void____std_plus_void___ {}
impl Expr_Binary_Vec__Binary_Vec__Vec__std_multiplies_void____std_plus_void___ {
    pub fn self_(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<Binary_Vec__Binary_Vec__Vec__std_multiplies_void____std_plus_void__>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            ((this).clone())
                .derived_ptr::<Binary_Vec__Binary_Vec__Vec__std_multiplies_void____std_plus_void__>(
                    offset_of_field!(
                        Binary_Vec__Binary_Vec__Vec__std_multiplies_void____std_plus_void__,
                        __base
                    ),
                ),
        );
    }
}
impl Vec_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        e: LvalueRef<
            Const<Expr_Binary_Vec__Binary_Vec__Vec__std_multiplies_void____std_plus_void___>,
        >,
    ) {
        let e = e.const_cast();
        field!(this, __base).write(<Expr_Vec_>::default());
        CxxVector::construct(field_ptr!(this, v), (3_usize,));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, v)));
            }
        });
        {
            let mut i: usize = 0_usize;
            'loop_: while i < 3_usize {
                'for_body: {
                    let __rhs = {
                        Binary_Vec__Binary_Vec__Vec__std_multiplies_void____std_plus_void__ :: operator_index ( LvalueRef::bind((  { Expr_Binary_Vec__Binary_Vec__Vec__std_multiplies_void____std_plus_void___::self_ ( LvalueRef::bind((e ).clone()) , ) }   ).const_cast() ) , i , )
                    };
                    ({ ((*this.upgrade().deref()).v).element(i) }).write(__rhs);
                }
                i.prefix_inc();
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct Vec_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: Expr_Vec_,
    #[offset(0)]
    #[byte_size(24)]
    pub v: CxxVector<f64>,
}
impl Vec_ {
    pub fn constructor_1(this: Ptr<Self>, l: ParameterObject<CxxInitializerList<f64>>) {
        let l = l.as_pointer();
        field!(this, __base).write(<Expr_Vec_>::default());
        CxxVector::construct(
            field_ptr!(this, v),
            (
                ((Rc::new(RefCell::new((*l.upgrade().deref()).clone()))).as_pointer())
                    .bind_parameter_object(),
            ),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, v)));
            }
        });
    }
    pub fn operator_index(this: LvalueRef<Const<Self>>, mut i: usize) -> f64 {
        let this = this.const_cast();
        return ({ ((*this.upgrade().deref()).v).element(i) }).read();
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<Vec_>) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write({ (*_a0.upgrade().deref()).__base });
        CxxVector::construct(field_ptr!(this, v), ((field_ptr!(_a0, v)).bind_rvalue(),));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, v)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct Binary_Vec__Vec__std_multiplies_void__ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: Expr_Binary_Vec__Vec__std_multiplies_void___,
    #[offset(0)]
    #[byte_size(8)]
    pub l: Ptr<Vec_>,
    #[offset(8)]
    #[byte_size(8)]
    pub r: Ptr<Vec_>,
}
impl Binary_Vec__Vec__std_multiplies_void__ {
    pub fn constructor_1(this: Ptr<Self>, l: LvalueRef<Const<Vec_>>, r: LvalueRef<Const<Vec_>>) {
        let l = l.const_cast();
        let r = r.const_cast();
        field!(this, __base).write(<Expr_Binary_Vec__Vec__std_multiplies_void___>::default());
        field!(this, l).write((l).clone());
        field!(this, r).write((r).clone());
    }
    pub fn operator_index(this: LvalueRef<Const<Self>>, mut i: usize) -> f64 {
        let this = this.const_cast();
        return {
            temporary!(__tmp_5: Value<std_multiplies_void_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_6: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_7: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __object =
                    temporary!(__tmp_5 = Rc::new(RefCell::new(<std_multiplies_void_>::default())));
                temporary!(
                    __tmp_6 = Rc::new(RefCell::new({
                        Vec_::operator_index(LvalueRef::bind((field!(this, l).cloned()).clone()), i)
                    }))
                );
                temporary!(
                    __tmp_7 = Rc::new(RefCell::new({
                        Vec_::operator_index(LvalueRef::bind((field!(this, r).cloned()).clone()), i)
                    }))
                );
                std_multiplies_void_::operator_call_1_double_double(
                    LvalueRef::bind(__object),
                    RvalueRef::bind(__tmp_6.as_pointer()),
                    RvalueRef::bind(__tmp_7.as_pointer()),
                )
            }
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct Binary_Vec__Binary_Vec__Vec__std_multiplies_void____std_plus_void__ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: Expr_Binary_Vec__Binary_Vec__Vec__std_multiplies_void____std_plus_void___,
    #[offset(0)]
    #[byte_size(8)]
    pub l: Ptr<Vec_>,
    #[offset(8)]
    #[byte_size(8)]
    pub r: Ptr<Binary_Vec__Vec__std_multiplies_void__>,
}
impl Binary_Vec__Binary_Vec__Vec__std_multiplies_void____std_plus_void__ {
    pub fn constructor_1(
        this: Ptr<Self>,
        l: LvalueRef<Const<Vec_>>,
        r: LvalueRef<Const<Binary_Vec__Vec__std_multiplies_void__>>,
    ) {
        let l = l.const_cast();
        let r = r.const_cast();
        field!(this, __base).write(
            <Expr_Binary_Vec__Binary_Vec__Vec__std_multiplies_void____std_plus_void___>::default(),
        );
        field!(this, l).write((l).clone());
        field!(this, r).write((r).clone());
    }
    pub fn operator_index(this: LvalueRef<Const<Self>>, mut i: usize) -> f64 {
        let this = this.const_cast();
        return {
            temporary!(__tmp_8: Value<std_plus_void_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_9: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_10: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __object =
                    temporary!(__tmp_8 = Rc::new(RefCell::new(<std_plus_void_>::default())));
                temporary!(
                    __tmp_9 = Rc::new(RefCell::new({
                        Vec_::operator_index(LvalueRef::bind((field!(this, l).cloned()).clone()), i)
                    }))
                );
                temporary!(
                    __tmp_10 = Rc::new(RefCell::new({
                        Binary_Vec__Vec__std_multiplies_void__::operator_index(
                            LvalueRef::bind((field!(this, r).cloned()).clone()),
                            i,
                        )
                    }))
                );
                std_plus_void_::operator_call_1_double_double(
                    LvalueRef::bind(__object),
                    RvalueRef::bind(__tmp_9.as_pointer()),
                    RvalueRef::bind(__tmp_10.as_pointer()),
                )
            }
        };
    }
}
pub fn operator_add_17(
    l: LvalueRef<Const<Expr_Vec_>>,
    r: LvalueRef<Const<Expr_Binary_Vec__Vec__std_multiplies_void___>>,
) -> Binary_Vec__Binary_Vec__Vec__std_multiplies_void____std_plus_void__ {
    let l = l.const_cast();
    let r = r.const_cast();
    return {
        let __v: Value<Binary_Vec__Binary_Vec__Vec__std_multiplies_void____std_plus_void__> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        Binary_Vec__Binary_Vec__Vec__std_multiplies_void____std_plus_void__::constructor_1(
            __v.as_pointer(),
            LvalueRef::bind(({ Expr_Vec_::self_(LvalueRef::bind((l).clone())) }).const_cast()),
            LvalueRef::bind(
                ({
                    Expr_Binary_Vec__Vec__std_multiplies_void___::self_(LvalueRef::bind(
                        (r).clone(),
                    ))
                })
                .const_cast(),
            ),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn operator_mul_18(
    l: LvalueRef<Const<Expr_Vec_>>,
    r: LvalueRef<Const<Expr_Vec_>>,
) -> Binary_Vec__Vec__std_multiplies_void__ {
    let l = l.const_cast();
    let r = r.const_cast();
    return {
        let __v: Value<Binary_Vec__Vec__std_multiplies_void__> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        Binary_Vec__Vec__std_multiplies_void__::constructor_1(
            __v.as_pointer(),
            LvalueRef::bind(({ Expr_Vec_::self_(LvalueRef::bind((l).clone())) }).const_cast()),
            LvalueRef::bind(({ Expr_Vec_::self_(LvalueRef::bind((r).clone())) }).const_cast()),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
#[derive(TypeTraits, CppRecord, Destructible, Memberwise, MoveAssignable)]
#[virtual_delete]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct Registry_Entry {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<Registry_Entry_VTable>,
}
pub struct Registry_Entry_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<Registry_Entry>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<Registry_Entry>),
    pub __destroy: fn(Ptr<Registry_Entry>),
    pub describe: fn(LvalueRef<Const<Registry_Entry>>, Ptr<Vec<i8>>),
}
impl Registry_Entry {
    const __VTABLE_0: Registry_Entry_VTable = Registry_Entry_VTable {
        __type: TypeInfo::of::<Registry_Entry>(c"N8Registry5EntryE"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            None
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        describe: |__this, __a0| pure_virtual_call(),
    };
    pub fn describe_virtual(this: LvalueRef<Const<Registry_Entry>>, __a0: Ptr<Vec<i8>>) {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().describe;
        __f(this, __a0)
    }
}
impl Registry_Entry {
    fn delete_virtual(__p: Ptr<Registry_Entry>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Registry_Entry {
    fn destroy_virtual(this: LvalueRef<Registry_Entry>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Registry_Entry {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Registry_Entry>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&Registry_Entry::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&Registry_Entry::__VTABLE_0));
    }
}
impl Registry_Typed_std_basic_string_char__ {
    pub fn constructor_1_1(this: Ptr<Self>, a_0: RvalueRef<i32>, a_1: RvalueRef<i8>) {
        let a_0 = a_0.as_pointer();
        let a_1 = a_1.as_pointer();
        Registry_Entry::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &Registry_Typed_std_basic_string_char__::__VTABLE_0,
        ));
        {
            temporary!(__tmp_11: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_11 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                throwing_basic_string_construct_19(
                    field_ptr!(this, value),
                    (a_0.read()) as usize,
                    a_1.read(),
                    LvalueRef::bind(__tmp_11.as_pointer()),
                )
            }
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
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
pub struct Registry_Typed_std_basic_string_char__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: Registry_Entry,
    #[offset(8)]
    #[byte_size(32)]
    pub value: Vec<i8>,
}
impl Registry_Typed_std_basic_string_char__ {
    const __VTABLE_0: Registry_Entry_VTable = Registry_Entry_VTable {
        __type: TypeInfo::of::<Registry_Typed_std_basic_string_char__>(
            c"N8Registry5TypedINSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEEE",
        ),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<Registry_Typed_std_basic_string_char__>(
                offset_of_field!(Registry_Typed_std_basic_string_char__, __base),
            );
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Registry_Typed_std_basic_string_char__>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<Registry_Typed_std_basic_string_char__>(
                offset_of_field!(Registry_Typed_std_basic_string_char__, __base),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<Registry_Typed_std_basic_string_char__>(
                offset_of_field!(Registry_Typed_std_basic_string_char__, __base),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        describe: |__this, __a0| {
            Registry_Typed_std_basic_string_char__::describe(
                LvalueRef::bind(
                    (__this.const_cast()).derived_ptr::<Registry_Typed_std_basic_string_char__>(
                        offset_of_field!(Registry_Typed_std_basic_string_char__, __base),
                    ),
                ),
                __a0,
            )
        },
    };
    pub fn describe_virtual(
        this: LvalueRef<Const<Registry_Typed_std_basic_string_char__>>,
        __a0: Ptr<Vec<i8>>,
    ) {
        Registry_Entry::describe_virtual(
            LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
}
impl Registry_Typed_std_basic_string_char__ {
    fn delete_virtual(__p: Ptr<Registry_Typed_std_basic_string_char__>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Registry_Typed_std_basic_string_char__ {
    fn destroy_virtual(this: LvalueRef<Registry_Typed_std_basic_string_char__>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Registry_Typed_std_basic_string_char__ {
    pub fn describe(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        let os: Value<Stream> = Rc::new(RefCell::new(Stream::from_bytes(Vec::new(), Stream::OUT)));
        let _dtor_os = DestroyGuard::new(&os);
        {
            {
                {
                    (*os.borrow_mut()).put(
                        ((32usize as usize).wrapping_rem(1000_usize) as usize).wrapping_mul(0_usize)
                            as u64,
                    );
                };
                {
                    (*os.borrow_mut()).put(':' as i8);
                }
            };
            {
                let mut __tmp_12 = { field!(this, value).cloned() };
                (*os.borrow_mut()).put_str(&string_bytes(&__tmp_12));
            }
        };
        __return.write(bytes_to_string((*os.borrow()).contents().to_vec()));
        return;
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<Registry_Typed_std_basic_string_char__>>,
    ) {
        let _a0 = _a0.const_cast();
        Registry_Entry::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &Registry_Typed_std_basic_string_char__::__VTABLE_0,
        ));
        field!(this, value).write(((*_a0.upgrade().deref()).value).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
            }
        });
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<Registry_Typed_std_basic_string_char__>) {
        let _a0 = _a0.as_pointer();
        Registry_Entry::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &Registry_Typed_std_basic_string_char__::__VTABLE_0,
        ));
        field!(this, value)
            .write(field!(_a0, value).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
            }
        });
    }
}
impl Registry_Typed_int_ {
    pub fn constructor_1_1(this: Ptr<Self>, a: RvalueRef<i32>) {
        let a = a.as_pointer();
        Registry_Entry::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&Registry_Typed_int_::__VTABLE_0));
        field!(this, value).write(a.read());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct Registry_Typed_int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: Registry_Entry,
    #[offset(8)]
    pub value: i32,
}
impl Registry_Typed_int_ {
    const __VTABLE_0: Registry_Entry_VTable = Registry_Entry_VTable {
        __type: TypeInfo::of::<Registry_Typed_int_>(c"N8Registry5TypedIiEE"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<Registry_Typed_int_>(offset_of_field!(Registry_Typed_int_, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Registry_Typed_int_>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<Registry_Typed_int_>(offset_of_field!(Registry_Typed_int_, __base));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<Registry_Typed_int_>(offset_of_field!(Registry_Typed_int_, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        describe: |__this, __a0| {
            Registry_Typed_int_::describe(
                LvalueRef::bind((__this.const_cast()).derived_ptr::<Registry_Typed_int_>(
                    offset_of_field!(Registry_Typed_int_, __base),
                )),
                __a0,
            )
        },
    };
    pub fn describe_virtual(this: LvalueRef<Const<Registry_Typed_int_>>, __a0: Ptr<Vec<i8>>) {
        Registry_Entry::describe_virtual(
            LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
}
impl Registry_Typed_int_ {
    fn delete_virtual(__p: Ptr<Registry_Typed_int_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Registry_Typed_int_ {
    fn destroy_virtual(this: LvalueRef<Registry_Typed_int_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Registry_Typed_int_ {
    pub fn describe(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        let os: Value<Stream> = Rc::new(RefCell::new(Stream::from_bytes(Vec::new(), Stream::OUT)));
        let _dtor_os = DestroyGuard::new(&os);
        {
            {
                {
                    (*os.borrow_mut()).put(
                        ((::std::mem::size_of::<i32>() as usize).wrapping_rem(1000_usize) as usize)
                            .wrapping_mul(0_usize) as u64,
                    );
                };
                {
                    (*os.borrow_mut()).put(':' as i8);
                }
            };
            {
                let mut __tmp_13 = { field!(this, value).read() };
                (*os.borrow_mut()).put(__tmp_13);
            }
        };
        __return.write(bytes_to_string((*os.borrow()).contents().to_vec()));
        return;
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<Registry_Typed_int_>>) {
        let _a0 = _a0.const_cast();
        Registry_Entry::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Registry_Typed_int_::__VTABLE_0));
        field!(this, value).write(field!(_a0, value).read());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<Registry_Typed_int_>) {
        let _a0 = _a0.as_pointer();
        Registry_Entry::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Registry_Typed_int_::__VTABLE_0));
        field!(this, value).write({ (*_a0.upgrade().deref()).value });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct Registry_Typed_double_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: Registry_Entry,
    #[offset(8)]
    pub value: f64,
}
impl Registry_Typed_double_ {
    const __VTABLE_0: Registry_Entry_VTable = Registry_Entry_VTable {
        __type: TypeInfo::of::<Registry_Typed_double_>(c"N8Registry5TypedIdEE"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<Registry_Typed_double_>(offset_of_field!(
                Registry_Typed_double_,
                __base
            ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Registry_Typed_double_>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<Registry_Typed_double_>(offset_of_field!(
                Registry_Typed_double_,
                __base
            ));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<Registry_Typed_double_>(offset_of_field!(
                Registry_Typed_double_,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        describe: |__this, __a0| {
            Registry_Typed_double_::describe(
                LvalueRef::bind((__this.const_cast()).derived_ptr::<Registry_Typed_double_>(
                    offset_of_field!(Registry_Typed_double_, __base),
                )),
                __a0,
            )
        },
    };
    pub fn describe_virtual(this: LvalueRef<Const<Registry_Typed_double_>>, __a0: Ptr<Vec<i8>>) {
        Registry_Entry::describe_virtual(
            LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
}
impl Registry_Typed_double_ {
    fn delete_virtual(__p: Ptr<Registry_Typed_double_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Registry_Typed_double_ {
    fn destroy_virtual(this: LvalueRef<Registry_Typed_double_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Registry_Typed_double_ {
    pub fn describe(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        let os: Value<Stream> = Rc::new(RefCell::new(Stream::from_bytes(Vec::new(), Stream::OUT)));
        let _dtor_os = DestroyGuard::new(&os);
        {
            {
                {
                    (*os.borrow_mut()).put(
                        ((::std::mem::size_of::<f64>() as usize).wrapping_rem(1000_usize) as usize)
                            .wrapping_mul(0_usize) as u64,
                    );
                };
                {
                    (*os.borrow_mut()).put(':' as i8);
                }
            };
            {
                let mut __tmp_14 = { field!(this, value).read() };
                (*os.borrow_mut()).put(__tmp_14);
            }
        };
        __return.write(bytes_to_string((*os.borrow()).contents().to_vec()));
        return;
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<Registry_Typed_double_>>) {
        let _a0 = _a0.const_cast();
        Registry_Entry::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Registry_Typed_double_::__VTABLE_0));
        field!(this, value).write(field!(_a0, value).read());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<Registry_Typed_double_>) {
        let _a0 = _a0.as_pointer();
        Registry_Entry::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Registry_Typed_double_::__VTABLE_0));
        field!(this, value).write({ (*_a0.upgrade().deref()).value });
    }
}
#[derive(TypeTraits, CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(56)]
pub struct Registry { #[offset(0)] #[byte_size(56)] entries_ : std_unordered_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____ , }
impl Registry {
    pub fn constructor_1(this: Ptr<Self>) {
        std_unordered_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____::constructor_1(field_ptr!(this, entries_)) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, entries_)));
            }
        });
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Registry>) {
        let _a0 = _a0.as_pointer();
        std_unordered_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____::constructor_4(field_ptr!(this, entries_), RvalueRef::bind(field_ptr!(_a0 , entries_) )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, entries_)));
            }
        });
    }
    pub fn emplace_1_class_std_basic_string_char__int_char(
        this: LvalueRef<Self>,
        a_0: RvalueRef<i32>,
        a_1: RvalueRef<i8>,
    ) -> LvalueRef<Vec<i8>> {
        let this = this.as_pointer();
        let a_0 = a_0.as_pointer();
        let a_1 = a_1.as_pointer();
        object!(e,  std_unique_ptr_Registry_Typed_std_basic_string_char____std_default_delete_Registry_Typed_std_basic_string_char____  , |e| ( { make_unique_15 ( e.clone() , RvalueRef ::bind ( (a_0 ).clone() ) , RvalueRef ::bind ( (a_1 ).clone() ) , ) } ) );
        let ref_ : Ptr< Vec<i8> > = field_ref!(  { std_unique_ptr_Registry_Typed_std_basic_string_char____std_default_delete_Registry_Typed_std_basic_string_char____ :: operator_arrow ( LvalueRef::bind(e .as_pointer() ) , ) }   , value).as_pointer() ;
        {
            temporary!(__tmp_15: Value<std_type_index > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__ :: operator_assign_12_struct_Registry_Typed_class_std_basic_string_char____struct_std_default_delete_struct_Registry_Typed_class_std_basic_string_char_____ ( LvalueRef::bind((  { let __object = field_ptr!(this , entries_) ; temporary!(__tmp_15, std_type_index::constructor_1(__tmp_15.as_pointer(), LvalueRef::bind((  { type_info_of_20 ( Ptr::<i8 >::from_string_literal(b"NSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE" ) , ) }   ).const_cast() )) ); std_unordered_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____ :: operator_index_4 ( LvalueRef::bind(__object) , RvalueRef ::bind ( __tmp_15.as_pointer() ) , ) }   ).as_pointer() ) , RvalueRef ::bind ( e .as_pointer() ) , )
        };
        return LvalueRef::bind((ref_).clone());
    }
    pub fn emplace_1_int_int(this: LvalueRef<Self>, a: RvalueRef<i32>) -> LvalueRef<i32> {
        let this = this.as_pointer();
        let a = a.as_pointer();
        object!(
            e,
            std_unique_ptr_Registry_Typed_int___std_default_delete_Registry_Typed_int___,
            |e| ({ make_unique_16(e.clone(), RvalueRef::bind((a).clone()),) })
        );
        let ref_: Ptr<i32> = field_ptr!(
            {
                std_unique_ptr_Registry_Typed_int___std_default_delete_Registry_Typed_int___ :: operator_arrow ( LvalueRef::bind(e .as_pointer() ) , )
            },
            value
        );
        {
            temporary!(__tmp_16: Value<std_type_index > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__ :: operator_assign_12_struct_Registry_Typed_int__struct_std_default_delete_struct_Registry_Typed_int___ ( LvalueRef::bind((  { let __object = field_ptr!(this , entries_) ; temporary!(__tmp_16, std_type_index::constructor_1(__tmp_16.as_pointer(), LvalueRef::bind((  { type_info_of_20 ( Ptr::<i8 >::from_string_literal(b"i" ) , ) }   ).const_cast() )) ); std_unordered_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____ :: operator_index_4 ( LvalueRef::bind(__object) , RvalueRef ::bind ( __tmp_16.as_pointer() ) , ) }   ).as_pointer() ) , RvalueRef ::bind ( e .as_pointer() ) , )
        };
        return LvalueRef::bind((ref_).clone());
    }
    pub fn get_2_class_std_basic_string_char_(this: LvalueRef<Self>) -> LvalueRef<Vec<i8>> {
        let this = this.as_pointer();
        let it : Value<std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ > = Rc::new(RefCell::new({ temporary!(__tmp_17: Value<std_type_index > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { let __object = field_ptr!(field_ptr!(this , entries_) , __base) ; temporary!(__tmp_17, std_type_index::constructor_1(__tmp_17.as_pointer(), LvalueRef::bind((  { type_info_of_20 ( Ptr::<i8 >::from_string_literal(b"NSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE" ) , ) }   ).const_cast() )) ); std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::find_60 ( LvalueRef::bind(__object) , LvalueRef ::bind ( __tmp_17.as_pointer() ) , ) }   } )) ;
        if {
            temporary!(__tmp_18: Value<std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_18 = Rc::new(RefCell::new({
                        std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::end_24 ( LvalueRef::bind(field_ptr!(field_ptr!(this , entries_) , __base) ) , )
                    }))
                );
                operator_eq_10(
                    LvalueRef::bind(it.as_pointer()),
                    LvalueRef::bind(__tmp_18.as_pointer()),
                )
            }
        } {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<std_out_of_range as ZeroInitialization>::zero_init());
                    std_out_of_range::constructor_2(
                        __p.clone(),
                        Ptr::<i8>::from_string_literal(b"no such entry"),
                    );
                    __p
                },
                "std::out_of_range",
                [
                    ("St12out_of_range", |__p| Box::new(__p)),
                    ("St11logic_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St9exception", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                ],
            );
        }
        return LvalueRef ::bind ( field_ref!((  { dynamic_cast_or_throw_21 ( LvalueRef ::bind ( (  { std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__ :: operator_deref ( LvalueRef::bind({ (  * ( { std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ :: operator_arrow ( LvalueRef::bind(it .as_pointer() ) , ) } ) .upgrade().deref()   ).1 .as_pointer()  }) , ) }   ).as_pointer() ) , ) }   ).as_pointer() , value).as_pointer() ) ;
    }
    pub fn get_2_int(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = this.as_pointer();
        let it : Value<std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ > = Rc::new(RefCell::new({ temporary!(__tmp_19: Value<std_type_index > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { let __object = field_ptr!(field_ptr!(this , entries_) , __base) ; temporary!(__tmp_19, std_type_index::constructor_1(__tmp_19.as_pointer(), LvalueRef::bind((  { type_info_of_20 ( Ptr::<i8 >::from_string_literal(b"i" ) , ) }   ).const_cast() )) ); std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::find_60 ( LvalueRef::bind(__object) , LvalueRef ::bind ( __tmp_19.as_pointer() ) , ) }   } )) ;
        if {
            temporary!(__tmp_20: Value<std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_20 = Rc::new(RefCell::new({
                        std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::end_24 ( LvalueRef::bind(field_ptr!(field_ptr!(this , entries_) , __base) ) , )
                    }))
                );
                operator_eq_10(
                    LvalueRef::bind(it.as_pointer()),
                    LvalueRef::bind(__tmp_20.as_pointer()),
                )
            }
        } {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<std_out_of_range as ZeroInitialization>::zero_init());
                    std_out_of_range::constructor_2(
                        __p.clone(),
                        Ptr::<i8>::from_string_literal(b"no such entry"),
                    );
                    __p
                },
                "std::out_of_range",
                [
                    ("St12out_of_range", |__p| Box::new(__p)),
                    ("St11logic_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St9exception", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                ],
            );
        }
        return LvalueRef ::bind ( field_ptr!((  { dynamic_cast_or_throw_22 ( LvalueRef ::bind ( (  { std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__ :: operator_deref ( LvalueRef::bind({ (  * ( { std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ :: operator_arrow ( LvalueRef::bind(it .as_pointer() ) , ) } ) .upgrade().deref()   ).1 .as_pointer()  }) , ) }   ).as_pointer() ) , ) }   ).as_pointer() , value) ) ;
    }
    pub fn get_2_double(this: LvalueRef<Self>) -> LvalueRef<f64> {
        let this = this.as_pointer();
        let it : Value<std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ > = Rc::new(RefCell::new({ temporary!(__tmp_21: Value<std_type_index > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { let __object = field_ptr!(field_ptr!(this , entries_) , __base) ; temporary!(__tmp_21, std_type_index::constructor_1(__tmp_21.as_pointer(), LvalueRef::bind((  { type_info_of_20 ( Ptr::<i8 >::from_string_literal(b"d" ) , ) }   ).const_cast() )) ); std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::find_60 ( LvalueRef::bind(__object) , LvalueRef ::bind ( __tmp_21.as_pointer() ) , ) }   } )) ;
        if {
            temporary!(__tmp_22: Value<std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_22 = Rc::new(RefCell::new({
                        std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::end_24 ( LvalueRef::bind(field_ptr!(field_ptr!(this , entries_) , __base) ) , )
                    }))
                );
                operator_eq_10(
                    LvalueRef::bind(it.as_pointer()),
                    LvalueRef::bind(__tmp_22.as_pointer()),
                )
            }
        } {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<std_out_of_range as ZeroInitialization>::zero_init());
                    std_out_of_range::constructor_2(
                        __p.clone(),
                        Ptr::<i8>::from_string_literal(b"no such entry"),
                    );
                    __p
                },
                "std::out_of_range",
                [
                    ("St12out_of_range", |__p| Box::new(__p)),
                    ("St11logic_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St9exception", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                ],
            );
        }
        return LvalueRef ::bind ( field_ptr!((  { dynamic_cast_or_throw_23 ( LvalueRef ::bind ( (  { std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__ :: operator_deref ( LvalueRef::bind({ (  * ( { std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ :: operator_arrow ( LvalueRef::bind(it .as_pointer() ) , ) } ) .upgrade().deref()   ).1 .as_pointer()  }) , ) }   ).as_pointer() ) , ) }   ).as_pointer() , value) ) ;
    }
    pub fn describe_3_int(this: LvalueRef<Self>, __return: Ptr<Vec<i8>>) {
        let this = this.as_pointer();
        {
            temporary!(__tmp_23: Value<std_type_index > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                Registry_Entry::describe_virtual(
                    LvalueRef::bind({
                        std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__ :: operator_arrow ( LvalueRef::bind((  { let __object = field_ptr!(this , entries_) ; temporary!(__tmp_23, std_type_index::constructor_1(__tmp_23.as_pointer(), LvalueRef::bind((  { type_info_of_20 ( Ptr::<i8 >::from_string_literal(b"i" ) , ) }   ).const_cast() )) ); std_unordered_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____::at_5 ( LvalueRef::bind(__object) , LvalueRef ::bind ( __tmp_23.as_pointer() ) , ) }   ).as_pointer() ) , )
                    }),
                    __return.clone(),
                )
            }
        };
        return;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct Widget {
    #[offset(0)]
    #[byte_size(8)]
    impl__: std_unique_ptr_Widget_Impl__std_default_delete_Widget_Impl__,
}
impl Widget {
    pub fn constructor_1(this: Ptr<Self>) {
        std_unique_ptr_Widget_Impl__std_default_delete_Widget_Impl__::constructor_3_1(
            field_ptr!(this, impl__),
            Ptr::alloc(<Widget_Impl>::default()),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, impl__)));
            }
        });
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: RvalueRef<Widget>) {
        let _a0 = _a0.as_pointer();
        std_unique_ptr_Widget_Impl__std_default_delete_Widget_Impl__::constructor_6(
            field_ptr!(this, impl__),
            RvalueRef::bind(field_ptr!(_a0, impl__)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, impl__)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Widget_Impl {
    #[offset(0)]
    pub count: i32,
}
impl Widget_Impl {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Widget_Impl {
    fn default() -> Self {
        { Widget_Impl { count: 40 } }
    }
}
impl Destructible for Widget {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, impl__)));
    }
}
impl Widget {
    pub fn poke(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return field!(
            {
                std_unique_ptr_Widget_Impl__std_default_delete_Widget_Impl__::operator_arrow(
                    LvalueRef::bind(field_ptr!(this, impl__)),
                )
            },
            count
        )
        .with_mut(|__v| __v.prefix_inc().clone());
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let base: Value<i32> = Rc::new(RefCell::new(10));
    let tag: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"t")).to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_tag = DestroyGuard::new(&tag);
    object!(f, InplaceFunction_int__int___48_, |f| {
        temporary!(__tmp_24: Value<FnPtr<fn(i32 ,) -> i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        InplaceFunction_int__int___48_::constructor_2_1(
            f.clone(),
            RvalueRef::bind(temporary!(
                __tmp_24 = Rc::new(RefCell::new(lambda!(
                    {
                        let base: Ptr<i32> = base.as_pointer();
                    },
                    |mut x: i32| -> i32 {
                        return {
                            {
                                base.with_mut(|__v| *__v = *__v + x)
                            };
                            base.read()
                        };
                    }
                )))
            )),
        )
    });
    object!(g, InplaceFunction_int__int___48_, |g| {
        temporary!(__tmp_25: Value<FnPtr<fn(i32 ,) -> i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        InplaceFunction_int__int___48_::constructor_2_2(
            g.clone(),
            RvalueRef::bind(temporary!(
                __tmp_25 = Rc::new(RefCell::new(lambda!(
                    {
                        let tag: Value<Vec<i8>> = Rc::new(RefCell::new((*tag.borrow()).clone()));
                    },
                    |mut x: i32| -> i32 {
                        return x * (((*tag.borrow()).len() - 1) as i32);
                    }
                )))
            )),
        )
    });
    object!(
        h,
        InplaceFunction_int__int___48_::constructor_3(LvalueRef::bind(g.as_pointer()))
    );
    printf!(
        b"%d %d ",
        { InplaceFunction_int__int___48_::operator_call(LvalueRef::bind(f.as_pointer()), 1,) },
        { InplaceFunction_int__int___48_::operator_call(LvalueRef::bind(h.as_pointer()), 7,) }
    );
    {
        temporary!(__tmp_26: Value<InplaceFunction_int__int___48_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_26,
                InplaceFunction_int__int___48_::constructor_3(
                    __tmp_26.as_pointer(),
                    LvalueRef::bind(h.as_pointer())
                )
            );
            InplaceFunction_int__int___48_::copy_assign(
                LvalueRef::bind(f.as_pointer()),
                ParameterObject::bind(__tmp_26.as_pointer()),
            )
        }
    };
    {
        temporary!(__tmp_27: Value<InplaceFunction_void_____32_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d %d\n",
            { InplaceFunction_int__int___48_::operator_call(LvalueRef::bind(f.as_pointer()), 9,) },
            ({
                InplaceFunction_void_____32_::to_bool(LvalueRef::bind(temporary!(
                    __tmp_27 = Rc::new(RefCell::new(<InplaceFunction_void_____32_>::default()))
                )))
            }) as i32
        )
    };
    object!(a, Task, |a| {
        temporary!(__tmp_28: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Task::constructor_1(
            a.clone(),
            ParameterObject::bind(temporary!(
                __tmp_28 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"a")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            )),
            1,
        )
    });
    object!(c, Task, |c| {
        temporary!(__tmp_29: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Task::constructor_1(
            c.clone(),
            ParameterObject::bind(temporary!(
                __tmp_29 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"c")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            )),
            3,
        )
    });
    {
        object!(list, TaskList::constructor_1());
        {
            TaskList::push(
                LvalueRef::bind(list.as_pointer()),
                LvalueRef::bind(a.as_pointer()),
            )
        };
        object!(b, Task, |b| {
            temporary!(__tmp_30: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            Task::constructor_1(
                b.clone(),
                ParameterObject::bind(temporary!(
                    __tmp_30 = Rc::new(RefCell::new({
                        let mut __bytes = (Ptr::<i8>::from_string_literal(b"b")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                )),
                2,
            )
        });
        {
            TaskList::push(
                LvalueRef::bind(list.as_pointer()),
                LvalueRef::bind(b.as_pointer()),
            )
        };
        {
            TaskList::push(
                LvalueRef::bind(list.as_pointer()),
                LvalueRef::bind(c.as_pointer()),
            )
        };
        {
            let __begin1: Value<TaskList_iterator> = Rc::new(RefCell::new({
                TaskList::begin(LvalueRef::bind(list.as_pointer()))
            }));
            let __end1: Value<TaskList_iterator> = Rc::new(RefCell::new({
                TaskList::end(LvalueRef::bind(list.as_pointer()))
            }));
            'loop_: while {
                TaskList_iterator::operator_ne(LvalueRef::bind(__begin1.as_pointer()), {
                    (*__end1.borrow()).clone()
                })
            } {
                'for_body: {
                    let t: Ptr<Task> = ({
                        TaskList_iterator::operator_deref(LvalueRef::bind(__begin1.as_pointer()))
                    })
                    .as_pointer();
                    printf!(b"%s", field_ref!(t, name).decay());
                }
                TaskList_iterator::operator_inc_3(LvalueRef::bind(__begin1.as_pointer()));
            }
        }
        ({ Hook::unlink(LvalueRef::bind(field_ptr!(b.as_pointer(), __base))) });
        {
            temporary!(__tmp_31: Value<TaskList_iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            printf!(
                b" %td %s\n",
                {
                    distance_24({ TaskList::begin(LvalueRef::bind(list.as_pointer())) }, {
                        TaskList::end(LvalueRef::bind(list.as_pointer()))
                    })
                },
                field_ref!(
                    {
                        TaskList_iterator::operator_arrow(LvalueRef::bind(temporary!(
                            __tmp_31 = Rc::new(RefCell::new({
                                prev_25(
                                    { TaskList::end(LvalueRef::bind(list.as_pointer())) },
                                    1_isize,
                                )
                            }))
                        )))
                    },
                    name
                )
                .decay()
            )
        };
        {
            Hook::unlink(LvalueRef::bind(field_ptr!(a.as_pointer(), __base)))
        };
        {
            Hook::unlink(LvalueRef::bind(field_ptr!(c.as_pointer(), __base)))
        };
    }
    object!(x, Vec_, |x| {
        temporary!(__tmp_33: Value<Box<[ f64 ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_32: Value<CxxInitializerList<f64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Vec_::constructor_1(
            x.clone(),
            ParameterObject::bind(temporary!(
                __tmp_32 = Rc::new(RefCell::new(CxxInitializerList::new(
                    temporary!(
                        __tmp_33 = Rc::new(RefCell::new(Box::<[_]>::from([1_f64, 2_f64, 3_f64,])))
                    )
                    .decay(),
                    3
                )))
            )),
        )
    });
    object!(y, Vec_, |y| {
        temporary!(__tmp_35: Value<Box<[ f64 ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_34: Value<CxxInitializerList<f64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Vec_::constructor_1(
            y.clone(),
            ParameterObject::bind(temporary!(
                __tmp_34 = Rc::new(RefCell::new(CxxInitializerList::new(
                    temporary!(
                        __tmp_35 = Rc::new(RefCell::new(Box::<[_]>::from([4_f64, 5_f64, 6_f64,])))
                    )
                    .decay(),
                    3
                )))
            )),
        )
    });
    object!(z, Vec_, |z| {
        temporary!(__tmp_39: Value<Binary_Vec__Vec__std_multiplies_void__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_37: Value<Binary_Vec__Binary_Vec__Vec__std_multiplies_void____std_plus_void__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Vec_::constructor_2_1(
            z.clone(),
            LvalueRef::bind(
                match temporary!(
                    __tmp_37 = Rc::new(RefCell::new({
                        operator_add_17(
                            LvalueRef::bind(field_ptr!(x.as_pointer(), __base)),
                            LvalueRef::bind(
                                match temporary!(
                                    __tmp_39 = Rc::new(RefCell::new({
                                        operator_mul_18(
                                            LvalueRef::bind(field_ptr!(y.as_pointer(), __base)),
                                            LvalueRef::bind(field_ptr!(x.as_pointer(), __base)),
                                        )
                                    }))
                                ) {
                                    __tmp_38 => field_ptr!(__tmp_38, __base),
                                },
                            ),
                        )
                    }))
                ) {
                    __tmp_36 => field_ptr!(__tmp_36, __base),
                },
            ),
        )
    });
    printf!(
        b"%.0f %.0f %.0f\n",
        { Vec_::operator_index(LvalueRef::bind(z.as_pointer()), 0_usize,) },
        { Vec_::operator_index(LvalueRef::bind(z.as_pointer()), 1_usize,) },
        { Vec_::operator_index(LvalueRef::bind(z.as_pointer()), 2_usize,) }
    );
    object!(r, Registry::constructor_1());
    {
        temporary!(__tmp_40: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_41: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_40 = Rc::new(RefCell::new(3)));
            temporary!(__tmp_41 = Rc::new(RefCell::new('q' as i8)));
            Registry::emplace_1_class_std_basic_string_char__int_char(
                LvalueRef::bind(r.as_pointer()),
                RvalueRef::bind(__tmp_40.as_pointer()),
                RvalueRef::bind(__tmp_41.as_pointer()),
            )
        }
    };
    {
        temporary!(__tmp_42: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            ({
                temporary!(__tmp_42 = Rc::new(RefCell::new(5)));
                Registry::emplace_1_int_int(
                    LvalueRef::bind(r.as_pointer()),
                    RvalueRef::bind(__tmp_42.as_pointer()),
                )
            })
            .as_pointer()
            .with_mut(|__v| *__v = *__v + 2)
        }
    };
    {
        temporary!(__tmp_43: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%s %d %s\n",
            ({ Registry::get_2_class_std_basic_string_char_(LvalueRef::bind(r.as_pointer()),) })
                .as_pointer()
                .decay(),
            ({ Registry::get_2_int(LvalueRef::bind(r.as_pointer()),) })
                .as_pointer()
                .read(),
            temporary!(__tmp_43, {
                Registry::describe_3_int(LvalueRef::bind(r.as_pointer()), __tmp_43.as_pointer())
            })
            .decay()
        )
    };
    match ::libcc2rs::catch::<()>(&["St11logic_error"], || {
        {
            Registry::get_2_double(LvalueRef::bind(r.as_pointer()))
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_logic_error>>("St11logic_error") {
                let e: Ptr<std_logic_error> = (__thrown).clone();
                printf!(b"%s\n", {
                    std_logic_error::what_virtual(LvalueRef::bind((e).clone()))
                });
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    object!(w, Widget::constructor_1());
    {
        Widget::poke(LvalueRef::bind(w.as_pointer()))
    };
    object!(w2, Widget::constructor_2(RvalueRef::bind(w.as_pointer())));
    printf!(b"%d\n", { Widget::poke(LvalueRef::bind(w2.as_pointer()),) });
    0
}
pub fn advance_by_26(it: LvalueRef<TaskList_iterator>, mut n: i64, _a2: BidirectionalIteratorTag) {
    let it = it.as_pointer();
    let _a2: Value<BidirectionalIteratorTag> = Rc::new(RefCell::new(_a2));
    'loop_: while n > 0_i64 {
        'for_body: {
            TaskList_iterator::operator_inc_3(LvalueRef::bind((it).clone()));
        }
        n.prefix_dec();
    }
    'loop_: while n < 0_i64 {
        'for_body: {
            TaskList_iterator::operator_dec(LvalueRef::bind((it).clone()));
        }
        n.prefix_inc();
    }
}
pub fn advance_27(it: LvalueRef<TaskList_iterator>, mut n: i64) {
    let it = it.as_pointer();
    {
        advance_by_26(LvalueRef::bind((it).clone()), n, BidirectionalIteratorTag)
    };
}
pub fn distance_between_28(
    first: TaskList_iterator,
    mut last: TaskList_iterator,
    _a2: InputIteratorTag,
) -> isize {
    let first: Value<TaskList_iterator> = Rc::new(RefCell::new(first));
    let _a2: Value<InputIteratorTag> = Rc::new(RefCell::new(_a2));
    let mut n: isize = 0_isize;
    'loop_: while {
        TaskList_iterator::operator_ne(LvalueRef::bind(first.as_pointer()), (last).clone())
    } {
        'for_body: {
            n.prefix_inc();
        }
        TaskList_iterator::operator_inc_3(LvalueRef::bind(first.as_pointer()));
    }
    return n;
}
pub fn distance_24(mut first: TaskList_iterator, mut last: TaskList_iterator) -> isize {
    return { distance_between_28(first, last, InputIteratorTag) };
}
pub fn prev_25(it: TaskList_iterator, mut n: isize) -> TaskList_iterator {
    let it: Value<TaskList_iterator> = Rc::new(RefCell::new(it));
    {
        advance_27(LvalueRef::bind(it.as_pointer()), -n as i64)
    };
    return (*it.borrow()).clone();
}
pub fn allocator_max_size_29(_a0: LvalueRef<Const<CxxAllocator<f64>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<f64>() as u64) as usize;
}
pub fn allocator_construct_30(
    _a0: LvalueRef<CxxAllocator<f64>>,
    mut object: Ptr<f64>,
    args: LvalueRef<Const<f64>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<f64>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_construct_31(_a0: LvalueRef<CxxAllocator<f64>>, mut object: Ptr<f64>) {
    let _a0 = _a0.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<f64>();
        (__p.clone()).write(0_f64);
        __p
    };
}
pub fn allocator_construct_32(
    _a0: LvalueRef<CxxAllocator<f64>>,
    mut object: Ptr<f64>,
    args: RvalueRef<f64>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<f64>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_destroy_33(_a0: LvalueRef<CxxAllocator<f64>>, mut object: Ptr<f64>) {
    let _a0 = _a0.as_pointer();
}
pub fn throwing_allocator_allocate_34(
    self_: LvalueRef<CxxAllocator<f64>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<f64> {
    let self_ = self_.as_pointer();
    if n > ((9223372036854775807_usize as u64).wrapping_div(::std::mem::size_of::<f64>() as u64)
        as usize)
    {
        ::libcc2rs::throw(
            {
                let __p = Ptr::alloc(<std_bad_array_new_length as ZeroInitialization>::zero_init());
                std_bad_array_new_length::constructor_1(__p.clone());
                __p
            },
            "std::bad_array_new_length",
            [
                ("St20bad_array_new_length", |__p| Box::new(__p)),
                ("St9bad_alloc", |__p| {
                    Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                }),
                ("St9exception", |__p| {
                    Box::new((__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)))
                }),
            ],
        );
    }
    if n > (((1_usize << 47) as u64).wrapping_div(::std::mem::size_of::<f64>() as u64) as usize) {
        {
            throwing___throw_bad_alloc_35()
        };
    }
    return <CxxAllocator<f64> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn type_info_of_20(mut name: Ptr<i8>) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        {
            throwing___throw_bad_typeid_38()
        };
    }
    {
        let mut node: Ptr<Node_36> = (*first_37.with(Value::clone).borrow()).clone();
        'loop_: while !((node).is_null()) {
            'for_body: {
                if {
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
                } == 0
                {
                    return LvalueRef::bind(field_ptr!(node, info));
                }
            }
            node = field!(node, next).cloned();
        }
    }
    let __rhs = {
        let __p = Ptr::alloc(<Node_36 as ZeroInitialization>::zero_init());
        {
            std_type_info::constructor_1(field_ptr!(__p.clone(), info), (name).clone());
            (field_ptr!(__p.clone(), next)).write((*first_37.with(Value::clone).borrow()).clone());
        };
        __p
    };
    first_37.with(|rc| *rc.borrow_mut() = __rhs);
    return LvalueRef::bind(field_ptr!(*first_37.with(Value::clone).borrow(), info));
}
pub fn dynamic_cast_or_throw_21(
    object: LvalueRef<Registry_Entry>,
) -> LvalueRef<Registry_Typed_std_basic_string_char__> {
    let object = object.as_pointer();
    {
        let mut p: Ptr<Registry_Typed_std_basic_string_char__> = {
            let __p = (object).clone();
            if __p.is_null() {
                Ptr::<Registry_Typed_std_basic_string_char__>::null()
            } else {
                let __p = __p.clone();
                let __f = __p.with(|__s| __s.__vptr).get().__cast;
                __f(
                    __p.clone(),
                    ::std::any::TypeId::of::<Registry_Typed_std_basic_string_char__>(),
                )
                .map_or(
                    Ptr::<Registry_Typed_std_basic_string_char__>::null(),
                    |__r| *__r.downcast().unwrap(),
                )
            }
        };
        if !(p).is_null() {
            return LvalueRef::bind(p);
        }
    }
    ({ throwing___throw_bad_cast_39() });
    panic!("ub: non-void function does not return a value")
}
pub fn dynamic_cast_or_throw_22(
    object: LvalueRef<Registry_Entry>,
) -> LvalueRef<Registry_Typed_int_> {
    let object = object.as_pointer();
    {
        let mut p: Ptr<Registry_Typed_int_> = {
            let __p = (object).clone();
            if __p.is_null() {
                Ptr::<Registry_Typed_int_>::null()
            } else {
                let __p = __p.clone();
                let __f = __p.with(|__s| __s.__vptr).get().__cast;
                __f(__p.clone(), ::std::any::TypeId::of::<Registry_Typed_int_>())
                    .map_or(Ptr::<Registry_Typed_int_>::null(), |__r| {
                        *__r.downcast().unwrap()
                    })
            }
        };
        if !(p).is_null() {
            return LvalueRef::bind(p);
        }
    }
    ({ throwing___throw_bad_cast_39() });
    panic!("ub: non-void function does not return a value")
}
pub fn dynamic_cast_or_throw_23(
    object: LvalueRef<Registry_Entry>,
) -> LvalueRef<Registry_Typed_double_> {
    let object = object.as_pointer();
    {
        let mut p: Ptr<Registry_Typed_double_> = {
            let __p = (object).clone();
            if __p.is_null() {
                Ptr::<Registry_Typed_double_>::null()
            } else {
                let __p = __p.clone();
                let __f = __p.with(|__s| __s.__vptr).get().__cast;
                __f(
                    __p.clone(),
                    ::std::any::TypeId::of::<Registry_Typed_double_>(),
                )
                .map_or(Ptr::<Registry_Typed_double_>::null(), |__r| {
                    *__r.downcast().unwrap()
                })
            }
        };
        if !(p).is_null() {
            return LvalueRef::bind(p);
        }
    }
    ({ throwing___throw_bad_cast_39() });
    panic!("ub: non-void function does not return a value")
}
pub fn throwing___throw_length_error_40(mut what: Ptr<i8>) {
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
pub fn throwing___throw_out_of_range_13(mut what: Ptr<i8>) {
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
pub fn throwing___throw_bad_alloc_35() {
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
}
pub fn throwing___throw_bad_array_new_length_41() {
    ::libcc2rs::throw(
        {
            let __p = Ptr::alloc(<std_bad_array_new_length as ZeroInitialization>::zero_init());
            std_bad_array_new_length::constructor_1(__p.clone());
            __p
        },
        "std::bad_array_new_length",
        [
            ("St20bad_array_new_length", |__p| Box::new(__p)),
            ("St9bad_alloc", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
            }),
            ("St9exception", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)))
            }),
        ],
    );
}
pub fn checked_array_size_12(mut n: usize) -> usize {
    if n > (((-1_i32 as usize) as u64).wrapping_div(8usize as u64) as usize) {
        {
            throwing___throw_bad_array_new_length_41()
        };
    }
    if ((n as u64).wrapping_mul(8usize as u64) >> 47) != 0_u64 {
        {
            throwing___throw_bad_alloc_35()
        };
    }
    return n;
}
pub fn throwing___throw_bad_cast_39() {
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
pub fn throwing___throw_bad_typeid_38() {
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
pub fn allocator_operator_EqualEqual_42(
    _a0: LvalueRef<Const<CxxAllocator<f64>>>,
    _a1: LvalueRef<Const<CxxAllocator<f64>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn check_memory_of_string_43(mut n: usize) {
    if n > (((1_usize << 47) as u64).wrapping_div(::std::mem::size_of::<i8>() as u64) as usize) {
        {
            throwing___throw_bad_alloc_35()
        };
    }
}
pub fn throwing_basic_string_construct_19(
    __return: Ptr<Vec<i8>>,
    mut n: usize,
    mut c: i8,
    allocator: LvalueRef<Const<CxxAllocator<i8>>>,
) {
    let allocator = allocator.const_cast();
    if n >= ((9223372036854775807_usize as u64).wrapping_div(::std::mem::size_of::<i8>() as u64)
        as usize)
    {
        {
            throwing___throw_length_error_40(Ptr::<i8>::from_string_literal(
                b"basic_string::_M_create",
            ))
        };
    }
    ({ check_memory_of_string_43(n) });
    __return.write(
        vec![c; (n) as usize]
            .iter()
            .cloned()
            .chain(std::iter::once(0))
            .collect::<Vec<_>>(),
    );
    return;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct Node_36 {
    #[offset(0)]
    #[byte_size(8)]
    pub info: std_type_info,
    #[offset(8)]
    #[byte_size(8)]
    pub next: Ptr<Node_36>,
}
thread_local!(
    static first_37: Value<Ptr<Node_36>> = Rc::new(RefCell::new(Ptr::<Node_36>::null()));
);
impl Swappable for std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ { fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = t.as_pointer(); let u = u.as_pointer(); swap(((t ).clone()).bind_lvalue(), ((u ).clone()).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ { type IndirectionResult = LvalueRef<(Value<std_type_index>, Value<std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__>) >; fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(Value<std_type_index>, Value<std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__>) > { let a = a.const_cast(); LvalueRef ::bind ( (  { Self :: operator_deref ( LvalueRef::bind((a ).clone()) , ) }   ).as_pointer() ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ { type PrefixIncrementResult = LvalueRef<Self >; fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = a.as_pointer(); LvalueRef ::bind ( (  { Self :: operator_inc_6 ( LvalueRef::bind((a ).clone()) , ) }   ).as_pointer() ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ { type PostfixIncrementResult = Self ; fn postfix_increment ( __return: Ptr< Self > , a: LvalueRef<Self >, ) { let a = a.as_pointer(); __return .write (   { Self :: operator_post_inc_7 ( LvalueRef::bind((a ).clone()) , 0 , ) }   ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)> for std_type_index {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__::constructor_6(
            __return.clone(),
            RvalueRef::bind((args).clone()),
        );
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_hash_std_type_index_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_equal_to_std_type_index_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Constructor<(RvalueRef<Self>,)> for std_type_index {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
impl CopyAssignable for std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_ { fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::copy_assign is never defined") } }
impl MoveAssignable for std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__::move_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_unique_ptr_Registry_Typed_int___std_default_delete_Registry_Typed_int___
{
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_Registry_Typed_int___std_default_delete_Registry_Typed_int___::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_Registry_Typed_std_basic_string_char____std_default_delete_Registry_Typed_std_basic_string_char____ { fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_unique_ptr_Registry_Typed_std_basic_string_char____std_default_delete_Registry_Typed_std_basic_string_char____::move_assign is never defined") } }
impl MoveAssignable for std_unique_ptr_Widget_Impl__std_default_delete_Widget_Impl__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_Widget_Impl__std_default_delete_Widget_Impl__::move_assign is never defined"
        )
    }
}
pub fn __cpp2rust_init_globals() {}
