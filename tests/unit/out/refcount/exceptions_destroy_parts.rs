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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_Mem_ {}
impl std_default_delete_Mem_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<Mem>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(12usize > 0_usize, "sizeof(T) > 0");;
        {
            let __p = (p).clone();
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_Mem_ptr__std_default_delete_Mem___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<Mem>,
}
impl std___unique_ptr_data_Mem_ptr__std_default_delete_Mem___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<Mem>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<Mem>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_Mem_> =
            Rc::new(RefCell::new(<std_default_delete_Mem_>::default()));
        std_default_delete_Mem_::operator_call(LvalueRef::bind(deleter.as_pointer()), (p).clone());
    }
}
impl std_unique_ptr_Mem__std_default_delete_Mem__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<Mem>) {
        std___unique_ptr_data_Mem_ptr__std_default_delete_Mem___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_Mem__std_default_delete_Mem__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_Mem_ptr__std_default_delete_Mem___true_,
}
impl std_unique_ptr_Mem__std_default_delete_Mem__ {}
impl Destructible for std_unique_ptr_Mem__std_default_delete_Mem__ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if !((field!(field!(this, data_), pointer_).cloned()).is_null()) {
            {
                std___unique_ptr_data_Mem_ptr__std_default_delete_Mem___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    field!(field!(this, data_), pointer_).cloned(),
                )
            };
        }
        field!(field!(this, data_), pointer_).write(Ptr::<Mem>::null());
    }
}
pub fn make_unique_0(__return: Ptr<std_unique_ptr_Mem__std_default_delete_Mem__>) {
    std_unique_ptr_Mem__std_default_delete_Mem__::constructor_3_1(__return.clone(), {
        let __p = Ptr::alloc(<Mem as ZeroInitialization>::zero_init());
        Mem::constructor_1(__p.clone());
        __p
    });
    return;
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
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct X {
    #[offset(0)]
    pub i: i32,
}
impl X {
    pub fn constructor_1(this: Ptr<Self>, mut i: i32) {
        field!(this, i).write(i);
        if i == 3 {
            ::libcc2rs::throw(Ptr::alloc(3), "int", [("i", |__p| Box::new(__p))]);
        }
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<X>>) {
        let o = o.const_cast();
        field!(this, i).write(field!(o, i).read() + 10);
        if field!(o, i).read() == 5 {
            ::libcc2rs::throw(Ptr::alloc(5), "int", [("i", |__p| Box::new(__p))]);
        }
    }
}
impl Destructible for X {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        printf!(b"~%d ", field!(this, i).read());
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
#[byte_size(8)]
pub struct Ag {
    #[offset(0)]
    #[byte_size(4)]
    pub a: X,
    #[offset(4)]
    #[byte_size(4)]
    pub b: X,
}
impl Ag {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Ag>>) {
        let _a0 = _a0.const_cast();
        X::constructor_2(field_ptr!(this, a), LvalueRef::bind(field_ptr!(_a0, a)));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, a)));
            }
        });
        X::constructor_2(field_ptr!(this, b), LvalueRef::bind(field_ptr!(_a0, b)));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, b)));
            }
        });
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Ag>) {
        let _a0 = _a0.as_pointer();
        X::constructor_2(field_ptr!(this, a), LvalueRef::bind(field_ptr!(_a0, a)));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, a)));
            }
        });
        X::constructor_2(field_ptr!(this, b), LvalueRef::bind(field_ptr!(_a0, b)));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, b)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(48)]
