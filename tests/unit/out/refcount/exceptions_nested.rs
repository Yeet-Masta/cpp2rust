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
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct std_nested_exception {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std_nested_exception_VTable>,
    #[offset(8)]
    #[byte_size(8)]
    __ptr: ExceptionPtr,
}
pub struct std_nested_exception_VTable {
    pub __type: TypeInfo,
    pub __cast:
        fn(Ptr<std_nested_exception>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std_nested_exception>),
    pub __destroy: fn(Ptr<std_nested_exception>),
}
impl std_nested_exception {
    const __VTABLE_0: std_nested_exception_VTable = std_nested_exception_VTable {
        __type: TypeInfo::of::<std_nested_exception>(c"St16nested_exception"),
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
impl std_nested_exception {
    fn delete_virtual(__p: Ptr<std_nested_exception>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_nested_exception {
    fn destroy_virtual(this: LvalueRef<std_nested_exception>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_nested_exception {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&std_nested_exception::__VTABLE_0));
        field!(this, __ptr).write(libcc2rs::current_exception());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __ptr)));
            }
        });
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_nested_exception>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&std_nested_exception::__VTABLE_0));
        field!(this, __ptr).write(field!(_a0, __ptr).cloned());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __ptr)));
            }
        });
    }
    pub fn rethrow_nested(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        if !(!((*this.upgrade().deref()).__ptr).is_null()) {
            libcc2rs::terminate();
        }
        libcc2rs::rethrow_exception(field!(this, __ptr).cloned());
    }
    pub fn nested_ptr(this: LvalueRef<Const<Self>>) -> ExceptionPtr {
        let this = this.const_cast();
        return field!(this, __ptr).cloned();
    }
}
impl Destructible for std_nested_exception {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&std_nested_exception::__VTABLE_0));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __ptr)));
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
#[byte_size(56)]
pub struct std___with_nested_std_logic_error_ {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std_logic_error,
    #[offset(40)]
    #[byte_size(16)]
    pub __base_1: std_nested_exception,
}
impl std___with_nested_std_logic_error_ {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std___with_nested_std_logic_error_>(
            c"St13__with_nestedISt11logic_errorE",
        ),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std___with_nested_std_logic_error_>(offset_of_field!(
                    std___with_nested_std_logic_error_,
                    __base
                ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___with_nested_std_logic_error_>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_logic_error>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<std_nested_exception>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base_1)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std___with_nested_std_logic_error_>(offset_of_field!(
                    std___with_nested_std_logic_error_,
                    __base
                ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std___with_nested_std_logic_error_>(offset_of_field!(
                    std___with_nested_std_logic_error_,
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
    const __VTABLE_1: std_nested_exception_VTable =
        std_nested_exception_VTable {
            __type: TypeInfo::of::<std___with_nested_std_logic_error_>(
                c"St13__with_nestedISt11logic_errorE",
            ),
            __cast: |__this, __type| {
                let __p = (__this).derived_ptr::<std___with_nested_std_logic_error_>(
                    offset_of_field!(std___with_nested_std_logic_error_, __base_1),
                );
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type == ::std::any::TypeId::of::<std___with_nested_std_logic_error_>() {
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
                let __p = (__this).derived_ptr::<std___with_nested_std_logic_error_>(
                    offset_of_field!(std___with_nested_std_logic_error_, __base_1),
                );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            },
            __destroy: |__this| {
                let __p = (__this).derived_ptr::<std___with_nested_std_logic_error_>(
                    offset_of_field!(std___with_nested_std_logic_error_, __base_1),
                );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
        };
}
impl std___with_nested_std_logic_error_ {
    fn delete_virtual(__p: Ptr<std___with_nested_std_logic_error_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___with_nested_std_logic_error_ {
    fn destroy_virtual(this: LvalueRef<std___with_nested_std_logic_error_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___with_nested_std_logic_error_ {
    pub fn constructor_2(this: Ptr<Self>, object: RvalueRef<std_logic_error>) {
        let object = object.as_pointer();
        std_logic_error::constructor_4(field_ptr!(this, __base), RvalueRef::bind((object).clone()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        std_nested_exception::constructor_1(field_ptr!(this, __base_1));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base_1)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std___with_nested_std_logic_error_::__VTABLE_0));
        field!(field!(this, __base_1), __vptr)
            .write(VPtr::new(&std___with_nested_std_logic_error_::__VTABLE_1));
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___with_nested_std_logic_error_>>,
    ) {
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
        std_nested_exception::constructor_2(
            field_ptr!(this, __base_1),
            LvalueRef::bind(field_ptr!(_a0, __base_1)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base_1)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std___with_nested_std_logic_error_::__VTABLE_0));
        field!(field!(this, __base_1), __vptr)
            .write(VPtr::new(&std___with_nested_std_logic_error_::__VTABLE_1));
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std___with_nested_std_logic_error_>) {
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
        std_nested_exception::constructor_2(
            field_ptr!(this, __base_1),
            LvalueRef::bind(field_ptr!(_a0, __base_1)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base_1)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std___with_nested_std_logic_error_::__VTABLE_0));
        field!(field!(this, __base_1), __vptr)
            .write(VPtr::new(&std___with_nested_std_logic_error_::__VTABLE_1));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std___with_nested_Plain_ {
    #[offset(16)]
    #[byte_size(4)]
    pub __base: Plain,
    #[offset(0)]
    #[byte_size(16)]
    pub __base_1: std_nested_exception,
}
impl std___with_nested_Plain_ {
    const __VTABLE_0: std_nested_exception_VTable = std_nested_exception_VTable {
        __type: TypeInfo::of::<std___with_nested_Plain_>(c"St13__with_nestedI5PlainE"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___with_nested_Plain_>(offset_of_field!(
                std___with_nested_Plain_,
                __base_1
            ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___with_nested_Plain_>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<Plain>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std___with_nested_Plain_>(offset_of_field!(
                std___with_nested_Plain_,
                __base_1
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___with_nested_Plain_>(offset_of_field!(
                std___with_nested_Plain_,
                __base_1
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl std___with_nested_Plain_ {
    fn delete_virtual(__p: Ptr<std___with_nested_Plain_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base_1));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___with_nested_Plain_ {
    fn destroy_virtual(this: LvalueRef<std___with_nested_Plain_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base_1));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___with_nested_Plain_ {
    pub fn constructor_2(this: Ptr<Self>, object: RvalueRef<Plain>) {
        let object = object.as_pointer();
        field!(this, __base).write(object.read());
        std_nested_exception::constructor_1(field_ptr!(this, __base_1));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base_1)));
            }
        });
        field!(field!(this, __base_1), __vptr)
            .write(VPtr::new(&std___with_nested_Plain_::__VTABLE_0));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std___with_nested_Plain_>>) {
        let _a0 = _a0.const_cast();
        field!(this, __base).write(field!(_a0, __base).read());
        std_nested_exception::constructor_2(
            field_ptr!(this, __base_1),
            LvalueRef::bind(field_ptr!(_a0, __base_1)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base_1)));
            }
        });
        field!(field!(this, __base_1), __vptr)
            .write(VPtr::new(&std___with_nested_Plain_::__VTABLE_0));
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std___with_nested_Plain_>) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write({ (*_a0.upgrade().deref()).__base });
        std_nested_exception::constructor_2(
            field_ptr!(this, __base_1),
            LvalueRef::bind(field_ptr!(_a0, __base_1)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base_1)));
            }
        });
        field!(field!(this, __base_1), __vptr)
            .write(VPtr::new(&std___with_nested_Plain_::__VTABLE_0));
    }
}
pub fn __throw_nested_1(object: RvalueRef<std_logic_error>, _a1: TrueType) {
    let object = object.as_pointer();
    let _a1: Value<TrueType> = Rc::new(RefCell::new(_a1));
    ::libcc2rs::throw(
        {
            let __p =
                Ptr::alloc(<std___with_nested_std_logic_error_ as ZeroInitialization>::zero_init());
            std___with_nested_std_logic_error_::constructor_2(
                __p.clone(),
                RvalueRef::bind((object).clone()),
            );
            __p
        },
        "__with_nested<__decay_t<std::logic_error>>",
        [
            ("St13__with_nestedISt11logic_errorE", |__p| Box::new(__p)),
            ("St11logic_error", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
            }),
            ("St16nested_exception", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base_1)))
            }),
            ("St9exception", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)))
            }),
        ],
    );
}
pub fn __throw_nested_2(object: RvalueRef<Plain>, _a1: TrueType) {
    let object = object.as_pointer();
    let _a1: Value<TrueType> = Rc::new(RefCell::new(_a1));
    ::libcc2rs::throw(
        {
            let __p = Ptr::alloc(<std___with_nested_Plain_ as ZeroInitialization>::zero_init());
            std___with_nested_Plain_::constructor_2(__p.clone(), RvalueRef::bind((object).clone()));
            __p
        },
        "__with_nested<__decay_t<Plain>>",
        [
            ("St13__with_nestedI5PlainE", |__p| Box::new(__p)),
            ("5Plain", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
            }),
            ("St16nested_exception", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base_1)))
            }),
        ],
    );
}
pub fn throw_with_nested_3(object: RvalueRef<std_logic_error>) {
    let object = object.as_pointer();
    {
        __throw_nested_1(RvalueRef::bind((object).clone()), TrueType)
    };
}
pub fn throw_with_nested_4(object: RvalueRef<Plain>) {
    let object = object.as_pointer();
    {
        __throw_nested_2(RvalueRef::bind((object).clone()), TrueType)
    };
}
pub fn __rethrow_nested_5(object: LvalueRef<Const<std_exception>>, _a1: TrueType) {
    let object = object.const_cast();
    let _a1: Value<TrueType> = Rc::new(RefCell::new(_a1));
    let mut nested: Ptr<std_nested_exception> = {
        let __p = (object).clone();
        if __p.is_null() {
            Ptr::<std_nested_exception>::null()
        } else {
            let __p = __p.clone();
            let __f = __p.with(|__s| __s.__vptr).get().__cast;
            __f(
                __p.clone(),
                ::std::any::TypeId::of::<std_nested_exception>(),
            )
            .map_or(Ptr::<std_nested_exception>::null(), |__r| {
                *__r.downcast().unwrap()
            })
        }
    };
    if !((nested).is_null()) {
        {
            std_nested_exception::rethrow_nested(LvalueRef::bind((nested).clone()))
        };
    }
}
pub fn rethrow_if_nested_6(object: LvalueRef<Const<std_exception>>) {
    let object = object.const_cast();
    {
        __rethrow_nested_5(LvalueRef::bind((object).clone()), TrueType)
    };
}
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
pub struct std_domain_error {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std_logic_error,
}
impl std_domain_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_domain_error>(c"St12domain_error"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_domain_error>(offset_of_field!(std_domain_error, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_domain_error>() {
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
                .derived_ptr::<std_domain_error>(offset_of_field!(std_domain_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_domain_error>(offset_of_field!(std_domain_error, __base));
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
impl std_domain_error {
    fn delete_virtual(__p: Ptr<std_domain_error>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_domain_error {
    fn destroy_virtual(this: LvalueRef<std_domain_error>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_domain_error {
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
            .write(VPtr::new(&std_domain_error::__VTABLE_0));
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
            .write(VPtr::new(&std_domain_error::__VTABLE_0));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std_domain_error>>) {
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
            .write(VPtr::new(&std_domain_error::__VTABLE_0));
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_domain_error>) {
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
            .write(VPtr::new(&std_domain_error::__VTABLE_0));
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
#[derive(CppRecord, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std_runtime_error {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_exception,
    #[offset(8)]
    #[byte_size(32)]
    __what: Vec<i8>,
}
impl std_runtime_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_runtime_error>(c"St13runtime_error"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_runtime_error>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_runtime_error::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base)),
            ))
        },
    };
    pub fn what_virtual(this: LvalueRef<Const<std_runtime_error>>) -> Ptr<i8> {
        std_exception::what_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std_runtime_error {
    fn delete_virtual(__p: Ptr<std_runtime_error>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_runtime_error {
    fn destroy_virtual(this: LvalueRef<std_runtime_error>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_runtime_error {
    pub fn constructor_1(this: Ptr<Self>, what: LvalueRef<Const<Vec<i8>>>) {
        let what = what.const_cast();
        std_exception::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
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
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_runtime_error>>) {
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        field!(this, __what).write(((*_a0.upgrade().deref()).__what).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
            }
        });
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_runtime_error>) {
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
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
impl Destructible for std_runtime_error {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_Resource_ {}
impl std_default_delete_Resource_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<Resource>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(32usize > 0_usize, "sizeof(T) > 0");;
        {
            let __p = (p).clone();
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
impl std___unique_ptr_data_Resource_ptr__std_default_delete_Resource___true_ {
    pub fn constructor_4_1(
        this: Ptr<Self>,
        mut p: Ptr<Resource>,
        _a1: LvalueRef<std___unique_ptr_data_Resource_ptr__std_default_delete_Resource___true_>,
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
pub struct std___unique_ptr_data_Resource_ptr__std_default_delete_Resource___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<Resource>,
}
impl std___unique_ptr_data_Resource_ptr__std_default_delete_Resource___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<Resource>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<Resource>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_Resource_> =
            Rc::new(RefCell::new(<std_default_delete_Resource_>::default()));
        std_default_delete_Resource_::operator_call(
            LvalueRef::bind(deleter.as_pointer()),
            (p).clone(),
        );
    }
    pub fn __reset(this: LvalueRef<Self>, mut p: Ptr<Resource>) {
        let this = this.as_pointer();
        let mut old: Ptr<Resource> = field!(this, pointer_).cloned();
        field!(this, pointer_).write((p).clone());
        if !((old).is_null()) {
            {
                std___unique_ptr_data_Resource_ptr__std_default_delete_Resource___true_::__destroy(
                    LvalueRef::bind(this.clone()),
                    (old).clone(),
                )
            };
        }
    }
    pub fn __assign_8_class_Resource_ptr_struct_std_default_delete_class_Resource__1(
        this: LvalueRef<Self>,
        mut p: Ptr<Resource>,
        _a1: LvalueRef<std___unique_ptr_data_Resource_ptr__std_default_delete_Resource___true_>,
    ) {
        let this = this.as_pointer();
        let _a1 = _a1.as_pointer();
        {
            std___unique_ptr_data_Resource_ptr__std_default_delete_Resource___true_::__reset(
                LvalueRef::bind(this.clone()),
                (p).clone(),
            )
        };
    }
}
impl std_unique_ptr_Resource__std_default_delete_Resource__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<Resource>) {
        std___unique_ptr_data_Resource_ptr__std_default_delete_Resource___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_Resource__std_default_delete_Resource__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_Resource_ptr__std_default_delete_Resource___true_,
}
impl std_unique_ptr_Resource__std_default_delete_Resource__ {
    pub fn constructor_6(
        this: Ptr<Self>,
        other: RvalueRef<std_unique_ptr_Resource__std_default_delete_Resource__>,
    ) {
        let other = other.as_pointer();
        std___unique_ptr_data_Resource_ptr__std_default_delete_Resource___true_::constructor_4_1(
            field_ptr!(this, data_),
            {
                std_unique_ptr_Resource__std_default_delete_Resource__::release(LvalueRef::bind(
                    (other).clone(),
                ))
            },
            LvalueRef::bind(field_ptr!(other, data_)),
            TrueType,
        );
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<Resource> {
        let this = this.const_cast();
        return field!(field!(this, data_), pointer_).cloned();
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<Resource> {
        let this = this.as_pointer();
        let mut p: Ptr<Resource> = field!(field!(this, data_), pointer_).cloned();
        field!(field!(this, data_), pointer_).write(Ptr::<Resource>::null());
        return p;
    }
}
impl Destructible for std_unique_ptr_Resource__std_default_delete_Resource__ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if !((field!(field!(this, data_), pointer_).cloned()).is_null()) {
            {
                std___unique_ptr_data_Resource_ptr__std_default_delete_Resource___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    field!(field!(this, data_), pointer_).cloned(),
                )
            };
        }
        field!(field!(this, data_), pointer_).write(Ptr::<Resource>::null());
    }
}
impl MoveAssignable for std_unique_ptr_Resource__std_default_delete_Resource__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unique_ptr_Resource__std_default_delete_Resource__>,
    ) -> LvalueRef<std_unique_ptr_Resource__std_default_delete_Resource__> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            std___unique_ptr_data_Resource_ptr__std_default_delete_Resource___true_::__assign_8_class_Resource_ptr_struct_std_default_delete_class_Resource__1 ( LvalueRef::bind(field_ptr!(this , data_) ) ,   { std_unique_ptr_Resource__std_default_delete_Resource__::release ( LvalueRef::bind((other ).clone()) , ) }   , LvalueRef ::bind ( field_ptr!(other , data_) ) , )
        };
        return LvalueRef::bind((this).clone());
    }
}
pub fn make_unique_7(
    __return: Ptr<std_unique_ptr_Resource__std_default_delete_Resource__>,
    args: Ptr<i8>,
) {
    {
        temporary!(__tmp_0: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_unique_ptr_Resource__std_default_delete_Resource__::constructor_3_1(__return.clone(), {
            let __p = Ptr::alloc(<Resource as ZeroInitialization>::zero_init());
            Resource::constructor_1(
                __p.clone(),
                ParameterObject::bind(temporary!(
                    __tmp_0 = Rc::new(RefCell::new({
                        let mut __bytes = (args).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                )),
            );
            __p
        })
    };
    return;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Plain {
    #[offset(0)]
    pub code: i32,
}
pub fn print_8(e: LvalueRef<Const<std_exception>>, mut level: i32) {
    let e = e.const_cast();
    printf!(b"%*s%s\n", level, Ptr::<i8>::from_string_literal(b""), {
        std_exception::what_virtual(LvalueRef::bind((e).clone()))
    });
    match ::libcc2rs::catch::<()>(&["St9exception", "..."], || {
        {
            rethrow_if_nested_6(LvalueRef::bind((e).clone()))
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_exception>>("St9exception") {
                let n: Ptr<std_exception> = (__thrown).clone();
                {
                    print_8(LvalueRef::bind((n).clone()), level + 1)
                };
            } else {
                printf!(b"other\n");
            }
        }
        _ => unreachable!(),
    };
}
pub fn open_9(name: LvalueRef<Const<Vec<i8>>>) {
    let name = name.const_cast();
    match ::libcc2rs::catch::<()>(&["..."], || {
        {
            temporary!(__tmp_1: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<std_runtime_error as ZeroInitialization>::zero_init());
                    std_runtime_error::constructor_1(
                        __p.clone(),
                        LvalueRef::bind(temporary!(
                            __tmp_1 = Rc::new(RefCell::new({
                                let mut __s =
                                    (Ptr::<i8>::from_string_literal(b"cannot open ")).to_c_bytes();
                                __s.extend_from_slice(&(*name.upgrade().deref()));
                                __s
                            }))
                        )),
                    );
                    __p
                },
                "std::runtime_error",
                [
                    ("St13runtime_error", |__p| Box::new(__p)),
                    ("St9exception", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                ],
            )
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            {
                temporary!(__tmp_2: Value<std_logic_error > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_2,
                        std_logic_error::constructor_2(
                            __tmp_2.as_pointer(),
                            Ptr::<i8>::from_string_literal(b"open failed")
                        )
                    );
                    throw_with_nested_3(RvalueRef::bind(__tmp_2.as_pointer()))
                }
            };
        }
        _ => unreachable!(),
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct Transaction {
    #[offset(0)]
    pub before: i32,
}
impl Transaction {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Destructible for Transaction {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        libcc2rs::fprintf(
            libcc2rs::c_stdout(),
            if libcc2rs::uncaught_exceptions() > field!(this, before).read() {
                Ptr::<i8>::from_string_literal(b"rollback\n")
            } else {
                Ptr::<i8>::from_string_literal(b"commit\n")
            },
            &Box::<[VaArg]>::from([]),
        );
    }
}
impl Default for Transaction {
    fn default() -> Self {
        {
            Transaction {
                before: libcc2rs::uncaught_exceptions(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(32)]
pub struct Resource {
    #[offset(0)]
    #[byte_size(32)]
    pub name: Vec<i8>,
}
impl Resource {
    pub fn constructor_1(this: Ptr<Self>, n: ParameterObject<Vec<i8>>) {
        let n = n.as_pointer();
        field!(this, name).write(n.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, name)));
            }
        });
        printf!(b"+%s\n", field_ref!(this, name).decay());
    }
}
impl Destructible for Resource {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        printf!(b"-%s\n", field_ref!(this, name).decay());
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, name)));
    }
}
#[derive(TypeTraits, CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(64)]
pub struct Holder {
    #[offset(0)]
    #[byte_size(32)]
    pub a: Resource,
    #[offset(32)]
    #[byte_size(8)]
    pub b: std_unique_ptr_Resource__std_default_delete_Resource__,
    #[offset(40)]
    #[byte_size(24)]
    pub v: CxxVector<Resource>,
}
impl Holder {
    pub fn constructor_1(this: Ptr<Self>) {
        {
            temporary!(__tmp_3: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            Resource::constructor_1(
                field_ptr!(this, a),
                ParameterObject::bind(temporary!(
                    __tmp_3 = Rc::new(RefCell::new({
                        let mut __bytes = (Ptr::<i8>::from_string_literal(b"a")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                )),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, a)));
            }
        });
        {
            temporary!(__tmp_4: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_unique_ptr_Resource__std_default_delete_Resource__::constructor_3_1(
                field_ptr!(this, b),
                {
                    let __p = Ptr::alloc(<Resource as ZeroInitialization>::zero_init());
                    Resource::constructor_1(
                        __p.clone(),
                        ParameterObject::bind(temporary!(
                            __tmp_4 = Rc::new(RefCell::new({
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"b")).to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            }))
                        )),
                    );
                    __p
                },
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, b)));
            }
        });
        CxxVector::construct(field_ptr!(this, v), ());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, v)));
            }
        });
        {
            throwing_vector_reserve_10(LvalueRef::bind(field_ptr!(this, v)), 2_usize)
        };
        CxxVector::emplace_back(
            (field_ptr!(this, v)).bind_lvalue(),
            (Ptr::<i8>::from_string_literal(b"v0"),),
        );
        ::libcc2rs::throw(
            Ptr::alloc(Plain { code: 3 }),
            "Plain",
            [("5Plain", |__p| Box::new(__p))],
        );
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<Holder>) {
        let _a0 = _a0.as_pointer();
        field!(this, a).write(field_ptr!(_a0, a).with(Clone::clone));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, a)));
            }
        });
        std_unique_ptr_Resource__std_default_delete_Resource__::constructor_6(
            field_ptr!(this, b),
            RvalueRef::bind(field_ptr!(_a0, b)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, b)));
            }
        });
        CxxVector::construct(field_ptr!(this, v), ((field_ptr!(_a0, v)).bind_rvalue(),));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, v)));
            }
        });
    }
}
pub fn checked_div_11(mut a: i32, mut b: i32) -> i32 {
    if b == 0 {
        ::libcc2rs::throw(
            {
                let __p = Ptr::alloc(<std_domain_error as ZeroInitialization>::zero_init());
                std_domain_error::constructor_2(
                    __p.clone(),
                    Ptr::<i8>::from_string_literal(b"division by zero"),
                );
                __p
            },
            "std::domain_error",
            [
                ("St12domain_error", |__p| Box::new(__p)),
                ("St11logic_error", |__p| {
                    Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                }),
                ("St9exception", |__p| {
                    Box::new((__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)))
                }),
            ],
        );
    }
    return a / b;
}
pub fn checked_div_12(mut a: f64, mut b: f64) -> f64 {
    if b == 0_f64 {
        ::libcc2rs::throw(
            {
                let __p = Ptr::alloc(<std_domain_error as ZeroInitialization>::zero_init());
                std_domain_error::constructor_2(
                    __p.clone(),
                    Ptr::<i8>::from_string_literal(b"division by zero"),
                );
                __p
            },
            "std::domain_error",
            [
                ("St12domain_error", |__p| Box::new(__p)),
                ("St11logic_error", |__p| {
                    Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                }),
                ("St9exception", |__p| {
                    Box::new((__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)))
                }),
            ],
        );
    }
    return a / b;
}
pub fn depth_13(mut n: i32) -> i32 {
    object!(r, Resource, |r| {
        temporary!(__tmp_6: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_5: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Resource::constructor_1(
            r.clone(),
            ParameterObject::bind(temporary!(
                __tmp_5 = Rc::new(RefCell::new({
                    let mut __s = (Ptr::<i8>::from_string_literal(b"r")).to_c_bytes();
                    __s.extend_from_slice(
                        &(*temporary!(
                            __tmp_6 = Rc::new(RefCell::new(
                                i32::format_into(n, &mut std::fmt::NumBuffer::new())
                                    .bytes()
                                    .map(|__b| __b as i8)
                                    .chain([0])
                                    .collect::<Vec<_>>()
                            ))
                        )
                        .upgrade()
                        .deref()),
                    );
                    __s
                }))
            )),
        )
    });
    if n == 0 {
        ::libcc2rs::throw(Ptr::alloc(n), "int", [("i", |__p| Box::new(__p))]);
    }
    match ::libcc2rs::catch::<i32>(&["i"], || {
        return ::libcc2rs::Flow::Return({ depth_13(n - 1) });
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Ok(::libcc2rs::Flow::Return(__value)) => {
            return __value;
        }
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<i32>>("i") {
                let e: Ptr<i32> = (__thrown).clone();
                {
                    e.with_mut(|__v| *__v = *__v + n)
                };
                ::libcc2rs::rethrow();
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    panic!("ub: non-void function does not return a value")
}
pub fn seven_14() -> i32 {
    return 7;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    match ::libcc2rs::catch::<()>(&["St9exception"], || {
        {
            temporary!(__tmp_7: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_7 = Rc::new(RefCell::new({
                        let mut __bytes = (Ptr::<i8>::from_string_literal(b"file")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                );
                open_9(LvalueRef::bind(__tmp_7.as_pointer()))
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_exception>>("St9exception") {
                let e: Ptr<std_exception> = (__thrown).clone();
                {
                    print_8(LvalueRef::bind((e).clone()), 0)
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["5Plain"], || {
        {
            temporary!(__tmp_8: Value<Plain > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_8 = Rc::new(RefCell::new(Plain { code: 1 })));
                throw_with_nested_4(RvalueRef::bind(__tmp_8.as_pointer()))
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<Plain>>("5Plain") {
                let p: Ptr<Plain> = (__thrown).clone();
                printf!(b"plain %d\n", field!(p, code).read());
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["i"], || {
        let t: Value<Transaction> = Rc::new(RefCell::new(<Transaction>::default()));
        let _dtor_t = DestroyGuard::new(&t);
        ::libcc2rs::throw(Ptr::alloc(1), "int", [("i", |__p| Box::new(__p))]);
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<i32>>("i") {
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    {
        let t: Value<Transaction> = Rc::new(RefCell::new(<Transaction>::default()));
        let _dtor_t = DestroyGuard::new(&t);
    }
    match ::libcc2rs::catch::<()>(&["5Plain"], || {
        object!(h, Holder::constructor_1());
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<Plain>>("5Plain") {
                let mut p: Plain = __thrown.read();
                printf!(b"plain %d\n", p.code);
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["St11logic_error"], || {
        printf!(b"%d\n", { checked_div_11(7, 2,) });
        printf!(b"%g\n", { checked_div_12(1_f64, 0_f64,) });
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
    match ::libcc2rs::catch::<()>(&["i"], || {
        {
            depth_13(3)
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<i32>>("i") {
                let mut n: i32 = __thrown.read();
                printf!(b"sum %d\n", n);
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    let a: Value<ExceptionPtr> = Rc::new(RefCell::new({
        temporary!(__tmp_9: Value<std_runtime_error > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_9,
                std_runtime_error::constructor_2(
                    __tmp_9.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"x")
                )
            );
            make_exception_ptr_15(ParameterObject::bind(__tmp_9.as_pointer()))
        }
    }));
    let _dtor_a = DestroyGuard::new(&a);
    let b: Value<ExceptionPtr> = Rc::new(RefCell::new((*a.borrow()).clone()));
    let _dtor_b = DestroyGuard::new(&b);
    {
        temporary!(__tmp_10: Value<ExceptionPtr > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d %d\n",
            { ((*a.borrow()) == (*b.borrow())) as i32 },
            ((*a.borrow())
                != (*temporary!(__tmp_10 = Rc::new(RefCell::new(ExceptionPtr::default())))
                    .upgrade()
                    .deref())) as i32
        )
    };
    {
        temporary!(__tmp_11: Value<ExceptionPtr > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (temporary!(__tmp_11 = Rc::new(RefCell::new(ExceptionPtr::default())))).with_mut(|__b0| {
            (*b.borrow_mut()) = ::std::mem::take(__b0);
        })
    };
    printf!(b"%d\n", !(!(*b.borrow()).is_null()) as i32);
    match ::libcc2rs::catch::<()>(
        &["NSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE"],
        || {
            match ::libcc2rs::catch::<()>(
                &["NSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE"],
                || {
                    ::libcc2rs::throw(
                        Ptr::alloc({
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"one")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        }),
                        "std::string",
                        [(
                            "NSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE",
                            |__p| Box::new(__p),
                        )],
                    );
                    ::libcc2rs::Flow::Next
                },
            ) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    if let Some(__thrown) = __caught
                        .get::<Ptr<Vec<i8>>>("NSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE")
                    {
                        let s: Ptr<Vec<i8>> = (__thrown).clone();
                        {
                            let __s = (Ptr::<i8>::from_string_literal(b"two")).to_c_bytes();
                            s.with_mut(|__v: &mut Vec<i8>| __v.append_chars(&__s));
                        };
                        ::libcc2rs::rethrow();
                    } else {
                        unreachable!()
                    }
                }
                _ => unreachable!(),
            };
            ::libcc2rs::Flow::Next
        },
    ) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) =
                __caught.get::<Ptr<Vec<i8>>>("NSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE")
            {
                let s: Ptr<Vec<i8>> = (__thrown).clone();
                printf!(b"%s\n", s.decay());
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    let arr: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2])));
    match ::libcc2rs::catch::<()>(&["Pi"], || {
        ::libcc2rs::throw(
            Ptr::alloc(arr.decay()),
            "int *",
            [
                ("Pi", |__p| Box::new(__p)),
                ("PKi", |__p| Box::new(Ptr::alloc(__p.read()))),
                ("Pv", |__p| Box::new(Ptr::alloc(__p.read().to_any()))),
                ("PKv", |__p| Box::new(Ptr::alloc(__p.read().to_any()))),
            ],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<Ptr<i32>>>("Pi") {
                let mut p: Ptr<i32> = __thrown.read();
                printf!(b"%d\n", elem!(p, 1).read());
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["PFivE"], || {
        ::libcc2rs::throw(
            Ptr::alloc(FnPtr::<fn() -> i32>::new(seven_14)),
            "int (*)()",
            [("PFivE", |__p| Box::new(__p))],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<FnPtr<fn() -> i32>>>("PFivE") {
                let mut f: FnPtr<fn() -> i32> = __thrown.read();
                printf!(
                    b"%d\n",
                    ({ (f).clone() } == { FnPtr::<fn() -> i32>::new(seven_14) }) as i32
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["Dn"], || {
        ::libcc2rs::throw(
            Ptr::alloc(Ptr::<()>::null().to_any()),
            "std::nullptr_t",
            [
                ("Dn", |__p| Box::new(__p)),
                ("Pi", |__p| {
                    Box::new(Ptr::<Ptr<i32>>::alloc(Ptr::<i32>::null()))
                }),
                ("PFivE", |__p| {
                    Box::new(Ptr::<FnPtr<fn() -> i32>>::alloc(
                        FnPtr::<fn() -> i32>::null(),
                    ))
                }),
            ],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<AnyPtr>>("Dn") {
                let p: Value<AnyPtr> = Rc::new(RefCell::new(__thrown.read()));
                printf!(b"null %d\n", (true) as i32);
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["Z4mainE5Base1"], || {
        match ::libcc2rs::catch::<()>(&["Z4mainE5Base2"], || {
            ::libcc2rs::throw(
                Ptr::alloc(<Both_18>::default()),
                "Both",
                [
                    ("Z4mainE4Both", |__p| Box::new(__p)),
                    ("Z4mainE5Base1", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                ],
            );
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                if let Some(__thrown) = __caught.get::<Ptr<Base2_17>>("Z4mainE5Base2") {
                    printf!(b"private\n");
                } else {
                    unreachable!()
                }
            }
            _ => unreachable!(),
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<Base1_16>>("Z4mainE5Base1") {
                let x: Ptr<Base1_16> = (__thrown).clone();
                printf!(b"base1 %d\n", field!(x, a).read());
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["i", "Z4mainE1E"], || {
        ::libcc2rs::throw(
            Ptr::alloc(E_19_A),
            "E",
            [("Z4mainE1E", |__p| Box::new(__p))],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<i32>>("i") {
                printf!(b"int\n");
            } else if let Some(__thrown) = __caught.get::<Ptr<E_19>>("Z4mainE1E") {
                let mut e: E_19 = __thrown.read();
                printf!(b"enum %d\n", e as i32);
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    let f: Value<FnPtr<fn(Ptr<std_unique_ptr_Resource__std_default_delete_Resource__>)>> = Rc::new(
        RefCell::new(FnPtr::<
            fn(Ptr<std_unique_ptr_Resource__std_default_delete_Resource__>),
        >::new(
            |__return: Ptr<std_unique_ptr_Resource__std_default_delete_Resource__>| {
                let p: Ptr<std_unique_ptr_Resource__std_default_delete_Resource__> =
                    __return.clone();
                {
                    make_unique_7(__return.clone(), Ptr::<i8>::from_string_literal(b"moved"))
                };
                let _returned_p = ::libcc2rs::ReturnGuard::new({
                    let __object = __return.clone();
                    move || {
                        Destructible::destroy(ReferenceBinding::bind_lvalue(__object.offset(0)));
                    }
                });
                if (((*({
                    std_unique_ptr_Resource__std_default_delete_Resource__::operator_arrow(
                        LvalueRef::bind((p).clone()),
                    )
                })
                .upgrade()
                .deref())
                .name)
                    .len()
                    - 1)
                    > 3_usize
                {
                    ::libcc2rs::throw(
                        {
                            let __p = Ptr::alloc(<std_unique_ptr_Resource__std_default_delete_Resource__  as ZeroInitialization>::zero_init());
                            std_unique_ptr_Resource__std_default_delete_Resource__::constructor_6(
                                __p.clone(),
                                RvalueRef::bind((p).clone()),
                            );
                            __p
                        },
                        "typename std::remove_reference<std::unique_ptr<Resource, std::default_delete<Resource>> &>::type",
                        [("St10unique_ptrI8ResourceSt14default_deleteIS0_EE", |__p| {
                            Box::new(__p)
                        })],
                    );
                }
                _returned_p.release();
                return;
            },
        )),
    );
    match ::libcc2rs::catch::<()>(
        &["St10unique_ptrI8ResourceSt14default_deleteIS0_EE"],
        || {
            {
                temporary!(__tmp_12: Value<std_unique_ptr_Resource__std_default_delete_Resource__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(__tmp_12, { (*f.borrow()).call(__tmp_12.as_pointer(),) });
                }
            };
            ::libcc2rs::Flow::Next
        },
    ) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) =
                __caught.get::<Ptr<std_unique_ptr_Resource__std_default_delete_Resource__>>(
                    "St10unique_ptrI8ResourceSt14default_deleteIS0_EE",
                )
            {
                let p: Ptr<std_unique_ptr_Resource__std_default_delete_Resource__> =
                    (__thrown).clone();
                printf!(
                    b"got %s\n",
                    field_ref!(
                        {
                            std_unique_ptr_Resource__std_default_delete_Resource__::operator_arrow(
                                LvalueRef::bind((p).clone()),
                            )
                        },
                        name
                    )
                    .decay()
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    {
        let mut i: i32 = 0;
        'loop_: while i < 3 {
            'for_body: {
                switch!(match i {
                    __v if __v == 0 => {
                        match ::libcc2rs::catch::<()>(&["i"], || {
                            ::libcc2rs::throw(Ptr::alloc(i), "int", [("i", |__p| Box::new(__p))]);
                            ::libcc2rs::Flow::Next
                        }) {
                            Ok(::libcc2rs::Flow::Next) => {}
                            Err(__caught) => {
                                if let Some(__thrown) = __caught.get::<Ptr<i32>>("i") {
                                    printf!(b"sw\n");
                                    break;
                                } else {
                                    unreachable!()
                                }
                            }
                            _ => unreachable!(),
                        };
                    }
                    __v if __v == 1 => {
                        printf!(b"one\n");
                        match ::libcc2rs::catch::<()>(&["..."], || {
                            return ::libcc2rs::Flow::Continue;
                            ::libcc2rs::Flow::Next
                        }) {
                            Ok(::libcc2rs::Flow::Next) => {}
                            Ok(::libcc2rs::Flow::Continue) => {
                                break 'for_body;
                            }
                            Err(__caught) => {}
                            _ => unreachable!(),
                        };
                    }
                    _ => {
                        printf!(b"d\n");
                    }
                });
            }
            i.prefix_inc();
        }
    }
    0
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Base1_16 {
    #[offset(0)]
    pub a: i32,
}
impl Base1_16 {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Base1_16 {
    fn default() -> Self {
        { Base1_16 { a: 1 } }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Base2_17 {
    #[offset(0)]
    pub b: i32,
}
impl Base2_17 {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Base2_17 {
    fn default() -> Self {
        { Base2_17 { b: 2 } }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct Both_18 {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: Base1_16,
    #[offset(4)]
    #[byte_size(4)]
    pub __base_1: Base2_17,
}
impl Both_18 {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Both_18 {
    fn default() -> Self {
        {
            Both_18 {
                __base: <Base1_16>::default(),
                __base_1: <Base2_17>::default(),
            }
        }
    }
}
pub type E_19 = i32;
pub const E_19_A: E_19 = 4;
pub fn make_exception_ptr_15(object: ParameterObject<std_runtime_error>) -> ExceptionPtr {
    let object = object.as_pointer();
    match ::libcc2rs::catch::<()>(&["..."], || {
        ::libcc2rs::throw(
            {
                let __p = Ptr::alloc(<std_runtime_error as ZeroInitialization>::zero_init());
                std_runtime_error::constructor_3(__p.clone(), LvalueRef::bind((object).clone()));
                __p
            },
            "std::runtime_error",
            [
                ("St13runtime_error", |__p| Box::new(__p)),
                ("St9exception", |__p| {
                    Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                }),
            ],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            return libcc2rs::current_exception();
        }
        _ => unreachable!(),
    };
    panic!("ub: non-void function does not return a value")
}
pub fn throwing___throw_length_error_20(mut what: Ptr<i8>) {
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
pub fn throwing___throw_bad_alloc_21() {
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
pub fn allocator_max_size_22(_a0: LvalueRef<Const<CxxAllocator<Resource>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(32usize as u64)
        as usize;
}
pub fn allocator_construct_23(
    _a0: LvalueRef<CxxAllocator<Resource>>,
    mut object: Ptr<Resource>,
    args: RvalueRef<Resource>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Resource>();
        (__p.clone()).write({ (*args.upgrade().deref()).clone() });
        __p
    };
}
pub fn allocator_construct_24(
    _a0: LvalueRef<CxxAllocator<Resource>>,
    mut object: Ptr<Resource>,
    args: LvalueRef<Const<Resource>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Resource>();
        (__p.clone()).write({ (*args.upgrade().deref()).clone() });
        __p
    };
}
pub fn allocator_destroy_25(_a0: LvalueRef<CxxAllocator<Resource>>, mut object: Ptr<Resource>) {
    let _a0 = _a0.as_pointer();
    {
        <Resource as Destructible>::destroy(LvalueRef::bind((object).clone()))
    };
}
pub fn throwing_allocator_allocate_26(
    self_: LvalueRef<CxxAllocator<Resource>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<Resource> {
    let self_ = self_.as_pointer();
    if n > ((9223372036854775807_usize as u64).wrapping_div(32usize as u64) as usize) {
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
    if n > (((1_usize << 47) as u64).wrapping_div(32usize as u64) as usize) {
        {
            throwing___throw_bad_alloc_21()
        };
    }
    return <CxxAllocator<Resource> as Cpp17Allocator>::allocate(
        ((self_).clone()).bind_lvalue(),
        n,
    );
}
pub fn allocator_operator_EqualEqual_27(
    _a0: LvalueRef<Const<CxxAllocator<Resource>>>,
    _a1: LvalueRef<Const<CxxAllocator<Resource>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn check_memory_of_vector_28(mut n: usize) {
    if n > (((1_usize << 47) as u64).wrapping_div(32usize as u64) as usize) {
        {
            throwing___throw_bad_alloc_21()
        };
    }
}
pub fn throwing_vector_reserve_10(self_: LvalueRef<CxxVector<Resource>>, mut n: usize) {
    let self_ = self_.as_pointer();
    if ({ n } > { (*self_.upgrade().deref()).max_size() }) {
        {
            throwing___throw_length_error_20(Ptr::<i8>::from_string_literal(b"vector::reserve"))
        };
    }
    ({ check_memory_of_vector_28(n) });
    CxxVector::reserve(((self_).clone()).bind_lvalue(), n);
}
pub struct OrphanRuleMarker;
impl Cpp17EmplaceConstructible<CxxAllocator<Self>, (Ptr<i8>,), OrphanRuleMarker> for Resource {
    fn emplace_construct(a: LvalueRef<CxxAllocator<Self>>, p: Ptr<Self>, __args: (Ptr<i8>,)) {
        let (args,) = __args;
        let a = a.as_pointer();
        {
            temporary!(__tmp_13: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            &({
                let __p = ((p).to_any()).reinterpret_cast::<Self>();
                Resource::constructor_1(
                    __p.clone(),
                    ParameterObject::bind(temporary!(
                        __tmp_13 = Rc::new(RefCell::new({
                            let mut __bytes = (args).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        }))
                    )),
                );
                __p
            })
        };
    }
}
impl Constructor<(RvalueRef<Self>,)> for Resource {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write({ (*args.upgrade().deref()).clone() });
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Resource {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write({ (*args.upgrade().deref()).clone() });
    }
}
pub fn __cpp2rust_init_globals() {}
