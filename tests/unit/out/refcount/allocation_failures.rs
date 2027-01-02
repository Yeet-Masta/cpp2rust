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
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(32)]
pub struct Big {
    #[offset(0)]
    #[byte_size(32)]
    #[array_len(4)]
    pub x: Box<[i64]>,
}
pub fn run_1(mut name: Ptr<i8>, f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["St12length_error", "St9bad_alloc"], || {
        {
            (*f.borrow()).call()
        };
        printf!(b"%s none\n", (name).clone());
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_length_error>>("St12length_error") {
                let e: Ptr<std_length_error> = (__thrown).clone();
                printf!(b"%s length %s\n", (name).clone(), {
                    std_logic_error::what_virtual(LvalueRef::bind(field_ptr!(e, __base)))
                });
            } else if let Some(__thrown) = __caught.get::<Ptr<std_bad_alloc>>("St9bad_alloc") {
                let e: Ptr<std_bad_alloc> = (__thrown).clone();
                printf!(b"%s alloc %s\n", (name).clone(), {
                    std_bad_alloc::what_virtual(LvalueRef::bind((e).clone()))
                });
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn run_2(mut name: Ptr<i8>, f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["St12length_error", "St9bad_alloc"], || {
        {
            (*f.borrow()).call()
        };
        printf!(b"%s none\n", (name).clone());
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_length_error>>("St12length_error") {
                let e: Ptr<std_length_error> = (__thrown).clone();
                printf!(b"%s length %s\n", (name).clone(), {
                    std_logic_error::what_virtual(LvalueRef::bind(field_ptr!(e, __base)))
                });
            } else if let Some(__thrown) = __caught.get::<Ptr<std_bad_alloc>>("St9bad_alloc") {
                let e: Ptr<std_bad_alloc> = (__thrown).clone();
                printf!(b"%s alloc %s\n", (name).clone(), {
                    std_bad_alloc::what_virtual(LvalueRef::bind((e).clone()))
                });
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn run_3(mut name: Ptr<i8>, f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["St12length_error", "St9bad_alloc"], || {
        {
            (*f.borrow()).call()
        };
        printf!(b"%s none\n", (name).clone());
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_length_error>>("St12length_error") {
                let e: Ptr<std_length_error> = (__thrown).clone();
                printf!(b"%s length %s\n", (name).clone(), {
                    std_logic_error::what_virtual(LvalueRef::bind(field_ptr!(e, __base)))
                });
            } else if let Some(__thrown) = __caught.get::<Ptr<std_bad_alloc>>("St9bad_alloc") {
                let e: Ptr<std_bad_alloc> = (__thrown).clone();
                printf!(b"%s alloc %s\n", (name).clone(), {
                    std_bad_alloc::what_virtual(LvalueRef::bind((e).clone()))
                });
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn run_4(mut name: Ptr<i8>, f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["St12length_error", "St9bad_alloc"], || {
        {
            (*f.borrow()).call()
        };
        printf!(b"%s none\n", (name).clone());
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_length_error>>("St12length_error") {
                let e: Ptr<std_length_error> = (__thrown).clone();
                printf!(b"%s length %s\n", (name).clone(), {
                    std_logic_error::what_virtual(LvalueRef::bind(field_ptr!(e, __base)))
                });
            } else if let Some(__thrown) = __caught.get::<Ptr<std_bad_alloc>>("St9bad_alloc") {
                let e: Ptr<std_bad_alloc> = (__thrown).clone();
                printf!(b"%s alloc %s\n", (name).clone(), {
                    std_bad_alloc::what_virtual(LvalueRef::bind((e).clone()))
                });
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn run_5(mut name: Ptr<i8>, f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["St12length_error", "St9bad_alloc"], || {
        {
            (*f.borrow()).call()
        };
        printf!(b"%s none\n", (name).clone());
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_length_error>>("St12length_error") {
                let e: Ptr<std_length_error> = (__thrown).clone();
                printf!(b"%s length %s\n", (name).clone(), {
                    std_logic_error::what_virtual(LvalueRef::bind(field_ptr!(e, __base)))
                });
            } else if let Some(__thrown) = __caught.get::<Ptr<std_bad_alloc>>("St9bad_alloc") {
                let e: Ptr<std_bad_alloc> = (__thrown).clone();
                printf!(b"%s alloc %s\n", (name).clone(), {
                    std_bad_alloc::what_virtual(LvalueRef::bind((e).clone()))
                });
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn run_6(mut name: Ptr<i8>, f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["St12length_error", "St9bad_alloc"], || {
        {
            (*f.borrow()).call()
        };
        printf!(b"%s none\n", (name).clone());
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_length_error>>("St12length_error") {
                let e: Ptr<std_length_error> = (__thrown).clone();
                printf!(b"%s length %s\n", (name).clone(), {
                    std_logic_error::what_virtual(LvalueRef::bind(field_ptr!(e, __base)))
                });
            } else if let Some(__thrown) = __caught.get::<Ptr<std_bad_alloc>>("St9bad_alloc") {
                let e: Ptr<std_bad_alloc> = (__thrown).clone();
                printf!(b"%s alloc %s\n", (name).clone(), {
                    std_bad_alloc::what_virtual(LvalueRef::bind((e).clone()))
                });
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn run_7(mut name: Ptr<i8>, f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["St12length_error", "St9bad_alloc"], || {
        {
            (*f.borrow()).call()
        };
        printf!(b"%s none\n", (name).clone());
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_length_error>>("St12length_error") {
                let e: Ptr<std_length_error> = (__thrown).clone();
                printf!(b"%s length %s\n", (name).clone(), {
                    std_logic_error::what_virtual(LvalueRef::bind(field_ptr!(e, __base)))
                });
            } else if let Some(__thrown) = __caught.get::<Ptr<std_bad_alloc>>("St9bad_alloc") {
                let e: Ptr<std_bad_alloc> = (__thrown).clone();
                printf!(b"%s alloc %s\n", (name).clone(), {
                    std_bad_alloc::what_virtual(LvalueRef::bind((e).clone()))
                });
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn run_8(mut name: Ptr<i8>, f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["St12length_error", "St9bad_alloc"], || {
        {
            (*f.borrow()).call()
        };
        printf!(b"%s none\n", (name).clone());
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_length_error>>("St12length_error") {
                let e: Ptr<std_length_error> = (__thrown).clone();
                printf!(b"%s length %s\n", (name).clone(), {
                    std_logic_error::what_virtual(LvalueRef::bind(field_ptr!(e, __base)))
                });
            } else if let Some(__thrown) = __caught.get::<Ptr<std_bad_alloc>>("St9bad_alloc") {
                let e: Ptr<std_bad_alloc> = (__thrown).clone();
                printf!(b"%s alloc %s\n", (name).clone(), {
                    std_bad_alloc::what_virtual(LvalueRef::bind((e).clone()))
                });
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn run_9(mut name: Ptr<i8>, f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["St12length_error", "St9bad_alloc"], || {
        {
            (*f.borrow()).call()
        };
        printf!(b"%s none\n", (name).clone());
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_length_error>>("St12length_error") {
                let e: Ptr<std_length_error> = (__thrown).clone();
                printf!(b"%s length %s\n", (name).clone(), {
                    std_logic_error::what_virtual(LvalueRef::bind(field_ptr!(e, __base)))
                });
            } else if let Some(__thrown) = __caught.get::<Ptr<std_bad_alloc>>("St9bad_alloc") {
                let e: Ptr<std_bad_alloc> = (__thrown).clone();
                printf!(b"%s alloc %s\n", (name).clone(), {
                    std_bad_alloc::what_virtual(LvalueRef::bind((e).clone()))
                });
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn run_10(mut name: Ptr<i8>, f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["St12length_error", "St9bad_alloc"], || {
        {
            (*f.borrow()).call()
        };
        printf!(b"%s none\n", (name).clone());
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_length_error>>("St12length_error") {
                let e: Ptr<std_length_error> = (__thrown).clone();
                printf!(b"%s length %s\n", (name).clone(), {
                    std_logic_error::what_virtual(LvalueRef::bind(field_ptr!(e, __base)))
                });
            } else if let Some(__thrown) = __caught.get::<Ptr<std_bad_alloc>>("St9bad_alloc") {
                let e: Ptr<std_bad_alloc> = (__thrown).clone();
                printf!(b"%s alloc %s\n", (name).clone(), {
                    std_bad_alloc::what_virtual(LvalueRef::bind((e).clone()))
                });
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn run_11(mut name: Ptr<i8>, f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["St12length_error", "St9bad_alloc"], || {
        {
            (*f.borrow()).call()
        };
        printf!(b"%s none\n", (name).clone());
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_length_error>>("St12length_error") {
                let e: Ptr<std_length_error> = (__thrown).clone();
                printf!(b"%s length %s\n", (name).clone(), {
                    std_logic_error::what_virtual(LvalueRef::bind(field_ptr!(e, __base)))
                });
            } else if let Some(__thrown) = __caught.get::<Ptr<std_bad_alloc>>("St9bad_alloc") {
                let e: Ptr<std_bad_alloc> = (__thrown).clone();
                printf!(b"%s alloc %s\n", (name).clone(), {
                    std_bad_alloc::what_virtual(LvalueRef::bind((e).clone()))
                });
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn run_12(mut name: Ptr<i8>, f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["St12length_error", "St9bad_alloc"], || {
        {
            (*f.borrow()).call()
        };
        printf!(b"%s none\n", (name).clone());
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_length_error>>("St12length_error") {
                let e: Ptr<std_length_error> = (__thrown).clone();
                printf!(b"%s length %s\n", (name).clone(), {
                    std_logic_error::what_virtual(LvalueRef::bind(field_ptr!(e, __base)))
                });
            } else if let Some(__thrown) = __caught.get::<Ptr<std_bad_alloc>>("St9bad_alloc") {
                let e: Ptr<std_bad_alloc> = (__thrown).clone();
                printf!(b"%s alloc %s\n", (name).clone(), {
                    std_bad_alloc::what_virtual(LvalueRef::bind((e).clone()))
                });
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn run_13(mut name: Ptr<i8>, f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["St12length_error", "St9bad_alloc"], || {
        {
            (*f.borrow()).call()
        };
        printf!(b"%s none\n", (name).clone());
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_length_error>>("St12length_error") {
                let e: Ptr<std_length_error> = (__thrown).clone();
                printf!(b"%s length %s\n", (name).clone(), {
                    std_logic_error::what_virtual(LvalueRef::bind(field_ptr!(e, __base)))
                });
            } else if let Some(__thrown) = __caught.get::<Ptr<std_bad_alloc>>("St9bad_alloc") {
                let e: Ptr<std_bad_alloc> = (__thrown).clone();
                printf!(b"%s alloc %s\n", (name).clone(), {
                    std_bad_alloc::what_virtual(LvalueRef::bind((e).clone()))
                });
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn run_14(mut name: Ptr<i8>, f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["St12length_error", "St9bad_alloc"], || {
        {
            (*f.borrow()).call()
        };
        printf!(b"%s none\n", (name).clone());
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_length_error>>("St12length_error") {
                let e: Ptr<std_length_error> = (__thrown).clone();
                printf!(b"%s length %s\n", (name).clone(), {
                    std_logic_error::what_virtual(LvalueRef::bind(field_ptr!(e, __base)))
                });
            } else if let Some(__thrown) = __caught.get::<Ptr<std_bad_alloc>>("St9bad_alloc") {
                let e: Ptr<std_bad_alloc> = (__thrown).clone();
                printf!(b"%s alloc %s\n", (name).clone(), {
                    std_bad_alloc::what_virtual(LvalueRef::bind((e).clone()))
                });
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn run_15(mut name: Ptr<i8>, f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["St12length_error", "St9bad_alloc"], || {
        {
            (*f.borrow()).call()
        };
        printf!(b"%s none\n", (name).clone());
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_length_error>>("St12length_error") {
                let e: Ptr<std_length_error> = (__thrown).clone();
                printf!(b"%s length %s\n", (name).clone(), {
                    std_logic_error::what_virtual(LvalueRef::bind(field_ptr!(e, __base)))
                });
            } else if let Some(__thrown) = __caught.get::<Ptr<std_bad_alloc>>("St9bad_alloc") {
                let e: Ptr<std_bad_alloc> = (__thrown).clone();
                printf!(b"%s alloc %s\n", (name).clone(), {
                    std_bad_alloc::what_virtual(LvalueRef::bind((e).clone()))
                });
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn main() {
    let size: usize = ::std::env::args().map(|arg| arg.len() + 1).sum();
    let args: Value<Box<[i8]>> = Rc::new(RefCell::new(vec![0; size].into_boxed_slice()));
    let args_ptr: Ptr<i8> = args.decay();
    let mut off = 0;
    let argv: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(
        ::std::env::args()
            .map(|arg| {
                let ptr = args_ptr.offset(off);
                ptr.write_c_bytes(arg.as_bytes());
                off += arg.len() + 1;
                ptr
            })
            .chain(::std::iter::once(Ptr::null()))
            .collect(),
    ));
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0(::std::env::args().len() as i32, argv.decay()));
}
fn main_0(argc: i32, _a1: Ptr<Ptr<i8>>) -> i32 {
    libcc2rs::c_setvbuf(libcc2rs::c_stdout(), 2);
    let mut huge: usize =
        ::std::hint::black_box(((1_usize << 61) as usize).wrapping_mul(argc as usize));
    let n: Value<usize> = Rc::new(RefCell::new(::std::hint::black_box(huge)));
    {
        run_1(
            Ptr::<i8>::from_string_literal(b"new"),
            lambda!(
                {
                    let n: Ptr<usize> = n.as_pointer();
                },
                || {
                    let mut p: Ptr<i32> = Ptr::alloc_array(
                        (0..({ checked_array_size_16(n.read()) }))
                            .map(|_| 0_i32)
                            .collect::<Box<[i32]>>(),
                    );
                    printf!(b"%p\n", (p).to_any());
                }
            ),
        )
    };
    {
        run_2(
            Ptr::<i8>::from_string_literal(b"opnew"),
            lambda!(
                {
                    let n: Ptr<usize> = n.as_pointer();
                },
                || {
                    let mut p: AnyPtr = { throwing_operator_New_17(n.read()) };
                    printf!(b"%p\n", (p).clone());
                }
            ),
        )
    };
    {
        run_3(
            Ptr::<i8>::from_string_literal(b"nothrow"),
            lambda!(
                {
                    let n: Ptr<usize> = n.as_pointer();
                },
                || {
                    let mut p: Ptr<i32> = if (n.read()).wrapping_div(4_usize) < 35184372088832_usize
                    {
                        Ptr::alloc_array(
                            (0..(n.read()).wrapping_div(4_usize))
                                .map(|_| 0_i32)
                                .collect::<Box<[i32]>>(),
                        )
                    } else {
                        Ptr::<i32>::null()
                    };
                    printf!(b"%d\n", ((p).is_null()) as i32);
                }
            ),
        )
    };
    {
        run_4(
            Ptr::<i8>::from_string_literal(b"vector"),
            lambda!(
                {
                    let n: Ptr<usize> = n.as_pointer();
                },
                || {
                    object!(v, CxxVector<i32>, |v| CxxVector::construct(v.clone(), ()));
                    {
                        throwing_vector_resize_18(
                            LvalueRef::bind(v.as_pointer()),
                            (n.read()).wrapping_div(2_usize),
                        )
                    };
                }
            ),
        )
    };
    {
        run_5(
            Ptr::<i8>::from_string_literal(b"vector2"),
            lambda!(
                {
                    let n: Ptr<usize> = n.as_pointer();
                },
                || {
                    object!(v, CxxVector<i32>, |v| {
                        temporary!(__tmp_0: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        {
                            temporary!(__tmp_0 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                            throwing_vector_construct_19(
                                v.clone(),
                                (n.read()).wrapping_div(2_usize),
                                LvalueRef::bind(__tmp_0.as_pointer()),
                            )
                        }
                    });
                }
            ),
        )
    };
    {
        run_6(
            Ptr::<i8>::from_string_literal(b"vector3"),
            lambda!(
                {
                    let n: Ptr<usize> = n.as_pointer();
                },
                || {
                    object!(v, CxxVector<i32>, |v| CxxVector::construct(v.clone(), ()));
                    {
                        throwing_vector_reserve_20(
                            LvalueRef::bind(v.as_pointer()),
                            (n.read()).wrapping_div(2_usize),
                        )
                    };
                }
            ),
        )
    };
    {
        run_7(
            Ptr::<i8>::from_string_literal(b"vector4"),
            lambda!(
                {
                    let n: Ptr<usize> = n.as_pointer();
                },
                || {
                    object!(v, CxxVector<Big>, |v| CxxVector::construct(v.clone(), ()));
                    {
                        throwing_vector_resize_21(LvalueRef::bind(v.as_pointer()), n.read())
                    };
                }
            ),
        )
    };
    {
        run_8(
            Ptr::<i8>::from_string_literal(b"vector5"),
            lambda!(
                {
                    let n: Ptr<usize> = n.as_pointer();
                },
                || {
                    object!(v, CxxVector<Big>, |v| {
                        temporary!(__tmp_1: Value<CxxAllocator<Big> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        {
                            temporary!(__tmp_1 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                            throwing_vector_construct_22(
                                v.clone(),
                                n.read(),
                                LvalueRef::bind(__tmp_1.as_pointer()),
                            )
                        }
                    });
                }
            ),
        )
    };
    {
        run_9(
            Ptr::<i8>::from_string_literal(b"vector6"),
            lambda!(
                {
                    let n: Ptr<usize> = n.as_pointer();
                },
                || {
                    object!(v, CxxVector<Big>, |v| CxxVector::construct(v.clone(), ()));
                    {
                        throwing_vector_reserve_23(LvalueRef::bind(v.as_pointer()), n.read())
                    };
                }
            ),
        )
    };
    {
        run_10(
            Ptr::<i8>::from_string_literal(b"string"),
            lambda!(
                {
                    let n: Ptr<usize> = n.as_pointer();
                },
                || {
                    let v: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
                    let _dtor_v = DestroyGuard::new(&v);
                    {
                        throwing_basic_string_resize_24(LvalueRef::bind(v.as_pointer()), n.read())
                    };
                }
            ),
        )
    };
    {
        run_11(
            Ptr::<i8>::from_string_literal(b"string2"),
            lambda!(
                {
                    let n: Ptr<usize> = n.as_pointer();
                },
                || {
                    object!(v, Vec<i8>, |v| {
                        temporary!(__tmp_2: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        {
                            temporary!(__tmp_2 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                            throwing_basic_string_construct_25(
                                v.clone(),
                                n.read(),
                                'a' as i8,
                                LvalueRef::bind(__tmp_2.as_pointer()),
                            )
                        }
                    });
                }
            ),
        )
    };
    {
        run_12(
            Ptr::<i8>::from_string_literal(b"string3"),
            lambda!(
                {
                    let n: Ptr<usize> = n.as_pointer();
                },
                || {
                    let v: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
                    let _dtor_v = DestroyGuard::new(&v);
                    {
                        throwing_basic_string_reserve_26(LvalueRef::bind(v.as_pointer()), n.read())
                    };
                }
            ),
        )
    };
    {
        run_13(
            Ptr::<i8>::from_string_literal(b"alloc"),
            lambda!(
                {
                    let n: Ptr<usize> = n.as_pointer();
                },
                || {
                    let a: Value<CxxAllocator<i32>> =
                        Rc::new(RefCell::new(CxxAllocator::zero_init()));
                    let _dtor_a = DestroyGuard::new(&a);
                    {
                        throwing_allocator_allocate_27(
                            LvalueRef::bind(a.as_pointer()),
                            (n.read()).wrapping_div(2_usize),
                            AnyPtr::default(),
                        )
                    };
                }
            ),
        )
    };
    {
        run_14(
            Ptr::<i8>::from_string_literal(b"nothrow2"),
            lambda!(
                {
                    let n: Ptr<usize> = n.as_pointer();
                },
                || {
                    let mut p: Ptr<Big> = if (n.read()).wrapping_div((1_usize << 58) as usize)
                        < 4398046511104_usize
                    {
                        Ptr::alloc_array(
                            (0..(n.read()).wrapping_div((1_usize << 58) as usize))
                                .map(|_| <Big>::default())
                                .collect::<Box<[Big]>>(),
                        )
                    } else {
                        Ptr::<Big>::null()
                    };
                    printf!(b"%d\n", ((p).is_null()) as i32);
                    p.delete();
                }
            ),
        )
    };
    {
        run_15(
            Ptr::<i8>::from_string_literal(b"malloc"),
            lambda!(
                {
                    let n: Ptr<usize> = n.as_pointer();
                },
                || {
                    let mut p: AnyPtr = libcc2rs::c_malloc(n.read());
                    printf!(b"%d\n", ((p).is_null()) as i32);
                }
            ),
        )
    };
    0
}
pub fn allocator_max_size_28(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub fn allocator_max_size_29(_a0: LvalueRef<Const<CxxAllocator<Big>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(32usize as u64)
        as usize;
}
pub fn allocator_construct_30(_a0: LvalueRef<CxxAllocator<i32>>, mut object: Ptr<i32>) {
    let _a0 = _a0.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<i32>();
        (__p.clone()).write(0_i32);
        __p
    };
}
pub fn allocator_construct_31(
    _a0: LvalueRef<CxxAllocator<i32>>,
    mut object: Ptr<i32>,
    args: RvalueRef<i32>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<i32>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_construct_32(_a0: LvalueRef<CxxAllocator<Big>>, mut object: Ptr<Big>) {
    let _a0 = _a0.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Big>();
        (__p.clone()).write(<Big>::default());
        __p
    };
}
pub fn allocator_construct_33(
    _a0: LvalueRef<CxxAllocator<Big>>,
    mut object: Ptr<Big>,
    args: RvalueRef<Big>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Big>();
        (__p.clone()).write((*args.upgrade().deref()).clone());
        __p
    };
}
pub fn allocator_destroy_34(_a0: LvalueRef<CxxAllocator<i32>>, mut object: Ptr<i32>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_35(_a0: LvalueRef<CxxAllocator<Big>>, mut object: Ptr<Big>) {
    let _a0 = _a0.as_pointer();
}
pub fn throwing_allocator_allocate_27(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<i32> {
    let self_ = self_.as_pointer();
    if n > ((9223372036854775807_usize as u64).wrapping_div(::std::mem::size_of::<i32>() as u64)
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
    if n > (((1_usize << 47) as u64).wrapping_div(::std::mem::size_of::<i32>() as u64) as usize) {
        {
            throwing___throw_bad_alloc_36()
        };
    }
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn throwing_allocator_allocate_37(
    self_: LvalueRef<CxxAllocator<Big>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<Big> {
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
            throwing___throw_bad_alloc_36()
        };
    }
    return <CxxAllocator<Big> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn throwing___throw_length_error_38(mut what: Ptr<i8>) {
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
pub fn throwing___throw_bad_alloc_36() {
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
pub fn throwing___throw_bad_array_new_length_39() {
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
pub fn checked_array_size_16(mut n: usize) -> usize {
    if n > (((-1_i32 as usize) as u64).wrapping_div(::std::mem::size_of::<i32>() as u64) as usize) {
        {
            throwing___throw_bad_array_new_length_39()
        };
    }
    if ((n as u64).wrapping_mul(::std::mem::size_of::<i32>() as u64) >> 47) != 0_u64 {
        {
            throwing___throw_bad_alloc_36()
        };
    }
    return n;
}
pub fn throwing_operator_New_17(mut size: usize) -> AnyPtr {
    'loop_: while true {
        let mut p: AnyPtr = if (size >> 47) == 0_usize {
            libcc2rs::c_malloc(if size != 0_usize { size } else { 1_usize })
        } else {
            AnyPtr::default()
        };
        if !((p).is_null()) {
            return p;
        }
        let mut handler: FnPtr<fn()> = { get_new_handler_40() };
        if (handler).is_null() {
            {
                throwing___throw_bad_alloc_36()
            };
        }
        ({ handler.call() });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn basic_string_max_size_41(_a0: LvalueRef<Const<Vec<i8>>>) -> usize {
    let _a0 = _a0.const_cast();
    return ((((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i8>() as u64) as u64)
        .wrapping_sub(1_u64) as usize;
}
pub fn check_memory_of_string_42(mut n: usize) {
    if n > (((1_usize << 47) as u64).wrapping_div(::std::mem::size_of::<i8>() as u64) as usize) {
        {
            throwing___throw_bad_alloc_36()
        };
    }
}
pub fn throwing_basic_string_construct_25(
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
            throwing___throw_length_error_38(Ptr::<i8>::from_string_literal(
                b"basic_string::_M_create",
            ))
        };
    }
    ({ check_memory_of_string_42(n) });
    __return.write(
        vec![c; (n) as usize]
            .iter()
            .cloned()
            .chain(std::iter::once(0))
            .collect::<Vec<_>>(),
    );
    return;
}
pub fn throwing_basic_string_resize_24(self_: LvalueRef<Vec<i8>>, mut n: usize) {
    let self_ = self_.as_pointer();
    if ({ n } > { ({ basic_string_max_size_41(LvalueRef::bind((self_).clone())) }) as usize }) {
        {
            throwing___throw_length_error_38(Ptr::<i8>::from_string_literal(
                b"basic_string::_M_replace_aux",
            ))
        };
    }
    ({ check_memory_of_string_42(n) });
    {
        let mut __tmp_3 = { n };
        self_.with_mut(|__b0| {
            (*__b0).pop();
            (*__b0).resize((__tmp_3) as usize, 0);
            (*__b0).push(0)
        })
    };
}
pub fn throwing_basic_string_reserve_26(self_: LvalueRef<Vec<i8>>, mut n: usize) {
    let self_ = self_.as_pointer();
    if ({ n } > { ({ basic_string_max_size_41(LvalueRef::bind((self_).clone())) }) as usize }) {
        {
            throwing___throw_length_error_38(Ptr::<i8>::from_string_literal(
                b"basic_string::_M_create",
            ))
        };
    }
    ({ check_memory_of_string_42(n) });
    self_.with_mut(|__b0| (*__b0).reserve(((n) + 1).saturating_sub((*__b0).len())));
}
pub fn check_memory_of_vector_43(mut n: usize) {
    if n > (((1_usize << 47) as u64).wrapping_div(::std::mem::size_of::<i32>() as u64) as usize) {
        {
            throwing___throw_bad_alloc_36()
        };
    }
}
pub fn check_memory_of_vector_44(mut n: usize) {
    if n > (((1_usize << 47) as u64).wrapping_div(32usize as u64) as usize) {
        {
            throwing___throw_bad_alloc_36()
        };
    }
}
pub fn throwing_vector_reserve_20(self_: LvalueRef<CxxVector<i32>>, mut n: usize) {
    let self_ = self_.as_pointer();
    if ({ n } > { (*self_.upgrade().deref()).max_size() }) {
        {
            throwing___throw_length_error_38(Ptr::<i8>::from_string_literal(b"vector::reserve"))
        };
    }
    ({ check_memory_of_vector_43(n) });
    CxxVector::reserve(((self_).clone()).bind_lvalue(), n);
}
pub fn throwing_vector_reserve_23(self_: LvalueRef<CxxVector<Big>>, mut n: usize) {
    let self_ = self_.as_pointer();
    if ({ n } > { (*self_.upgrade().deref()).max_size() }) {
        {
            throwing___throw_length_error_38(Ptr::<i8>::from_string_literal(b"vector::reserve"))
        };
    }
    ({ check_memory_of_vector_44(n) });
    CxxVector::reserve(((self_).clone()).bind_lvalue(), n);
}
pub fn throwing_vector_construct_19(
    __return: Ptr<CxxVector<i32>>,
    mut n: usize,
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
) {
    let allocator = allocator.const_cast();
    if n > ((9223372036854775807_usize as u64).wrapping_div(::std::mem::size_of::<i32>() as u64)
        as usize)
    {
        {
            throwing___throw_length_error_38(Ptr::<i8>::from_string_literal(
                b"cannot create std::vector larger than max_size()",
            ))
        };
    }
    ({ check_memory_of_vector_43(n) });
    CxxVector::construct(__return.clone(), (n,));
    return;
}
pub fn throwing_vector_construct_22(
    __return: Ptr<CxxVector<Big>>,
    mut n: usize,
    allocator: LvalueRef<Const<CxxAllocator<Big>>>,
) {
    let allocator = allocator.const_cast();
    if n > ((9223372036854775807_usize as u64).wrapping_div(32usize as u64) as usize) {
        {
            throwing___throw_length_error_38(Ptr::<i8>::from_string_literal(
                b"cannot create std::vector larger than max_size()",
            ))
        };
    }
    ({ check_memory_of_vector_44(n) });
    CxxVector::construct(__return.clone(), (n,));
    return;
}
pub fn throwing_vector_resize_18(self_: LvalueRef<CxxVector<i32>>, mut n: usize) {
    let self_ = self_.as_pointer();
    if ({ n } > { (*self_.upgrade().deref()).max_size() }) {
        {
            throwing___throw_length_error_38(Ptr::<i8>::from_string_literal(
                b"vector::_M_default_append",
            ))
        };
    }
    ({ check_memory_of_vector_43(n) });
    CxxVector::resize(((self_).clone()).bind_lvalue(), n);
}
pub fn throwing_vector_resize_21(self_: LvalueRef<CxxVector<Big>>, mut n: usize) {
    let self_ = self_.as_pointer();
    if ({ n } > { (*self_.upgrade().deref()).max_size() }) {
        {
            throwing___throw_length_error_38(Ptr::<i8>::from_string_literal(
                b"vector::_M_default_append",
            ))
        };
    }
    ({ check_memory_of_vector_44(n) });
    CxxVector::resize(((self_).clone()).bind_lvalue(), n);
}
pub fn current_new_handler_45() -> LvalueRef<FnPtr<fn()>> {
    return LvalueRef::bind(handler_46.with(|v| v.as_pointer()));
}
pub fn get_new_handler_40() -> FnPtr<fn()> {
    let _noexcept = ::libcc2rs::NoExcept::new();
    return ({ current_new_handler_45() }).as_pointer().read();
}
thread_local!(
    static handler_46: Value<FnPtr<fn()>> = Rc::new(RefCell::new(FnPtr::<fn()>::null()));
);
impl Constructor<()> for Big {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Big {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
pub fn __cpp2rust_init_globals() {}