pub struct Ag2 {
    #[offset(0)]
    #[byte_size(12)]
    #[array_len(3)]
    pub x: Box<[X]>,
    #[offset(16)]
    #[byte_size(32)]
    pub s: Vec<i8>,
}
impl Ag2 {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Ag2>>) {
        let _a0 = _a0.const_cast();
        for __tmp_0 in 0..3 {
            X::constructor_2(
                field_ptr!(this, x).decay().offset(__tmp_0),
                LvalueRef::bind(array_field_ptr!(_a0, x).offset(__tmp_0)),
            );
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, x)));
            }
        });
        field!(this, s).write(((*_a0.upgrade().deref()).s).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, s)));
            }
        });
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Ag2>) {
        let _a0 = _a0.as_pointer();
        for __tmp_1 in 0..3 {
            X::constructor_2(
                field_ptr!(this, x).decay().offset(__tmp_1),
                LvalueRef::bind(array_field_ptr!(_a0, x).offset(__tmp_1)),
            );
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, x)));
            }
        });
        field!(this, s).write(field!(_a0, s).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, s)));
            }
        });
    }
}
pub fn f_2(_a0: ParameterObject<X>, _a1: ParameterObject<X>) {
    let _a0 = _a0.as_pointer();
    let _a1 = _a1.as_pointer();
}
pub fn g_3(_a0: LvalueRef<Const<X>>, _a1: LvalueRef<Const<X>>) -> i32 {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return 0;
}
pub fn t_4(f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["i", "St9exception"], || {
        {
            (*f.borrow()).call()
        };
        printf!(b"ok\n");
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<i32>>("i") {
                let mut i: i32 = __thrown.read();
                printf!(b"| %d\n", i);
            } else if let Some(__thrown) = __caught.get::<Ptr<std_exception>>("St9exception") {
                let e: Ptr<std_exception> = (__thrown).clone();
                printf!(b"| %s\n", {
                    std_exception::what_virtual(LvalueRef::bind((e).clone()))
                });
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn t_5(f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["i", "St9exception"], || {
        {
            (*f.borrow()).call()
        };
        printf!(b"ok\n");
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<i32>>("i") {
                let mut i: i32 = __thrown.read();
                printf!(b"| %d\n", i);
            } else if let Some(__thrown) = __caught.get::<Ptr<std_exception>>("St9exception") {
                let e: Ptr<std_exception> = (__thrown).clone();
                printf!(b"| %s\n", {
                    std_exception::what_virtual(LvalueRef::bind((e).clone()))
                });
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn t_6(f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["i", "St9exception"], || {
        {
            (*f.borrow()).call()
        };
        printf!(b"ok\n");
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<i32>>("i") {
                let mut i: i32 = __thrown.read();
                printf!(b"| %d\n", i);
            } else if let Some(__thrown) = __caught.get::<Ptr<std_exception>>("St9exception") {
                let e: Ptr<std_exception> = (__thrown).clone();
                printf!(b"| %s\n", {
                    std_exception::what_virtual(LvalueRef::bind((e).clone()))
                });
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn t_7(f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["i", "St9exception"], || {
        {
            (*f.borrow()).call()
        };
        printf!(b"ok\n");
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<i32>>("i") {
                let mut i: i32 = __thrown.read();
                printf!(b"| %d\n", i);
            } else if let Some(__thrown) = __caught.get::<Ptr<std_exception>>("St9exception") {
                let e: Ptr<std_exception> = (__thrown).clone();
                printf!(b"| %s\n", {
                    std_exception::what_virtual(LvalueRef::bind((e).clone()))
                });
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn t_8(f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["i", "St9exception"], || {
        {
            (*f.borrow()).call()
        };
        printf!(b"ok\n");
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<i32>>("i") {
                let mut i: i32 = __thrown.read();
                printf!(b"| %d\n", i);
            } else if let Some(__thrown) = __caught.get::<Ptr<std_exception>>("St9exception") {
                let e: Ptr<std_exception> = (__thrown).clone();
                printf!(b"| %s\n", {
                    std_exception::what_virtual(LvalueRef::bind((e).clone()))
                });
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn t_9(f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["i", "St9exception"], || {
        {
            (*f.borrow()).call()
        };
        printf!(b"ok\n");
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<i32>>("i") {
                let mut i: i32 = __thrown.read();
                printf!(b"| %d\n", i);
            } else if let Some(__thrown) = __caught.get::<Ptr<std_exception>>("St9exception") {
                let e: Ptr<std_exception> = (__thrown).clone();
                printf!(b"| %s\n", {
                    std_exception::what_virtual(LvalueRef::bind((e).clone()))
                });
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn t_10(f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["i", "St9exception"], || {
        {
            (*f.borrow()).call()
        };
        printf!(b"ok\n");
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<i32>>("i") {
                let mut i: i32 = __thrown.read();
                printf!(b"| %d\n", i);
            } else if let Some(__thrown) = __caught.get::<Ptr<std_exception>>("St9exception") {
                let e: Ptr<std_exception> = (__thrown).clone();
                printf!(b"| %s\n", {
                    std_exception::what_virtual(LvalueRef::bind((e).clone()))
                });
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn t_11(f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["i", "St9exception"], || {
        {
            (*f.borrow()).call()
        };
        printf!(b"ok\n");
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<i32>>("i") {
                let mut i: i32 = __thrown.read();
                printf!(b"| %d\n", i);
            } else if let Some(__thrown) = __caught.get::<Ptr<std_exception>>("St9exception") {
                let e: Ptr<std_exception> = (__thrown).clone();
                printf!(b"| %s\n", {
                    std_exception::what_virtual(LvalueRef::bind((e).clone()))
                });
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn t_12(f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["i", "St9exception"], || {
        {
            (*f.borrow()).call()
        };
        printf!(b"ok\n");
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<i32>>("i") {
                let mut i: i32 = __thrown.read();
                printf!(b"| %d\n", i);
            } else if let Some(__thrown) = __caught.get::<Ptr<std_exception>>("St9exception") {
                let e: Ptr<std_exception> = (__thrown).clone();
                printf!(b"| %s\n", {
                    std_exception::what_virtual(LvalueRef::bind((e).clone()))
                });
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn t_13(f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["i", "St9exception"], || {
        {
            (*f.borrow()).call()
        };
        printf!(b"ok\n");
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<i32>>("i") {
                let mut i: i32 = __thrown.read();
                printf!(b"| %d\n", i);
            } else if let Some(__thrown) = __caught.get::<Ptr<std_exception>>("St9exception") {
                let e: Ptr<std_exception> = (__thrown).clone();
                printf!(b"| %s\n", {
                    std_exception::what_virtual(LvalueRef::bind((e).clone()))
                });
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn t_14(f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["i", "St9exception"], || {
        {
            (*f.borrow()).call()
        };
        printf!(b"ok\n");
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<i32>>("i") {
                let mut i: i32 = __thrown.read();
                printf!(b"| %d\n", i);
            } else if let Some(__thrown) = __caught.get::<Ptr<std_exception>>("St9exception") {
                let e: Ptr<std_exception> = (__thrown).clone();
                printf!(b"| %s\n", {
                    std_exception::what_virtual(LvalueRef::bind((e).clone()))
                });
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn t_15(f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["i", "St9exception"], || {
        {
            (*f.borrow()).call()
        };
        printf!(b"ok\n");
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<i32>>("i") {
                let mut i: i32 = __thrown.read();
                printf!(b"| %d\n", i);
            } else if let Some(__thrown) = __caught.get::<Ptr<std_exception>>("St9exception") {
                let e: Ptr<std_exception> = (__thrown).clone();
                printf!(b"| %s\n", {
                    std_exception::what_virtual(LvalueRef::bind((e).clone()))
                });
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn t_16(f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["i", "St9exception"], || {
        {
            (*f.borrow()).call()
        };
        printf!(b"ok\n");
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<i32>>("i") {
                let mut i: i32 = __thrown.read();
                printf!(b"| %d\n", i);
            } else if let Some(__thrown) = __caught.get::<Ptr<std_exception>>("St9exception") {
                let e: Ptr<std_exception> = (__thrown).clone();
                printf!(b"| %s\n", {
                    std_exception::what_virtual(LvalueRef::bind((e).clone()))
                });
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn t_17(f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["i", "St9exception"], || {
        {
            (*f.borrow()).call()
        };
        printf!(b"ok\n");
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<i32>>("i") {
                let mut i: i32 = __thrown.read();
                printf!(b"| %d\n", i);
            } else if let Some(__thrown) = __caught.get::<Ptr<std_exception>>("St9exception") {
                let e: Ptr<std_exception> = (__thrown).clone();
                printf!(b"| %s\n", {
                    std_exception::what_virtual(LvalueRef::bind((e).clone()))
                });
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn t_18(f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["i", "St9exception"], || {
        {
            (*f.borrow()).call()
        };
        printf!(b"ok\n");
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<i32>>("i") {
                let mut i: i32 = __thrown.read();
                printf!(b"| %d\n", i);
            } else if let Some(__thrown) = __caught.get::<Ptr<std_exception>>("St9exception") {
                let e: Ptr<std_exception> = (__thrown).clone();
                printf!(b"| %s\n", {
                    std_exception::what_virtual(LvalueRef::bind((e).clone()))
                });
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
#[byte_size(12)]
pub struct Mem {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(2)]
    pub x: Box<[X]>,
    #[offset(8)]
    #[byte_size(4)]
    pub y: X,
}
impl Mem {
    pub fn constructor_1(this: Ptr<Self>) {
        {
            let mut _elements = ::libcc2rs::ElementsGuard::new({
                let __first = field_ptr!(this, x).decay().offset(0);
                move |__i| {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__first.offset(__i)));
                }
            });
            X::constructor_1(field_ptr!(this, x).decay().offset(0), 1);
            _elements.constructed();
            X::constructor_1(field_ptr!(this, x).decay().offset(1), 2);
            _elements.constructed();
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, x)));
            }
        });
        X::constructor_1(field_ptr!(this, y), 3);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, y)));
            }
        });
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<Mem>>) {
        let _a0 = _a0.const_cast();
        for __tmp_2 in 0..2 {
            X::constructor_2(
                field_ptr!(this, x).decay().offset(__tmp_2),
                LvalueRef::bind(array_field_ptr!(_a0, x).offset(__tmp_2)),
            );
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, x)));
            }
        });
        X::constructor_2(field_ptr!(this, y), LvalueRef::bind(field_ptr!(_a0, y)));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, y)));
            }
        });
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<Mem>) {
        let _a0 = _a0.as_pointer();
        for __tmp_3 in 0..2 {
            X::constructor_2(
                field_ptr!(this, x).decay().offset(__tmp_3),
                LvalueRef::bind(array_field_ptr!(_a0, x).offset(__tmp_3)),
            );
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, x)));
            }
        });
        X::constructor_2(field_ptr!(this, y), LvalueRef::bind(field_ptr!(_a0, y)));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, y)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct Dt {
    #[offset(0)]
    #[byte_size(4)]
    pub q: X,
}
impl Dt {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Dt>>) {
        let _a0 = _a0.const_cast();
        X::constructor_2(field_ptr!(this, q), LvalueRef::bind(field_ptr!(_a0, q)));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, q)));
            }
        });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        X::constructor_1(field_ptr!(this, q), 8);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, q)));
            }
        });
    }
}
impl Destructible for Dt {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        let _member = ::libcc2rs::ScopeGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, q)));
            }
        });
        object!(l, X::constructor_1(7));
        if field!(field!(this, q), i).read() == 8 {
            return;
        }
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyDefaultConstructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(1)]
pub struct Dm_I {}
impl Destructible for Dm_I {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ::libcc2rs::throw(Ptr::alloc(4), "int", [("i", |__p| Box::new(__p))]);
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[throwing_destructor]
#[memberwise(move_assign, copy_assign)]
#[byte_size(12)]
pub struct Dm {
    #[offset(0)]
    #[byte_size(4)]
    pub q: X,
    #[offset(4)]
    #[byte_size(1)]
    pub i: Dm_I,
    #[offset(8)]
    #[byte_size(4)]
    pub r: X,
}
impl Dm {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Dm>>) {
        let _a0 = _a0.const_cast();
        X::constructor_2(field_ptr!(this, q), LvalueRef::bind(field_ptr!(_a0, q)));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, q)));
            }
        });
        field!(this, i).write(field!(_a0, i).cloned());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, i)));
            }
        });
        X::constructor_2(field_ptr!(this, r), LvalueRef::bind(field_ptr!(_a0, r)));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, r)));
            }
        });
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Dm>) {
        let _a0 = _a0.as_pointer();
        X::constructor_2(field_ptr!(this, q), LvalueRef::bind(field_ptr!(_a0, q)));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, q)));
            }
        });
        field!(this, i).write(field_ptr!(_a0, i).with(Clone::clone));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, i)));
            }
        });
        X::constructor_2(field_ptr!(this, r), LvalueRef::bind(field_ptr!(_a0, r)));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, r)));
            }
        });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        X::constructor_1(field_ptr!(this, q), 8);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, q)));
            }
        });
        field!(this, i).write(<Dm_I>::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, i)));
            }
        });
        X::constructor_1(field_ptr!(this, r), 9);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, r)));
            }
        });
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        t_4(FnPtr::<fn()>::new(|| {
            let a: Value<Box<[X]>> = Rc::new(RefCell::new(
                (0..3).map(|_| ZeroInitialization::zero_init()).collect(),
            ));
            {
                let mut _elements = ::libcc2rs::ElementsGuard::new({
                    let __first = a.as_pointer().decay().offset(0);
                    move |__i| {
                        Destructible::destroy(ReferenceBinding::bind_lvalue(__first.offset(__i)));
                    }
                });
                X::constructor_1(a.as_pointer().decay().offset(0), 1);
                _elements.constructed();
                X::constructor_1(a.as_pointer().decay().offset(1), 2);
                _elements.constructed();
                X::constructor_1(a.as_pointer().decay().offset(2), 3);
                _elements.constructed();
            };
            let _dtor_a = DestroyGuard::new(&a);
        }))
    };
    {
        t_5(FnPtr::<fn()>::new(|| {
            let a: Value<Box<[Box<[X]>]>> = Rc::new(RefCell::new(
                (0..2)
                    .map(|_| (0..2).map(|_| ZeroInitialization::zero_init()).collect())
                    .collect(),
            ));
            {
                let mut _elements = ::libcc2rs::ElementsGuard::new({
                    let __first = a.as_pointer().decay().offset(0);
                    move |__i| {
                        Destructible::destroy(ReferenceBinding::bind_lvalue(__first.offset(__i)));
                    }
                });
                {
                    let mut _elements = ::libcc2rs::ElementsGuard::new({
                        let __first = a.as_pointer().decay().offset(0).decay().offset(0);
                        move |__i| {
                            Destructible::destroy(ReferenceBinding::bind_lvalue(
                                __first.offset(__i),
                            ));
                        }
                    });
                    X::constructor_1(a.as_pointer().decay().offset(0).decay().offset(0), 1);
                    _elements.constructed();
                    X::constructor_1(a.as_pointer().decay().offset(0).decay().offset(1), 2);
                    _elements.constructed();
                };
                _elements.constructed();
                {
                    let mut _elements = ::libcc2rs::ElementsGuard::new({
                        let __first = a.as_pointer().decay().offset(1).decay().offset(0);
                        move |__i| {
                            Destructible::destroy(ReferenceBinding::bind_lvalue(
                                __first.offset(__i),
                            ));
                        }
                    });
                    X::constructor_1(a.as_pointer().decay().offset(1).decay().offset(0), 4);
                    _elements.constructed();
                    X::constructor_1(a.as_pointer().decay().offset(1).decay().offset(1), 3);
                    _elements.constructed();
                };
                _elements.constructed();
            };
            let _dtor_a = DestroyGuard::new(&a);
        }))
    };
    {
        t_6(FnPtr::<fn()>::new(|| {
            object!(a, Ag, |a| {
                X::constructor_1(field_ptr!(a.clone(), a), 1);
                let _unwind = ::libcc2rs::UnwindGuard::new({
                    let __field = field_ptr!(a.clone(), a);
                    move || {
                        Destructible::destroy(ReferenceBinding::bind_lvalue(__field.offset(0)));
                    }
                });
                X::constructor_1(field_ptr!(a.clone(), b), 3);
                let _unwind = ::libcc2rs::UnwindGuard::new({
                    let __field = field_ptr!(a.clone(), b);
                    move || {
                        Destructible::destroy(ReferenceBinding::bind_lvalue(__field.offset(0)));
                    }
                });
            });
        }))
    };
    {
        t_7(FnPtr::<fn()>::new(|| {
            object!(a, Ag2, |a| {
                {
                    let mut _elements = ::libcc2rs::ElementsGuard::new({
                        let __first = field_ptr!(a.clone(), x).decay().offset(0);
                        move |__i| {
                            Destructible::destroy(ReferenceBinding::bind_lvalue(
                                __first.offset(__i),
                            ));
                        }
                    });
                    X::constructor_1(field_ptr!(a.clone(), x).decay().offset(0), 1);
                    _elements.constructed();
                    X::constructor_1(field_ptr!(a.clone(), x).decay().offset(1), 2);
                    _elements.constructed();
                    X::constructor_1(field_ptr!(a.clone(), x).decay().offset(2), 3);
                    _elements.constructed();
                };
                let _unwind = ::libcc2rs::UnwindGuard::new({
                    let __field = field_ptr!(a.clone(), x);
                    move || {
                        Destructible::destroy(ReferenceBinding::bind_lvalue(__field.offset(0)));
                    }
                });
                (field_ptr!(a.clone(), s)).write({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"x")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                });
                let _unwind = ::libcc2rs::UnwindGuard::new({
                    let __field = field_ptr!(a.clone(), s);
                    move || {
                        Destructible::destroy(ReferenceBinding::bind_lvalue(__field.offset(0)));
                    }
                });
            });
        }))
    };
    {
        t_8(FnPtr::<fn()>::new(|| {
            object!(a, Ag2, |a| {
                {
                    let mut _elements = ::libcc2rs::ElementsGuard::new({
                        let __first = field_ptr!(a.clone(), x).decay().offset(0);
                        move |__i| {
                            Destructible::destroy(ReferenceBinding::bind_lvalue(
                                __first.offset(__i),
                            ));
                        }
                    });
                    X::constructor_1(field_ptr!(a.clone(), x).decay().offset(0), 1);
                    _elements.constructed();
                    X::constructor_1(field_ptr!(a.clone(), x).decay().offset(1), 2);
                    _elements.constructed();
                    X::constructor_1(field_ptr!(a.clone(), x).decay().offset(2), 4);
                    _elements.constructed();
                };
                let _unwind = ::libcc2rs::UnwindGuard::new({
                    let __field = field_ptr!(a.clone(), x);
                    move || {
                        Destructible::destroy(ReferenceBinding::bind_lvalue(__field.offset(0)));
                    }
                });
                (field_ptr!(a.clone(), s)).write({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"x")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                });
                let _unwind = ::libcc2rs::UnwindGuard::new({
                    let __field = field_ptr!(a.clone(), s);
                    move || {
                        Destructible::destroy(ReferenceBinding::bind_lvalue(__field.offset(0)));
                    }
                });
            });
        }))
    };
    {
        t_9(FnPtr::<fn()>::new(|| {
            {
                temporary!(__tmp_4: Value<X > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_5: Value<X > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(__tmp_4, X::constructor_1(__tmp_4.as_pointer(), 1));
                    temporary!(__tmp_5, X::constructor_1(__tmp_5.as_pointer(), 2));
                    f_2(
                        ParameterObject::bind(__tmp_4.as_pointer()),
                        ParameterObject::bind(__tmp_5.as_pointer()),
                    )
                }
            };
        }))
    };
    {
        t_10(FnPtr::<fn()>::new(|| {
            {
                temporary!(__tmp_6: Value<X > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_7: Value<X > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(__tmp_6, X::constructor_1(__tmp_6.as_pointer(), 1));
                    temporary!(__tmp_7, X::constructor_1(__tmp_7.as_pointer(), 3));
                    g_3(
                        LvalueRef::bind(__tmp_6.as_pointer()),
                        LvalueRef::bind(__tmp_7.as_pointer()),
                    )
                }
            };
        }))
    };
    {
        t_11(FnPtr::<fn()>::new(|| {
            object!(x, X::constructor_1(5));
            let y: Value<Box<[X]>> = Rc::new(RefCell::new(
                (0..2).map(|_| ZeroInitialization::zero_init()).collect(),
            ));
            {
                let mut _elements = ::libcc2rs::ElementsGuard::new({
                    let __first = y.as_pointer().decay().offset(0);
                    move |__i| {
                        Destructible::destroy(ReferenceBinding::bind_lvalue(__first.offset(__i)));
                    }
                });
                X::constructor_1(y.as_pointer().decay().offset(0), 1);
                _elements.constructed();
                X::constructor_2(
                    y.as_pointer().decay().offset(1),
                    LvalueRef::bind(x.as_pointer()),
                );
                _elements.constructed();
            };
            let _dtor_y = DestroyGuard::new(&y);
        }))
    };
    {
        t_12(FnPtr::<fn()>::new(|| {
            object!(m, Mem::constructor_1());
        }))
    };
    {
        t_13(FnPtr::<fn()>::new(|| {
            object!(d, Dt::constructor_1());
        }))
    };
    {
        t_14(FnPtr::<fn()>::new(|| {
            object!(d, Dm::constructor_1());
        }))
    };
    {
        t_15(FnPtr::<fn()>::new(|| {
            let mut p: Ptr<X> = Ptr::alloc_array({
                let __v: Value<Box<[X]>> = Rc::new(RefCell::new(
                    (0..3).map(|_| ZeroInitialization::zero_init()).collect(),
                ));
                {
                    let mut _elements = ::libcc2rs::ElementsGuard::new({
                        let __first = __v.as_pointer().decay().offset(0);
                        move |__i| {
                            Destructible::destroy(ReferenceBinding::bind_lvalue(
                                __first.offset(__i),
                            ));
                        }
                    });
                    X::constructor_1(__v.as_pointer().decay().offset(0), 1);
                    _elements.constructed();
                    X::constructor_1(__v.as_pointer().decay().offset(1), 2);
                    _elements.constructed();
                    X::constructor_1(__v.as_pointer().decay().offset(2), 3);
                    _elements.constructed();
                };
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            });
            {
                let __p = (p).clone();
                if !__p.is_null() {
                    for __i in (0..__p.len()).rev() {
                        Destructible::destroy(ReferenceBinding::bind_lvalue(
                            __p.offset(__i as isize),
                        ));
                    }
                    __p.delete();
                }
            };
        }))
    };
    {
        t_16(FnPtr::<fn()>::new(|| {
            object!(p, std_unique_ptr_Mem__std_default_delete_Mem__, |p| ({
                make_unique_0(p.clone())
            }));
        }))
    };
    {
        t_17(FnPtr::<fn()>::new(|| {
            object!(v, CxxVector<X>, |v| CxxVector::construct(v.clone(), ()));
            {
                throwing_vector_reserve_19(LvalueRef::bind(v.as_pointer()), 4_usize)
            };
            CxxVector::emplace_back(
                (v.as_pointer()).bind_lvalue(),
                (<RvalueRef<i32>>::bind(
                    (Rc::new(RefCell::new(1))).as_pointer(),
                ),),
            );
            CxxVector::emplace_back(
                (v.as_pointer()).bind_lvalue(),
                (<RvalueRef<i32>>::bind(
                    (Rc::new(RefCell::new(2))).as_pointer(),
                ),),
            );
            CxxVector::emplace_back(
                (v.as_pointer()).bind_lvalue(),
                (<RvalueRef<i32>>::bind(
                    (Rc::new(RefCell::new(3))).as_pointer(),
                ),),
            );
        }))
    };
    {
        t_18({
            FnPtr::<fn()>::new(|| {
                object!(x, X::constructor_1(5));
                let l: Value<FnPtr<fn() -> i32>> = Rc::new(RefCell::new(lambda!(
                    {
                        #[copy_constructor(X::constructor_2)]
                        let x: Value<X> = Rc::new(RefCell::new({
                            let __v: Value<X> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            X::constructor_2(__v.as_pointer(), LvalueRef::bind(x.as_pointer()));
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        }));
                    },
                    || -> i32 {
                        return { (*x.borrow()).i };
                    }
                )));
                let _dtor_l = DestroyGuard::new(&l);
                printf!(b"%d", { (*l.borrow()).call() });
            })
        })
    };
    return 0;
}
pub fn allocator_max_size_20(_a0: LvalueRef<Const<CxxAllocator<X>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(4usize as u64)
        as usize;
}
pub fn allocator_construct_21(
    _a0: LvalueRef<CxxAllocator<X>>,
    mut object: Ptr<X>,
    args: RvalueRef<X>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<X>();
        X::constructor_2(__p.clone(), LvalueRef::bind((args).clone()));
        __p
    };
}
pub fn allocator_construct_22(
    _a0: LvalueRef<CxxAllocator<X>>,
    mut object: Ptr<X>,
    args: LvalueRef<Const<X>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<X>();
        X::constructor_2(__p.clone(), LvalueRef::bind((args).clone()));
        __p
    };
}
pub fn allocator_destroy_23(_a0: LvalueRef<CxxAllocator<X>>, mut object: Ptr<X>) {
    let _a0 = _a0.as_pointer();
    {
        <X as Destructible>::destroy(LvalueRef::bind((object).clone()))
    };
}
pub fn throwing_allocator_allocate_24(
    self_: LvalueRef<CxxAllocator<X>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<X> {
    let self_ = self_.as_pointer();
    if n > ((9223372036854775807_usize as u64).wrapping_div(4usize as u64) as usize) {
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
    if n > (((1_usize << 47) as u64).wrapping_div(4usize as u64) as usize) {
        {
            throwing___throw_bad_alloc_25()
        };
    }
    return <CxxAllocator<X> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn throwing___throw_length_error_26(mut what: Ptr<i8>) {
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
pub fn throwing___throw_bad_alloc_25() {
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
pub fn check_memory_of_vector_27(mut n: usize) {
    if n > (((1_usize << 47) as u64).wrapping_div(4usize as u64) as usize) {
        {
            throwing___throw_bad_alloc_25()
        };
    }
}
pub fn throwing_vector_reserve_19(self_: LvalueRef<CxxVector<X>>, mut n: usize) {
    let self_ = self_.as_pointer();
    if ({ n } > { (*self_.upgrade().deref()).max_size() }) {
        {
            throwing___throw_length_error_26(Ptr::<i8>::from_string_literal(b"vector::reserve"))
        };
    }
    ({ check_memory_of_vector_27(n) });
    CxxVector::reserve(((self_).clone()).bind_lvalue(), n);
}
pub struct OrphanRuleMarker;
impl Cpp17EmplaceConstructible<CxxAllocator<Self>, (RvalueRef<i32>,), OrphanRuleMarker> for X {
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        p: Ptr<Self>,
        __args: (RvalueRef<i32>,),
    ) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            X::constructor_1(__p.clone(), args.read());
            __p
        });
    }
}
impl Constructor<(RvalueRef<Self>,)> for X {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        X::constructor_2(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for X {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        X::constructor_2(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
impl MoveAssignable for std_unique_ptr_Mem__std_default_delete_Mem__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_Mem__std_default_delete_Mem__::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {}
