#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std_exception {
    pub __vptr: VPtr<std_exception_VTable>,
}
pub struct std_exception_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std_exception, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std_exception),
    pub __destroy: unsafe fn(*mut std_exception),
    pub what: unsafe fn(LvalueRef<Const<std_exception>>) -> *const libc::c_char,
}
impl std_exception {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_exception>(c"St9exception"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_exception::what(LvalueRef::bind(__this.as_ptr() as *const std_exception))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_exception>>) -> *const libc::c_char {
        let __f = (*(this.as_ptr() as *const std_exception)).__vptr.get().what;
        __f(this)
    }
}
impl std_exception {
    unsafe fn delete_virtual(__p: *mut std_exception) {
        let __p = __p as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_exception {
    unsafe fn destroy_virtual(this: LvalueRef<std_exception>) {
        let __p = this.as_ptr() as *mut std_exception;
        let __p = __p as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_exception {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_exception>>) {
        let _a0 = _a0.as_ptr() as *const std_exception;
        (&raw mut (*this).__vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_exception;
        return c"std::exception".as_ptr();
    }
}
impl Destructible for std_exception {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_exception;
        (&raw mut (*this).__vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_bad_alloc {
    pub __base: std_exception,
}
impl std_bad_alloc {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_alloc>(c"St9bad_alloc"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_bad_alloc, __base) as *mut std_bad_alloc;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_bad_alloc>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_bad_alloc, __base) as *mut std_bad_alloc;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_bad_alloc, __base) as *mut std_bad_alloc;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_bad_alloc::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_bad_alloc,
                __base
            ) as *const std_bad_alloc))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_bad_alloc>>) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std_bad_alloc,
            __base
        ) as *const std_exception))
    }
}
impl std_bad_alloc {
    unsafe fn delete_virtual(__p: *mut std_bad_alloc) {
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_bad_alloc {
    unsafe fn destroy_virtual(this: LvalueRef<std_bad_alloc>) {
        let __p = this.as_ptr() as *mut std_bad_alloc;
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_bad_alloc {
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_bad_alloc;
        return c"std::bad_alloc".as_ptr();
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_bad_alloc>>) {
        let _a0 = _a0.as_ptr() as *const std_bad_alloc;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_alloc::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std_bad_alloc>) {
        let _a0 = _a0.as_ptr() as *mut std_bad_alloc;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_alloc::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_exception::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_alloc::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_bad_array_new_length {
    pub __base: std_bad_alloc,
}
impl std_bad_array_new_length {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_array_new_length>(c"St20bad_array_new_length"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_bad_array_new_length, __base.__base)
                as *mut std_bad_array_new_length;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_bad_array_new_length>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_bad_alloc>() {
                return (base_ptr!(__p, __base) as *mut std_bad_alloc).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_bad_array_new_length, __base.__base)
                as *mut std_bad_array_new_length;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_bad_array_new_length, __base.__base)
                as *mut std_bad_array_new_length;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_bad_array_new_length::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_bad_array_new_length,
                __base.__base
            )
                as *const std_bad_array_new_length))
        },
    };
    pub unsafe fn what_virtual(
        this: LvalueRef<Const<std_bad_array_new_length>>,
    ) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std_bad_array_new_length,
            __base.__base
        ) as *const std_exception))
    }
}
impl std_bad_array_new_length {
    unsafe fn delete_virtual(__p: *mut std_bad_array_new_length) {
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_bad_array_new_length {
    unsafe fn destroy_virtual(this: LvalueRef<std_bad_array_new_length>) {
        let __p = this.as_ptr() as *mut std_bad_array_new_length;
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_bad_array_new_length {
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_bad_array_new_length;
        return c"std::bad_array_new_length".as_ptr();
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_bad_alloc::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr)
            .write(VPtr::new(&std_bad_array_new_length::__VTABLE_0));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_bad_array_new_length>>) {
        let _a0 = _a0.as_ptr() as *const std_bad_array_new_length;
        std_bad_alloc::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr)
            .write(VPtr::new(&std_bad_array_new_length::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std_bad_array_new_length>) {
        let _a0 = _a0.as_ptr() as *mut std_bad_array_new_length;
        std_bad_alloc::constructor_3(&raw mut (*this).__base, RvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr)
            .write(VPtr::new(&std_bad_array_new_length::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std_nested_exception {
    pub __vptr: VPtr<std_nested_exception_VTable>,
    __ptr: ExceptionPtr,
}
pub struct std_nested_exception_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std_nested_exception, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std_nested_exception),
    pub __destroy: unsafe fn(*mut std_nested_exception),
}
impl std_nested_exception {
    const __VTABLE_0: std_nested_exception_VTable = std_nested_exception_VTable {
        __type: TypeInfo::of::<std_nested_exception>(c"St16nested_exception"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl std_nested_exception {
    unsafe fn delete_virtual(__p: *mut std_nested_exception) {
        let __p = __p as *mut std_nested_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_nested_exception {
    unsafe fn destroy_virtual(this: LvalueRef<std_nested_exception>) {
        let __p = this.as_ptr() as *mut std_nested_exception;
        let __p = __p as *mut std_nested_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_nested_exception {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std_nested_exception::__VTABLE_0));
        (&raw mut (*this).__ptr).write(libcc2rs::current_exception());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__ptr));
            }
        });
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_nested_exception>>) {
        let _a0 = _a0.as_ptr() as *const std_nested_exception;
        (&raw mut (*this).__vptr).write(VPtr::new(&std_nested_exception::__VTABLE_0));
        (&raw mut (*this).__ptr).write((*_a0).__ptr.clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__ptr));
            }
        });
    }
    pub unsafe fn rethrow_nested(this: LvalueRef<Const<Self>>) {
        let this = this.as_ptr() as *const std_nested_exception;
        if !(!((*this).__ptr).is_null()) {
            libcc2rs::terminate();
        }
        libcc2rs::rethrow_exception((*this).__ptr.clone());
    }
    pub unsafe fn nested_ptr(this: LvalueRef<Const<Self>>) -> ExceptionPtr {
        let this = this.as_ptr() as *const std_nested_exception;
        return (*this).__ptr.clone();
    }
}
impl Destructible for std_nested_exception {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_nested_exception;
        (&raw mut (*this).__vptr).write(VPtr::new(&std_nested_exception::__VTABLE_0));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__ptr));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___with_nested_std_logic_error_ {
    pub __base: std_logic_error,
    pub __base_1: std_nested_exception,
}
impl std___with_nested_std_logic_error_ {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std___with_nested_std_logic_error_>(
            c"St13__with_nestedISt11logic_errorE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std___with_nested_std_logic_error_, __base.__base)
                as *mut std___with_nested_std_logic_error_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___with_nested_std_logic_error_>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_logic_error>() {
                return (base_ptr!(__p, __base) as *mut std_logic_error).cast();
            }
            if __type == ::std::any::TypeId::of::<std_nested_exception>() {
                return (base_ptr!(__p, __base_1) as *mut std_nested_exception).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std___with_nested_std_logic_error_, __base.__base)
                as *mut std___with_nested_std_logic_error_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std___with_nested_std_logic_error_, __base.__base)
                as *mut std___with_nested_std_logic_error_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_logic_error::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_logic_error,
                __base
            ) as *const std_logic_error))
        },
    };
    const __VTABLE_1: std_nested_exception_VTable = std_nested_exception_VTable {
        __type: TypeInfo::of::<std___with_nested_std_logic_error_>(
            c"St13__with_nestedISt11logic_errorE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std___with_nested_std_logic_error_, __base_1)
                as *mut std___with_nested_std_logic_error_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___with_nested_std_logic_error_>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_logic_error>() {
                return (base_ptr!(__p, __base) as *mut std_logic_error).cast();
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return (base_ptr!(__p, __base.__base) as *mut std_exception).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std___with_nested_std_logic_error_, __base_1)
                as *mut std___with_nested_std_logic_error_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std___with_nested_std_logic_error_, __base_1)
                as *mut std___with_nested_std_logic_error_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl std___with_nested_std_logic_error_ {
    unsafe fn delete_virtual(__p: *mut std___with_nested_std_logic_error_) {
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___with_nested_std_logic_error_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___with_nested_std_logic_error_>) {
        let __p = this.as_ptr() as *mut std___with_nested_std_logic_error_;
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___with_nested_std_logic_error_ {
    pub unsafe fn constructor_2(this: *mut Self, object: RvalueRef<std_logic_error>) {
        let object = object.as_ptr() as *mut std_logic_error;
        std_logic_error::constructor_4(&raw mut (*this).__base, RvalueRef::bind(object));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        std_nested_exception::constructor_1(&raw mut (*this).__base_1);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base_1));
            }
        });
        (&raw mut (*this).__base.__base.__vptr)
            .write(VPtr::new(&std___with_nested_std_logic_error_::__VTABLE_0));
        (&raw mut (*this).__base_1.__vptr)
            .write(VPtr::new(&std___with_nested_std_logic_error_::__VTABLE_1));
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<Const<std___with_nested_std_logic_error_>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___with_nested_std_logic_error_;
        std_logic_error::constructor_3(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        std_nested_exception::constructor_2(
            &raw mut (*this).__base_1,
            LvalueRef::bind(&(*_a0).__base_1),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base_1));
            }
        });
        (&raw mut (*this).__base.__base.__vptr)
            .write(VPtr::new(&std___with_nested_std_logic_error_::__VTABLE_0));
        (&raw mut (*this).__base_1.__vptr)
            .write(VPtr::new(&std___with_nested_std_logic_error_::__VTABLE_1));
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std___with_nested_std_logic_error_>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std___with_nested_std_logic_error_;
        std_logic_error::constructor_4(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        std_nested_exception::constructor_2(
            &raw mut (*this).__base_1,
            LvalueRef::bind(&mut (*_a0).__base_1),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base_1));
            }
        });
        (&raw mut (*this).__base.__base.__vptr)
            .write(VPtr::new(&std___with_nested_std_logic_error_::__VTABLE_0));
        (&raw mut (*this).__base_1.__vptr)
            .write(VPtr::new(&std___with_nested_std_logic_error_::__VTABLE_1));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___with_nested_Plain_ {
    pub __base: Plain,
    pub __base_1: std_nested_exception,
}
impl std___with_nested_Plain_ {
    const __VTABLE_0: std_nested_exception_VTable = std_nested_exception_VTable {
        __type: TypeInfo::of::<std___with_nested_Plain_>(c"St13__with_nestedI5PlainE"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std___with_nested_Plain_, __base_1)
                as *mut std___with_nested_Plain_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___with_nested_Plain_>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Plain>() {
                return (base_ptr!(__p, __base) as *mut Plain).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std___with_nested_Plain_, __base_1)
                as *mut std___with_nested_Plain_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std___with_nested_Plain_, __base_1)
                as *mut std___with_nested_Plain_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl std___with_nested_Plain_ {
    unsafe fn delete_virtual(__p: *mut std___with_nested_Plain_) {
        let __p = base_ptr!(__p, __base_1) as *mut std_nested_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___with_nested_Plain_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___with_nested_Plain_>) {
        let __p = this.as_ptr() as *mut std___with_nested_Plain_;
        let __p = base_ptr!(__p, __base_1) as *mut std_nested_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___with_nested_Plain_ {
    pub unsafe fn constructor_2(this: *mut Self, object: RvalueRef<Plain>) {
        let object = object.as_ptr() as *mut Plain;
        (&raw mut (*this).__base).write(*object);
        std_nested_exception::constructor_1(&raw mut (*this).__base_1);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base_1));
            }
        });
        (&raw mut (*this).__base_1.__vptr).write(VPtr::new(&std___with_nested_Plain_::__VTABLE_0));
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std___with_nested_Plain_>>) {
        let _a0 = _a0.as_ptr() as *const std___with_nested_Plain_;
        (&raw mut (*this).__base).write((*_a0).__base);
        std_nested_exception::constructor_2(
            &raw mut (*this).__base_1,
            LvalueRef::bind(&(*_a0).__base_1),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base_1));
            }
        });
        (&raw mut (*this).__base_1.__vptr).write(VPtr::new(&std___with_nested_Plain_::__VTABLE_0));
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std___with_nested_Plain_>) {
        let _a0 = _a0.as_ptr() as *mut std___with_nested_Plain_;
        (&raw mut (*this).__base).write((*_a0).__base);
        std_nested_exception::constructor_2(
            &raw mut (*this).__base_1,
            LvalueRef::bind(&mut (*_a0).__base_1),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base_1));
            }
        });
        (&raw mut (*this).__base_1.__vptr).write(VPtr::new(&std___with_nested_Plain_::__VTABLE_0));
    }
}
pub unsafe fn __throw_nested_1(object: RvalueRef<std_logic_error>, mut _a1: TrueType) {
    let object = object.as_ptr() as *mut std_logic_error;
    ::libcc2rs::throw_unsafe(
        {
            let __p: *mut std___with_nested_std_logic_error_ =
                Box::leak(Box::new(<std___with_nested_std_logic_error_>::zero_init()));
            std___with_nested_std_logic_error_::constructor_2(__p, RvalueRef::bind(object));
            __p
        },
        "__with_nested<__decay_t<std::logic_error>>",
        [
            ("St13__with_nestedISt11logic_errorE", |__p| Box::new(__p)),
            ("St11logic_error", |__p| {
                Box::new(base_ptr!(__p, __base) as *mut std_logic_error)
            }),
            ("St16nested_exception", |__p| {
                Box::new(base_ptr!(__p, __base_1) as *mut std_nested_exception)
            }),
            ("St9exception", |__p| {
                Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
            }),
        ],
    );
}
pub unsafe fn __throw_nested_2(object: RvalueRef<Plain>, mut _a1: TrueType) {
    let object = object.as_ptr() as *mut Plain;
    ::libcc2rs::throw_unsafe(
        {
            let __p: *mut std___with_nested_Plain_ =
                Box::leak(Box::new(<std___with_nested_Plain_>::zero_init()));
            std___with_nested_Plain_::constructor_2(__p, RvalueRef::bind(object));
            __p
        },
        "__with_nested<__decay_t<Plain>>",
        [
            ("St13__with_nestedI5PlainE", |__p| Box::new(__p)),
            ("5Plain", |__p| {
                Box::new(base_ptr!(__p, __base) as *mut Plain)
            }),
            ("St16nested_exception", |__p| {
                Box::new(base_ptr!(__p, __base_1) as *mut std_nested_exception)
            }),
        ],
    );
}
pub unsafe fn throw_with_nested_3(object: RvalueRef<std_logic_error>) {
    let object = object.as_ptr() as *mut std_logic_error;
    __throw_nested_1(RvalueRef::bind(object), TrueType);
}
pub unsafe fn throw_with_nested_4(object: RvalueRef<Plain>) {
    let object = object.as_ptr() as *mut Plain;
    __throw_nested_2(RvalueRef::bind(object), TrueType);
}
pub unsafe fn __rethrow_nested_5(object: LvalueRef<Const<std_exception>>, mut _a1: TrueType) {
    let object = object.as_ptr() as *const std_exception;
    let mut nested: *const std_nested_exception = {
        let __p = object;
        if __p.is_null() {
            std::ptr::null()
        } else {
            let __p = __p as *mut std_exception;
            let __f = (*__p).__vptr.get().__cast;
            __f(__p, ::std::any::TypeId::of::<std_nested_exception>())
                as *const std_nested_exception
        }
    };
    if !((nested).is_null()) {
        std_nested_exception::rethrow_nested(LvalueRef::bind(&raw const (*nested)));
    }
}
pub unsafe fn rethrow_if_nested_6(object: LvalueRef<Const<std_exception>>) {
    let object = object.as_ptr() as *const std_exception;
    __rethrow_nested_5(LvalueRef::bind(object), TrueType);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_logic_error {
    pub __base: std_exception,
    __what: Vec<libc::c_char>,
}
impl std_logic_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_logic_error>(c"St11logic_error"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_logic_error, __base) as *mut std_logic_error;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_logic_error>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_logic_error, __base) as *mut std_logic_error;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_logic_error, __base) as *mut std_logic_error;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_logic_error::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_logic_error,
                __base
            ) as *const std_logic_error))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_logic_error>>) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std_logic_error,
            __base
        ) as *const std_exception))
    }
}
impl std_logic_error {
    unsafe fn delete_virtual(__p: *mut std_logic_error) {
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_logic_error {
    unsafe fn destroy_virtual(this: LvalueRef<std_logic_error>) {
        let __p = this.as_ptr() as *mut std_logic_error;
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_logic_error {
    pub unsafe fn constructor_1(this: *mut Self, what: LvalueRef<Const<Vec<libc::c_char>>>) {
        let what = what.as_ptr() as *const Vec<libc::c_char>;
        std_exception::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        (&raw mut (*this).__what).write((*what).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__what));
            }
        });
    }
    pub unsafe fn constructor_2(this: *mut Self, mut what: *const libc::c_char) {
        std_exception::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        (&raw mut (*this).__what).write(
            std::slice::from_raw_parts(
                what,
                (0..).take_while(|&i| *(what).add(i) != 0).count() + 1,
            )
            .to_vec(),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__what));
            }
        });
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_logic_error>>) {
        let _a0 = _a0.as_ptr() as *const std_logic_error;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        (&raw mut (*this).__what).write(((*_a0).__what).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__what));
            }
        });
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_logic_error>) {
        let _a0 = _a0.as_ptr() as *mut std_logic_error;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        (&raw mut (*this).__what).write(std::mem::replace(&mut (*_a0).__what, vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__what));
            }
        });
    }
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_logic_error;
        return ((*this).__what).as_ptr();
    }
}
impl Destructible for std_logic_error {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_logic_error;
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__what));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_domain_error {
    pub __base: std_logic_error,
}
impl std_domain_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_domain_error>(c"St12domain_error"),
        __cast: |__this, __type| unsafe {
            let __p =
                derived_ptr!(__this, std_domain_error, __base.__base) as *mut std_domain_error;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_domain_error>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_logic_error>() {
                return (base_ptr!(__p, __base) as *mut std_logic_error).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p =
                derived_ptr!(__this, std_domain_error, __base.__base) as *mut std_domain_error;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p =
                derived_ptr!(__this, std_domain_error, __base.__base) as *mut std_domain_error;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_logic_error::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_logic_error,
                __base
            ) as *const std_logic_error))
        },
    };
}
impl std_domain_error {
    unsafe fn delete_virtual(__p: *mut std_domain_error) {
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_domain_error {
    unsafe fn destroy_virtual(this: LvalueRef<std_domain_error>) {
        let __p = this.as_ptr() as *mut std_domain_error;
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_domain_error {
    pub unsafe fn constructor_1(this: *mut Self, what: LvalueRef<Const<Vec<libc::c_char>>>) {
        let what = what.as_ptr() as *const Vec<libc::c_char>;
        std_logic_error::constructor_1(&raw mut (*this).__base, LvalueRef::bind(what));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_domain_error::__VTABLE_0));
    }
    pub unsafe fn constructor_2(this: *mut Self, mut what: *const libc::c_char) {
        std_logic_error::constructor_2(&raw mut (*this).__base, what);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_domain_error::__VTABLE_0));
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std_domain_error>>) {
        let _a0 = _a0.as_ptr() as *const std_domain_error;
        std_logic_error::constructor_3(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_domain_error::__VTABLE_0));
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_domain_error>) {
        let _a0 = _a0.as_ptr() as *mut std_domain_error;
        std_logic_error::constructor_4(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_domain_error::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_length_error {
    pub __base: std_logic_error,
}
impl std_length_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_length_error>(c"St12length_error"),
        __cast: |__this, __type| unsafe {
            let __p =
                derived_ptr!(__this, std_length_error, __base.__base) as *mut std_length_error;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_length_error>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_logic_error>() {
                return (base_ptr!(__p, __base) as *mut std_logic_error).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p =
                derived_ptr!(__this, std_length_error, __base.__base) as *mut std_length_error;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p =
                derived_ptr!(__this, std_length_error, __base.__base) as *mut std_length_error;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_logic_error::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_logic_error,
                __base
            ) as *const std_logic_error))
        },
    };
}
impl std_length_error {
    unsafe fn delete_virtual(__p: *mut std_length_error) {
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_length_error {
    unsafe fn destroy_virtual(this: LvalueRef<std_length_error>) {
        let __p = this.as_ptr() as *mut std_length_error;
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_length_error {
    pub unsafe fn constructor_1(this: *mut Self, what: LvalueRef<Const<Vec<libc::c_char>>>) {
        let what = what.as_ptr() as *const Vec<libc::c_char>;
        std_logic_error::constructor_1(&raw mut (*this).__base, LvalueRef::bind(what));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_length_error::__VTABLE_0));
    }
    pub unsafe fn constructor_2(this: *mut Self, mut what: *const libc::c_char) {
        std_logic_error::constructor_2(&raw mut (*this).__base, what);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_length_error::__VTABLE_0));
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std_length_error>>) {
        let _a0 = _a0.as_ptr() as *const std_length_error;
        std_logic_error::constructor_3(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_length_error::__VTABLE_0));
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_length_error>) {
        let _a0 = _a0.as_ptr() as *mut std_length_error;
        std_logic_error::constructor_4(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_length_error::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_runtime_error {
    pub __base: std_exception,
    __what: Vec<libc::c_char>,
}
impl std_runtime_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_runtime_error>(c"St13runtime_error"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_runtime_error, __base) as *mut std_runtime_error;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_runtime_error>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_runtime_error, __base) as *mut std_runtime_error;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_runtime_error, __base) as *mut std_runtime_error;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_runtime_error::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_runtime_error,
                __base
            ) as *const std_runtime_error))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_runtime_error>>) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std_runtime_error,
            __base
        ) as *const std_exception))
    }
}
impl std_runtime_error {
    unsafe fn delete_virtual(__p: *mut std_runtime_error) {
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_runtime_error {
    unsafe fn destroy_virtual(this: LvalueRef<std_runtime_error>) {
        let __p = this.as_ptr() as *mut std_runtime_error;
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_runtime_error {
    pub unsafe fn constructor_1(this: *mut Self, what: LvalueRef<Const<Vec<libc::c_char>>>) {
        let what = what.as_ptr() as *const Vec<libc::c_char>;
        std_exception::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        (&raw mut (*this).__what).write((*what).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__what));
            }
        });
    }
    pub unsafe fn constructor_2(this: *mut Self, mut what: *const libc::c_char) {
        std_exception::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        (&raw mut (*this).__what).write(
            std::slice::from_raw_parts(
                what,
                (0..).take_while(|&i| *(what).add(i) != 0).count() + 1,
            )
            .to_vec(),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__what));
            }
        });
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_runtime_error>>) {
        let _a0 = _a0.as_ptr() as *const std_runtime_error;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        (&raw mut (*this).__what).write(((*_a0).__what).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__what));
            }
        });
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_runtime_error>) {
        let _a0 = _a0.as_ptr() as *mut std_runtime_error;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        (&raw mut (*this).__what).write(std::mem::replace(&mut (*_a0).__what, vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__what));
            }
        });
    }
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_runtime_error;
        return ((*this).__what).as_ptr();
    }
}
impl Destructible for std_runtime_error {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_runtime_error;
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__what));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_Resource_ {
    __empty: EmptyObject,
}
impl std_default_delete_Resource_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut Resource) {
        let this = this.as_ptr() as *const std_default_delete_Resource_;
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            (::std::mem::size_of::<Resource>()) > (0_usize),
            "sizeof(T) > 0"
        );;
        {
            let __p = p;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
impl std___unique_ptr_data_Resource_ptr__std_default_delete_Resource___true_ {
    pub unsafe fn constructor_4_1(
        this: *mut Self,
        mut p: *mut Resource,
        _a1: LvalueRef<std___unique_ptr_data_Resource_ptr__std_default_delete_Resource___true_>,
        mut _a2: TrueType,
    ) {
        let _a1 = _a1.as_ptr()
            as *mut std___unique_ptr_data_Resource_ptr__std_default_delete_Resource___true_;
        (&raw mut (*this).pointer_).write(p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_Resource_ptr__std_default_delete_Resource___true_ {
    pub pointer_: *mut Resource,
}
impl std___unique_ptr_data_Resource_ptr__std_default_delete_Resource___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut Resource) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut Resource) {
        let this = this.as_ptr()
            as *mut std___unique_ptr_data_Resource_ptr__std_default_delete_Resource___true_;
        let mut deleter: std_default_delete_Resource_ = <std_default_delete_Resource_>::default();
        std_default_delete_Resource_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
    pub unsafe fn __reset(this: LvalueRef<Self>, mut p: *mut Resource) {
        let this = this.as_ptr()
            as *mut std___unique_ptr_data_Resource_ptr__std_default_delete_Resource___true_;
        let mut old: *mut Resource = (*this).pointer_;
        (*this).pointer_ = p;
        if !((old).is_null()) {
            std___unique_ptr_data_Resource_ptr__std_default_delete_Resource___true_::__destroy(
                LvalueRef::bind(this),
                old,
            );
        }
    }
    pub unsafe fn __assign_8_class_Resource_ptr_struct_std_default_delete_class_Resource__1(
        this: LvalueRef<Self>,
        mut p: *mut Resource,
        _a1: LvalueRef<std___unique_ptr_data_Resource_ptr__std_default_delete_Resource___true_>,
    ) {
        let this = this.as_ptr()
            as *mut std___unique_ptr_data_Resource_ptr__std_default_delete_Resource___true_;
        let _a1 = _a1.as_ptr()
            as *mut std___unique_ptr_data_Resource_ptr__std_default_delete_Resource___true_;
        std___unique_ptr_data_Resource_ptr__std_default_delete_Resource___true_::__reset(
            LvalueRef::bind(this),
            p,
        );
    }
}
impl std_unique_ptr_Resource__std_default_delete_Resource__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut Resource) {
        std___unique_ptr_data_Resource_ptr__std_default_delete_Resource___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_Resource__std_default_delete_Resource__ {
    data_: std___unique_ptr_data_Resource_ptr__std_default_delete_Resource___true_,
}
impl std_unique_ptr_Resource__std_default_delete_Resource__ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        other: RvalueRef<std_unique_ptr_Resource__std_default_delete_Resource__>,
    ) {
        let other = other.as_ptr() as *mut std_unique_ptr_Resource__std_default_delete_Resource__;
        std___unique_ptr_data_Resource_ptr__std_default_delete_Resource___true_::constructor_4_1(
            &raw mut (*this).data_,
            std_unique_ptr_Resource__std_default_delete_Resource__::release(LvalueRef::bind(
                &raw mut (*other),
            )),
            LvalueRef::bind(&mut (*other).data_),
            TrueType,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut Resource {
        let this = this.as_ptr() as *const std_unique_ptr_Resource__std_default_delete_Resource__;
        return (*this).data_.pointer_;
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut Resource {
        let this = this.as_ptr() as *mut std_unique_ptr_Resource__std_default_delete_Resource__;
        let mut p: *mut Resource = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible for std_unique_ptr_Resource__std_default_delete_Resource__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std_unique_ptr_Resource__std_default_delete_Resource__;
        if !(((*this).data_.pointer_).is_null()) {
            {
                let _p: *mut Resource = (*this).data_.pointer_;
                std___unique_ptr_data_Resource_ptr__std_default_delete_Resource___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            };
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl MoveAssignable for std_unique_ptr_Resource__std_default_delete_Resource__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unique_ptr_Resource__std_default_delete_Resource__>,
    ) -> LvalueRef<std_unique_ptr_Resource__std_default_delete_Resource__> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std_unique_ptr_Resource__std_default_delete_Resource__;
        let other = other.as_ptr() as *mut std_unique_ptr_Resource__std_default_delete_Resource__;
        {
            let __object = &raw mut (*this).data_;
            let _p: *mut Resource = std_unique_ptr_Resource__std_default_delete_Resource__::release(
                LvalueRef::bind(&raw mut (*other)),
            );
            let _arg1: *mut std___unique_ptr_data_Resource_ptr__std_default_delete_Resource___true_  = & mut ( * other ) . data_ ;
            std___unique_ptr_data_Resource_ptr__std_default_delete_Resource___true_::__assign_8_class_Resource_ptr_struct_std_default_delete_class_Resource__1 ( LvalueRef::bind(__object) , _p , LvalueRef ::bind ( _arg1 ) , )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
pub unsafe fn make_unique_7(
    __return: *mut std_unique_ptr_Resource__std_default_delete_Resource__,
    args: *const [libc::c_char; 6],
) {
    {
        temporary!(__tmp_0: Vec<libc::c_char> = ZeroInitialization::zero_init());
        std_unique_ptr_Resource__std_default_delete_Resource__::constructor_3_1(__return, {
            let __p: *mut Resource = Box::leak(Box::new(<Resource>::zero_init()));
            Resource::constructor_1(
                __p,
                ParameterObject::bind(temporary!(
                    __tmp_0 = {
                        let mut __tmp_1 = { (*args).as_ptr() };
                        std::slice::from_raw_parts(
                            __tmp_1,
                            (0..).take_while(|&i| *(__tmp_1).add(i) != 0).count() + 1,
                        )
                        .to_vec()
                    }
                )),
            );
            __p
        })
    };
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Plain {
    pub code: i32,
}
pub unsafe fn print_8(e: LvalueRef<Const<std_exception>>, mut level: i32) {
    let e = e.as_ptr() as *const std_exception;
    libc::printf(
        c"%*s%s\n".as_ptr() as *const libc::c_char,
        level,
        c"".as_ptr(),
        std_exception::what_virtual(LvalueRef::bind(&raw const (*e))),
    );
    match ::libcc2rs::catch::<()>(&["St9exception", "..."], || unsafe {
        rethrow_if_nested_6(LvalueRef::bind(e));
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_exception>("St9exception") {
                let n: *const std_exception = __thrown;
                print_8(LvalueRef::bind(n), (level) + (1));
            } else {
                libc::printf(c"other\n".as_ptr() as *const libc::c_char);
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn open_9(name: LvalueRef<Const<Vec<libc::c_char>>>) {
    let name = name.as_ptr() as *const Vec<libc::c_char>;
    match ::libcc2rs::catch::<()>(&["..."], || unsafe {
        {
            temporary!(__tmp_2: Vec<libc::c_char> = ZeroInitialization::zero_init());
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_runtime_error =
                        Box::leak(Box::new(<std_runtime_error>::zero_init()));
                    std_runtime_error::constructor_1(
                        __p,
                        LvalueRef::bind(temporary!(
                            __tmp_2 = {
                                let mut __s = ::std::slice::from_raw_parts(
                                    c"cannot open ".as_ptr(),
                                    libc::strlen(c"cannot open ".as_ptr()),
                                )
                                .to_vec();
                                __s.extend_from_slice(&(*name));
                                __s
                            }
                        )),
                    );
                    __p
                },
                "std::runtime_error",
                [
                    ("St13runtime_error", |__p| Box::new(__p)),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_exception)
                    }),
                ],
            )
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            {
                temporary!(__tmp_3: std_logic_error = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_3,
                        std_logic_error::constructor_2(&raw mut __tmp_3, c"open failed".as_ptr())
                    );
                    throw_with_nested_3(RvalueRef::bind(&mut __tmp_3))
                }
            };
        }
        _ => unreachable!(),
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Transaction {
    pub before: i32,
}
impl Transaction {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Destructible for Transaction {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut Transaction;
        libc::printf(if (libcc2rs::uncaught_exceptions()) > ((*this).before) {
            c"rollback\n".as_ptr()
        } else {
            c"commit\n".as_ptr()
        } as *const libc::c_char);
    }
}
impl Default for Transaction {
    fn default() -> Self {
        unsafe {
            Transaction {
                before: libcc2rs::uncaught_exceptions(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Resource {
    pub name: Vec<libc::c_char>,
}
impl Resource {
    pub unsafe fn constructor_1(this: *mut Self, n: ParameterObject<Vec<libc::c_char>>) {
        let n = n.as_ptr() as *mut Vec<libc::c_char>;
        (&raw mut (*this).name).write(std::mem::replace(&mut (*n), vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).name));
            }
        });
        libc::printf(
            c"+%s\n".as_ptr() as *const libc::c_char,
            ((*this).name).as_ptr(),
        );
    }
}
impl Destructible for Resource {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut Resource;
        libc::printf(
            c"-%s\n".as_ptr() as *const libc::c_char,
            ((*this).name).as_ptr(),
        );
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).name));
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct Holder {
    pub a: Resource,
    pub b: std_unique_ptr_Resource__std_default_delete_Resource__,
    pub v: CxxVector<Resource>,
}
impl Holder {
    pub unsafe fn constructor_1(this: *mut Self) {
        {
            temporary!(__tmp_4: Vec<libc::c_char> = ZeroInitialization::zero_init());
            Resource::constructor_1(
                &raw mut (*this).a,
                ParameterObject::bind(temporary!(
                    __tmp_4 = std::slice::from_raw_parts(
                        c"a".as_ptr(),
                        (0..).take_while(|&i| *(c"a".as_ptr()).add(i) != 0).count() + 1
                    )
                    .to_vec()
                )),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).a));
            }
        });
        {
            temporary!(__tmp_5: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_unique_ptr_Resource__std_default_delete_Resource__::constructor_3_1(
                &raw mut (*this).b,
                {
                    let __p: *mut Resource = Box::leak(Box::new(<Resource>::zero_init()));
                    Resource::constructor_1(
                        __p,
                        ParameterObject::bind(temporary!(
                            __tmp_5 = std::slice::from_raw_parts(
                                c"b".as_ptr(),
                                (0..).take_while(|&i| *(c"b".as_ptr()).add(i) != 0).count() + 1
                            )
                            .to_vec()
                        )),
                    );
                    __p
                },
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).b));
            }
        });
        Constructor::construct(&raw mut (*this).v, ());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).v));
            }
        });
        throwing_vector_reserve_10(LvalueRef::bind(&mut (*this).v), 2_usize);
        &mut *CxxVector::emplace_back(
            (&mut (*this).v).bind_lvalue(),
            (c"v0".as_ptr().cast::<[libc::c_char; 3]>() as *const [libc::c_char; 3],),
        );
        ::libcc2rs::throw_unsafe(
            Box::leak(Box::new(Plain { code: 3 })) as *mut Plain,
            "Plain",
            [("5Plain", |__p| Box::new(__p))],
        );
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<Holder>) {
        let _a0 = _a0.as_ptr() as *mut Holder;
        (&raw mut (*this).a).write(unsafe { (*&mut (*_a0).a).clone() });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).a));
            }
        });
        std_unique_ptr_Resource__std_default_delete_Resource__::constructor_6(
            &raw mut (*this).b,
            RvalueRef::bind(&mut (*_a0).b),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).b));
            }
        });
        Constructor::construct(&raw mut (*this).v, ((&mut (*_a0).v).bind_rvalue(),));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).v));
            }
        });
    }
}
pub unsafe fn checked_div_11(mut a: i32, mut b: i32) -> i32 {
    if (b) == (0) {
        ::libcc2rs::throw_unsafe(
            {
                let __p: *mut std_domain_error =
                    Box::leak(Box::new(<std_domain_error>::zero_init()));
                std_domain_error::constructor_2(__p, c"division by zero".as_ptr());
                __p
            },
            "std::domain_error",
            [
                ("St12domain_error", |__p| Box::new(__p)),
                ("St11logic_error", |__p| {
                    Box::new(base_ptr!(__p, __base) as *mut std_logic_error)
                }),
                ("St9exception", |__p| {
                    Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                }),
            ],
        );
    }
    return (a) / (b);
}
pub unsafe fn checked_div_12(mut a: f64, mut b: f64) -> f64 {
    if (b) == (0_f64) {
        ::libcc2rs::throw_unsafe(
            {
                let __p: *mut std_domain_error =
                    Box::leak(Box::new(<std_domain_error>::zero_init()));
                std_domain_error::constructor_2(__p, c"division by zero".as_ptr());
                __p
            },
            "std::domain_error",
            [
                ("St12domain_error", |__p| Box::new(__p)),
                ("St11logic_error", |__p| {
                    Box::new(base_ptr!(__p, __base) as *mut std_logic_error)
                }),
                ("St9exception", |__p| {
                    Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                }),
            ],
        );
    }
    return (a) / (b);
}
pub unsafe fn depth_13(mut n: i32) -> i32 {
    object!(r, Resource, |r| {
        temporary!(__tmp_7: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_6: Vec<libc::c_char> = ZeroInitialization::zero_init());
        Resource::constructor_1(
            r,
            ParameterObject::bind(temporary!(
                __tmp_6 = {
                    let mut __s =
                        ::std::slice::from_raw_parts(c"r".as_ptr(), libc::strlen(c"r".as_ptr()))
                            .to_vec();
                    __s.extend_from_slice(
                        &(*temporary!(
                            __tmp_7 = i32::format_into(n, &mut std::fmt::NumBuffer::new())
                                .bytes()
                                .map(|__b| __b as libc::c_char)
                                .chain([0])
                                .collect::<Vec<_>>()
                        )),
                    );
                    __s
                }
            )),
        )
    });
    if (n) == (0) {
        ::libcc2rs::throw_unsafe(
            Box::leak(Box::new(n)) as *mut i32,
            "int",
            [("i", |__p| Box::new(__p))],
        );
    }
    match ::libcc2rs::catch::<i32>(&["i"], || unsafe {
        return ::libcc2rs::Flow::Return(depth_13((n) - (1)));
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Ok(::libcc2rs::Flow::Return(__value)) => {
            return __value;
        }
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut i32>("i") {
                let e: *mut i32 = __thrown;
                (*e) += n;
                ::libcc2rs::rethrow();
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn seven_14() -> i32 {
    return 7;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    match ::libcc2rs::catch::<()>(&["St9exception"], || unsafe {
        {
            temporary!(__tmp_8: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_8 = std::slice::from_raw_parts(
                        c"file".as_ptr(),
                        (0..)
                            .take_while(|&i| *(c"file".as_ptr()).add(i) != 0)
                            .count()
                            + 1
                    )
                    .to_vec()
                );
                open_9(LvalueRef::bind(&mut __tmp_8))
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_exception>("St9exception") {
                let e: *const std_exception = __thrown;
                print_8(LvalueRef::bind(e), 0);
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["5Plain"], || unsafe {
        {
            temporary!(__tmp_9: Plain = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_9 = Plain { code: 1 });
                throw_with_nested_4(RvalueRef::bind(&mut __tmp_9))
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut Plain>("5Plain") {
                let p: *const Plain = __thrown;
                libc::printf(c"plain %d\n".as_ptr() as *const libc::c_char, (*p).code);
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["i"], || unsafe {
        let mut t: Transaction = <Transaction>::default();
        let _dtor_t = DestroyGuard::new(&raw mut t);
        ::libcc2rs::throw_unsafe(
            Box::leak(Box::new(1)) as *mut i32,
            "int",
            [("i", |__p| Box::new(__p))],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut i32>("i") {
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    {
        let mut t: Transaction = <Transaction>::default();
        let _dtor_t = DestroyGuard::new(&raw mut t);
    }
    match ::libcc2rs::catch::<()>(&["5Plain"], || unsafe {
        object!(h, Holder::constructor_1());
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut Plain>("5Plain") {
                let mut p: Plain = *__thrown;
                libc::printf(c"plain %d\n".as_ptr() as *const libc::c_char, p.code);
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["St11logic_error"], || unsafe {
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            checked_div_11(7, 2),
        );
        libc::printf(
            c"%g\n".as_ptr() as *const libc::c_char,
            checked_div_12(1_f64, 0_f64),
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_logic_error>("St11logic_error") {
                let e: *mut std_logic_error = __thrown;
                libc::printf(
                    c"%s\n".as_ptr() as *const libc::c_char,
                    std_logic_error::what_virtual(LvalueRef::bind(&raw const (*e))),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["i"], || unsafe {
        depth_13(3);
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut i32>("i") {
                let mut n: i32 = *__thrown;
                libc::printf(c"sum %d\n".as_ptr() as *const libc::c_char, n);
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    let mut a: ExceptionPtr = {
        temporary!(__tmp_10: std_runtime_error = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_10,
                std_runtime_error::constructor_2(&raw mut __tmp_10, c"x".as_ptr())
            );
            make_exception_ptr_15(ParameterObject::bind(&mut __tmp_10))
        }
    };
    let _dtor_a = DestroyGuard::new(&raw mut a);
    let mut b: ExceptionPtr = a.clone();
    let _dtor_b = DestroyGuard::new(&raw mut b);
    {
        temporary!(__tmp_11: ExceptionPtr = ZeroInitialization::zero_init());
        libc::printf(
            c"%d %d\n".as_ptr() as *const libc::c_char,
            ((a) == (b)) as i32,
            ((a) != (*temporary!(__tmp_11 = ExceptionPtr::default()))) as i32,
        )
    };
    {
        temporary!(__tmp_12: ExceptionPtr = ZeroInitialization::zero_init());
        {
            b = ::std::mem::take(&mut (*(temporary!(__tmp_12 = ExceptionPtr::default()))));
        }
    };
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        !(!(b).is_null()) as i32,
    );
    match ::libcc2rs::catch::<()>(
        &["NSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE"],
        || unsafe {
            match ::libcc2rs::catch::<()>(
                &["NSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE"],
                || unsafe {
                    ::libcc2rs::throw_unsafe(
                        Box::leak(Box::new(
                            std::slice::from_raw_parts(
                                c"one".as_ptr(),
                                (0..)
                                    .take_while(|&i| *(c"one".as_ptr()).add(i) != 0)
                                    .count()
                                    + 1,
                            )
                            .to_vec(),
                        )) as *mut Vec<libc::c_char>,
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
                    if let Some(__thrown) = __caught.get::<*mut Vec<libc::c_char>>(
                        "NSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE",
                    ) {
                        let s: *mut Vec<libc::c_char> = __thrown;
                        {
                            let __s = ::std::slice::from_raw_parts(
                                c"two".as_ptr(),
                                libc::strlen(c"two".as_ptr()),
                            )
                            .to_vec();
                            (*s).append_chars(&__s);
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
            if let Some(__thrown) = __caught.get::<*mut Vec<libc::c_char>>(
                "NSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE",
            ) {
                let s: *const Vec<libc::c_char> = __thrown;
                libc::printf(c"%s\n".as_ptr() as *const libc::c_char, (*s).as_ptr());
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    let mut arr: [i32; 2] = [1, 2];
    match ::libcc2rs::catch::<()>(&["Pi"], || unsafe {
        ::libcc2rs::throw_unsafe(
            Box::leak(Box::new(arr.as_mut_ptr())) as *mut *mut i32,
            "int *",
            [
                ("Pi", |__p| Box::new(__p)),
                ("PKi", |__p| {
                    Box::new(Box::into_raw(Box::new((*__p) as *const i32)))
                }),
                ("Pv", |__p| {
                    Box::new(Box::into_raw(Box::new((*__p) as *mut ::libc::c_void)))
                }),
                ("PKv", |__p| {
                    Box::new(Box::into_raw(Box::new((*__p) as *const ::libc::c_void)))
                }),
            ],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut *mut i32>("Pi") {
                let mut p: *mut i32 = *__thrown;
                libc::printf(
                    c"%d\n".as_ptr() as *const libc::c_char,
                    *p.offset((1) as isize),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["PFivE"], || unsafe {
        ::libcc2rs::throw_unsafe(
            Box::leak(Box::new(Some(seven_14 as unsafe fn() -> i32)))
                as *mut Option<unsafe fn() -> i32>,
            "int (*)()",
            [("PFivE", |__p| Box::new(__p))],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut Option<unsafe fn() -> i32>>("PFivE") {
                let mut f: Option<unsafe fn() -> i32> = *__thrown;
                libc::printf(
                    c"%d\n".as_ptr() as *const libc::c_char,
                    ((f) == (Some(seven_14 as unsafe fn() -> i32))) as i32,
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["Dn"], || unsafe {
        ::libcc2rs::throw_unsafe(
            Box::leak(Box::new(std::ptr::null_mut())) as *mut *mut ::libc::c_void,
            "std::nullptr_t",
            [
                ("Dn", |__p| Box::new(__p)),
                ("Pi", |__p| {
                    Box::new(Box::into_raw(Box::<*mut i32>::new(std::ptr::null_mut())))
                }),
                ("PFivE", |__p| {
                    Box::new(Box::into_raw(Box::<Option<unsafe fn() -> i32>>::new(None)))
                }),
            ],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut *mut ::libc::c_void>("Dn") {
                let mut p: *mut ::libc::c_void = *__thrown;
                libc::printf(c"null %d\n".as_ptr() as *const libc::c_char, (true) as i32);
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["Z4mainE5Base1"], || unsafe {
        match ::libcc2rs::catch::<()>(&["Z4mainE5Base2"], || unsafe {
            ::libcc2rs::throw_unsafe(
                Box::leak(Box::<Both_18>::new(<Both_18>::default())) as *mut Both_18,
                "Both",
                [
                    ("Z4mainE4Both", |__p| Box::new(__p)),
                    ("Z4mainE5Base1", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut Base1_16)
                    }),
                ],
            );
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                if let Some(__thrown) = __caught.get::<*mut Base2_17>("Z4mainE5Base2") {
                    libc::printf(c"private\n".as_ptr() as *const libc::c_char);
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
            if let Some(__thrown) = __caught.get::<*mut Base1_16>("Z4mainE5Base1") {
                let x: *mut Base1_16 = __thrown;
                libc::printf(c"base1 %d\n".as_ptr() as *const libc::c_char, (*x).a);
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["i", "Z4mainE1E"], || unsafe {
        ::libcc2rs::throw_unsafe(
            Box::leak(Box::new(E_19_A)) as *mut E_19,
            "E",
            [("Z4mainE1E", |__p| Box::new(__p))],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut i32>("i") {
                libc::printf(c"int\n".as_ptr() as *const libc::c_char);
            } else if let Some(__thrown) = __caught.get::<*mut E_19>("Z4mainE1E") {
                let mut e: E_19 = *__thrown;
                libc::printf(c"enum %d\n".as_ptr() as *const libc::c_char, e as i32);
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    let mut f: FnPtr<fn(*mut std_unique_ptr_Resource__std_default_delete_Resource__)> = FnPtr::<
        fn(*mut std_unique_ptr_Resource__std_default_delete_Resource__),
    >::new(
        |__return: *mut std_unique_ptr_Resource__std_default_delete_Resource__| unsafe {
            let p: *mut std_unique_ptr_Resource__std_default_delete_Resource__ =
                __return as *mut std_unique_ptr_Resource__std_default_delete_Resource__;
            make_unique_7(__return, &std::mem::transmute(*b"moved\0"));
            let _returned_p = ::libcc2rs::ReturnGuard::new({
                let __object = __return;
                move || {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
                }
            });
            if (((*std_unique_ptr_Resource__std_default_delete_Resource__::operator_arrow(
                LvalueRef::bind(&raw const (*p)),
            ))
            .name)
                .len()
                - 1)
                > (3_usize)
            {
                ::libcc2rs::throw_unsafe(
                    {
                        let __p: *mut std_unique_ptr_Resource__std_default_delete_Resource__ =
                            Box::leak(Box::new(
                                <std_unique_ptr_Resource__std_default_delete_Resource__>::zero_init(
                                ),
                            ));
                        std_unique_ptr_Resource__std_default_delete_Resource__::constructor_6(
                            __p,
                            RvalueRef::bind(p),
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
    );
    match ::libcc2rs::catch::<()>(
        &["St10unique_ptrI8ResourceSt14default_deleteIS0_EE"],
        || unsafe {
            {
                temporary!(__tmp_13: std_unique_ptr_Resource__std_default_delete_Resource__ = ZeroInitialization::zero_init());
                {
                    temporary!(__tmp_13, f.call(&raw mut __tmp_13,));
                }
            };
            ::libcc2rs::Flow::Next
        },
    ) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught
                .get::<*mut std_unique_ptr_Resource__std_default_delete_Resource__>(
                "St10unique_ptrI8ResourceSt14default_deleteIS0_EE",
            ) {
                let p: *mut std_unique_ptr_Resource__std_default_delete_Resource__ = __thrown;
                libc::printf(
                    c"got %s\n".as_ptr() as *const libc::c_char,
                    ((*std_unique_ptr_Resource__std_default_delete_Resource__::operator_arrow(
                        LvalueRef::bind(&raw const (*p)),
                    ))
                    .name)
                        .as_ptr(),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (3) {
            'for_body: {
                switch!(match i {
                    __v if __v == 0 => {
                        match ::libcc2rs::catch::<()>(&["i"], || unsafe {
                            ::libcc2rs::throw_unsafe(
                                Box::leak(Box::new(i)) as *mut i32,
                                "int",
                                [("i", |__p| Box::new(__p))],
                            );
                            ::libcc2rs::Flow::Next
                        }) {
                            Ok(::libcc2rs::Flow::Next) => {}
                            Err(__caught) => {
                                if let Some(__thrown) = __caught.get::<*mut i32>("i") {
                                    libc::printf(c"sw\n".as_ptr() as *const libc::c_char);
                                    break;
                                } else {
                                    unreachable!()
                                }
                            }
                            _ => unreachable!(),
                        };
                    }
                    __v if __v == 1 => {
                        libc::printf(c"one\n".as_ptr() as *const libc::c_char);
                        match ::libcc2rs::catch::<()>(&["..."], || unsafe {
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
                        libc::printf(c"d\n".as_ptr() as *const libc::c_char);
                    }
                });
            }
            i.prefix_inc();
        }
    }
    0
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Base1_16 {
    pub a: i32,
}
impl Base1_16 {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Base1_16 {
    fn default() -> Self {
        unsafe { Base1_16 { a: 1 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Base2_17 {
    pub b: i32,
}
impl Base2_17 {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Base2_17 {
    fn default() -> Self {
        unsafe { Base2_17 { b: 2 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Both_18 {
    pub __base: Base1_16,
    pub __base_1: Base2_17,
}
impl Both_18 {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Both_18 {
    fn default() -> Self {
        unsafe {
            Both_18 {
                __base: <Base1_16>::default(),
                __base_1: <Base2_17>::default(),
            }
        }
    }
}
pub type E_19 = i32;
pub const E_19_A: E_19 = 4;
pub unsafe fn make_exception_ptr_15(object: ParameterObject<std_runtime_error>) -> ExceptionPtr {
    let object = object.as_ptr() as *mut std_runtime_error;
    match ::libcc2rs::catch::<()>(&["..."], || unsafe {
        ::libcc2rs::throw_unsafe(
            {
                let __p: *mut std_runtime_error =
                    Box::leak(Box::new(<std_runtime_error>::zero_init()));
                std_runtime_error::constructor_3(__p, LvalueRef::bind(object));
                __p
            },
            "std::runtime_error",
            [
                ("St13runtime_error", |__p| Box::new(__p)),
                ("St9exception", |__p| {
                    Box::new(base_ptr!(__p, __base) as *mut std_exception)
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
pub unsafe fn throwing___throw_length_error_20(mut what: *const libc::c_char) {
    ::libcc2rs::throw_unsafe(
        {
            let __p: *mut std_length_error = Box::leak(Box::new(<std_length_error>::zero_init()));
            std_length_error::constructor_2(__p, what);
            __p
        },
        "std::length_error",
        [
            ("St12length_error", |__p| Box::new(__p)),
            ("St11logic_error", |__p| {
                Box::new(base_ptr!(__p, __base) as *mut std_logic_error)
            }),
            ("St9exception", |__p| {
                Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
            }),
        ],
    );
}
pub unsafe fn throwing___throw_bad_alloc_21() {
    ::libcc2rs::throw_unsafe(
        {
            let __p: *mut std_bad_alloc = Box::leak(Box::new(<std_bad_alloc>::zero_init()));
            std_bad_alloc::constructor_1(__p);
            __p
        },
        "std::bad_alloc",
        [
            ("St9bad_alloc", |__p| Box::new(__p)),
            ("St9exception", |__p| {
                Box::new(base_ptr!(__p, __base) as *mut std_exception)
            }),
        ],
    );
}
pub unsafe fn allocator_max_size_22(_a0: LvalueRef<Const<CxxAllocator<Resource>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Resource>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<Resource>() as u64) as usize;
}
pub unsafe fn allocator_construct_23(
    _a0: LvalueRef<CxxAllocator<Resource>>,
    mut object: *mut Resource,
    args: RvalueRef<Resource>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Resource>;
    let args = args.as_ptr() as *mut Resource;
    {
        let __p: *mut Resource = (object as *mut ::libc::c_void).cast();
        (__p).write((*args).clone());
        __p
    };
}
pub unsafe fn allocator_construct_24(
    _a0: LvalueRef<CxxAllocator<Resource>>,
    mut object: *mut Resource,
    args: LvalueRef<Const<Resource>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Resource>;
    let args = args.as_ptr() as *const Resource;
    {
        let __p: *mut Resource = (object as *mut ::libc::c_void).cast();
        (__p).write((*args).clone());
        __p
    };
}
pub unsafe fn allocator_destroy_25(
    _a0: LvalueRef<CxxAllocator<Resource>>,
    mut object: *mut Resource,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Resource>;
    <Resource as Destructible>::destroy(LvalueRef::bind(&raw mut (*object)));
}
pub unsafe fn throwing_allocator_allocate_26(
    self_: LvalueRef<CxxAllocator<Resource>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut Resource {
    let self_ = self_.as_ptr() as *mut CxxAllocator<Resource>;
    if (n)
        > ((9223372036854775807_usize as u64).wrapping_div(::std::mem::size_of::<Resource>() as u64)
            as usize)
    {
        ::libcc2rs::throw_unsafe(
            {
                let __p: *mut std_bad_array_new_length =
                    Box::leak(Box::new(<std_bad_array_new_length>::zero_init()));
                std_bad_array_new_length::constructor_1(__p);
                __p
            },
            "std::bad_array_new_length",
            [
                ("St20bad_array_new_length", |__p| Box::new(__p)),
                ("St9bad_alloc", |__p| {
                    Box::new(base_ptr!(__p, __base) as *mut std_bad_alloc)
                }),
                ("St9exception", |__p| {
                    Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                }),
            ],
        );
    }
    if (n)
        > ((((1_usize) << (47)) as u64).wrapping_div(::std::mem::size_of::<Resource>() as u64)
            as usize)
    {
        throwing___throw_bad_alloc_21();
    }
    return <CxxAllocator<Resource> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_operator_EqualEqual_27(
    _a0: LvalueRef<Const<CxxAllocator<Resource>>>,
    _a1: LvalueRef<Const<CxxAllocator<Resource>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Resource>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<Resource>;
    return true;
}
pub unsafe fn check_memory_of_vector_28(mut n: usize) {
    if (n)
        > ((((1_usize) << (47)) as u64).wrapping_div(::std::mem::size_of::<Resource>() as u64)
            as usize)
    {
        throwing___throw_bad_alloc_21();
    }
}
pub unsafe fn throwing_vector_reserve_10(self_: LvalueRef<CxxVector<Resource>>, mut n: usize) {
    let self_ = self_.as_ptr() as *mut CxxVector<Resource>;
    if (n) > ((*self_).max_size()) {
        throwing___throw_length_error_20(c"vector::reserve".as_ptr());
    }
    check_memory_of_vector_28(n);
    CxxVector::reserve((self_).bind_lvalue(), n);
}
pub struct OrphanRuleMarker;
impl Cpp17EmplaceConstructible<CxxAllocator<Self>, (*const [libc::c_char; 3],), OrphanRuleMarker>
    for Resource
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        p: *mut Self,
        __args: (*const [libc::c_char; 3],),
    ) {
        let (args,) = __args;
        let a = a.as_ptr() as *mut CxxAllocator<Self>;
        {
            temporary!(__tmp_14: Vec<libc::c_char> = ZeroInitialization::zero_init());
            &({
                let __p: *mut Self = (p as *mut ::libc::c_void).cast();
                Resource::constructor_1(
                    __p,
                    ParameterObject::bind(temporary!(
                        __tmp_14 = {
                            let mut __tmp_15 = { (*args).as_ptr() };
                            std::slice::from_raw_parts(
                                __tmp_15,
                                (0..).take_while(|&i| *(__tmp_15).add(i) != 0).count() + 1,
                            )
                            .to_vec()
                        }
                    )),
                );
                __p
            })
        };
    }
}
impl Constructor<(RvalueRef<Self>,)> for Resource {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write((*args).clone());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Resource {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write((*args).clone());
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
