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
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Object {
    pub value: i32,
}
impl Object {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Destructible for Object {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Object;
    }
}
impl Default for Object {
    fn default() -> Self {
        unsafe { Object { value: 3 } }
    }
}
pub static mut calls_1: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub unsafe fn handler_2() {
    if (*(*std::cell::LazyCell::force_mut(&mut *&raw mut calls_1)).prefix_inc()) == (2) {
        set_new_handler_3(None);
    }
}
pub unsafe fn parse_4(mut text: *const libc::c_char) -> usize {
    return (libc::strtoull(text, std::ptr::null_mut(), 0)) as usize;
}
pub unsafe fn run_5(mut name: *const libc::c_char, mut f: FnPtr<fn()>) {
    match ::libcc2rs::catch::<()>(&["St9bad_alloc", "St12length_error"], || unsafe {
        f.call();
        libc::printf(c"%s: ok\n".as_ptr() as *const libc::c_char, name);
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_bad_alloc>("St9bad_alloc") {
                libc::printf(c"%s: bad_alloc\n".as_ptr() as *const libc::c_char, name);
            } else if let Some(__thrown) = __caught.get::<*mut std_length_error>("St12length_error")
            {
                let e: *const std_length_error = __thrown;
                libc::printf(
                    c"%s: %s\n".as_ptr() as *const libc::c_char,
                    name,
                    std_logic_error::what_virtual(LvalueRef::bind(&raw const (*e).__base)),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn run_6(mut name: *const libc::c_char, mut f: FnPtr<fn()>) {
    match ::libcc2rs::catch::<()>(&["St9bad_alloc", "St12length_error"], || unsafe {
        f.call();
        libc::printf(c"%s: ok\n".as_ptr() as *const libc::c_char, name);
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_bad_alloc>("St9bad_alloc") {
                libc::printf(c"%s: bad_alloc\n".as_ptr() as *const libc::c_char, name);
            } else if let Some(__thrown) = __caught.get::<*mut std_length_error>("St12length_error")
            {
                let e: *const std_length_error = __thrown;
                libc::printf(
                    c"%s: %s\n".as_ptr() as *const libc::c_char,
                    name,
                    std_logic_error::what_virtual(LvalueRef::bind(&raw const (*e).__base)),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn run_7(mut name: *const libc::c_char, mut f: FnPtr<fn()>) {
    match ::libcc2rs::catch::<()>(&["St9bad_alloc", "St12length_error"], || unsafe {
        f.call();
        libc::printf(c"%s: ok\n".as_ptr() as *const libc::c_char, name);
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_bad_alloc>("St9bad_alloc") {
                libc::printf(c"%s: bad_alloc\n".as_ptr() as *const libc::c_char, name);
            } else if let Some(__thrown) = __caught.get::<*mut std_length_error>("St12length_error")
            {
                let e: *const std_length_error = __thrown;
                libc::printf(
                    c"%s: %s\n".as_ptr() as *const libc::c_char,
                    name,
                    std_logic_error::what_virtual(LvalueRef::bind(&raw const (*e).__base)),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn run_8(mut name: *const libc::c_char, mut f: FnPtr<fn()>) {
    match ::libcc2rs::catch::<()>(&["St9bad_alloc", "St12length_error"], || unsafe {
        f.call();
        libc::printf(c"%s: ok\n".as_ptr() as *const libc::c_char, name);
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_bad_alloc>("St9bad_alloc") {
                libc::printf(c"%s: bad_alloc\n".as_ptr() as *const libc::c_char, name);
            } else if let Some(__thrown) = __caught.get::<*mut std_length_error>("St12length_error")
            {
                let e: *const std_length_error = __thrown;
                libc::printf(
                    c"%s: %s\n".as_ptr() as *const libc::c_char,
                    name,
                    std_logic_error::what_virtual(LvalueRef::bind(&raw const (*e).__base)),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn run_9(mut name: *const libc::c_char, mut f: FnPtr<fn()>) {
    match ::libcc2rs::catch::<()>(&["St9bad_alloc", "St12length_error"], || unsafe {
        f.call();
        libc::printf(c"%s: ok\n".as_ptr() as *const libc::c_char, name);
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_bad_alloc>("St9bad_alloc") {
                libc::printf(c"%s: bad_alloc\n".as_ptr() as *const libc::c_char, name);
            } else if let Some(__thrown) = __caught.get::<*mut std_length_error>("St12length_error")
            {
                let e: *const std_length_error = __thrown;
                libc::printf(
                    c"%s: %s\n".as_ptr() as *const libc::c_char,
                    name,
                    std_logic_error::what_virtual(LvalueRef::bind(&raw const (*e).__base)),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn run_10(mut name: *const libc::c_char, mut f: FnPtr<fn()>) {
    match ::libcc2rs::catch::<()>(&["St9bad_alloc", "St12length_error"], || unsafe {
        f.call();
        libc::printf(c"%s: ok\n".as_ptr() as *const libc::c_char, name);
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_bad_alloc>("St9bad_alloc") {
                libc::printf(c"%s: bad_alloc\n".as_ptr() as *const libc::c_char, name);
            } else if let Some(__thrown) = __caught.get::<*mut std_length_error>("St12length_error")
            {
                let e: *const std_length_error = __thrown;
                libc::printf(
                    c"%s: %s\n".as_ptr() as *const libc::c_char,
                    name,
                    std_logic_error::what_virtual(LvalueRef::bind(&raw const (*e).__base)),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn run_11(mut name: *const libc::c_char, mut f: FnPtr<fn()>) {
    match ::libcc2rs::catch::<()>(&["St9bad_alloc", "St12length_error"], || unsafe {
        f.call();
        libc::printf(c"%s: ok\n".as_ptr() as *const libc::c_char, name);
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_bad_alloc>("St9bad_alloc") {
                libc::printf(c"%s: bad_alloc\n".as_ptr() as *const libc::c_char, name);
            } else if let Some(__thrown) = __caught.get::<*mut std_length_error>("St12length_error")
            {
                let e: *const std_length_error = __thrown;
                libc::printf(
                    c"%s: %s\n".as_ptr() as *const libc::c_char,
                    name,
                    std_logic_error::what_virtual(LvalueRef::bind(&raw const (*e).__base)),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn run_12(mut name: *const libc::c_char, mut f: FnPtr<fn()>) {
    match ::libcc2rs::catch::<()>(&["St9bad_alloc", "St12length_error"], || unsafe {
        f.call();
        libc::printf(c"%s: ok\n".as_ptr() as *const libc::c_char, name);
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_bad_alloc>("St9bad_alloc") {
                libc::printf(c"%s: bad_alloc\n".as_ptr() as *const libc::c_char, name);
            } else if let Some(__thrown) = __caught.get::<*mut std_length_error>("St12length_error")
            {
                let e: *const std_length_error = __thrown;
                libc::printf(
                    c"%s: %s\n".as_ptr() as *const libc::c_char,
                    name,
                    std_logic_error::what_virtual(LvalueRef::bind(&raw const (*e).__base)),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut texts: [*const libc::c_char; 3] = [
        c"3".as_ptr(),
        c"-1".as_ptr(),
        c"0x1000000000000000".as_ptr(),
    ];
    {
        let mut __begin1: *mut *const libc::c_char = texts.as_mut_ptr();
        let mut __end1: *mut *const libc::c_char = texts.as_mut_ptr().offset((3_i64) as isize);
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut text: *const libc::c_char = *__begin1;
            let mut n: usize = parse_4(text);
            run_5(
                c"chars".as_ptr(),
                lambda!(
                    {
                        let n: *mut usize = &mut n;
                    },
                    || {
                        {
                            let __p = Box::leak(
                                (0..checked_array_size_13(*n))
                                    .map(|_| (0 as libc::c_char))
                                    .collect::<Box<[libc::c_char]>>(),
                            )
                            .as_mut_ptr();
                            if !__p.is_null() {
                                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                                    __p,
                                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                                        / ::std::mem::size_of::<libc::c_char>(),
                                )))
                            }
                        };
                    }
                ),
            );
            run_6(
                c"objects".as_ptr(),
                lambda!(
                    {
                        let n: *mut usize = &mut n;
                    },
                    || {
                        let mut p: *mut Object = libcc2rs::leak_array(Box::leak(
                            (0..checked_array_size_14(*n))
                                .map(|_| <Object>::default())
                                .collect::<Box<[Object]>>(),
                        ));
                        libc::printf(
                            c"%d\n".as_ptr() as *const libc::c_char,
                            (*p.offset((1) as isize)).value,
                        );
                        {
                            let __p = p;
                            if !__p.is_null() {
                                let __n = libcc2rs::take_array_length(__p);
                                for __i in (0..__n).rev() {
                                    Destructible::destroy(ReferenceBinding::bind_lvalue(
                                        __p.add(__i),
                                    ));
                                }
                                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                                    __p, __n,
                                )))
                            }
                        };
                    }
                ),
            );
            run_7(
                c"operator".as_ptr(),
                lambda!(
                    {
                        let n: *mut usize = &mut n;
                    },
                    || {
                        c_free(throwing_operator_New_15(*n));
                    }
                ),
            );
            run_8(
                c"vector".as_ptr(),
                lambda!(
                    {
                        let n: *mut usize = &mut n;
                    },
                    || {
                        {
                            temporary!(__tmp_1: CxxAllocator<i64> = ZeroInitialization::zero_init());
                            temporary!(__tmp_0: CxxVector<i64> = ZeroInitialization::zero_init());
                            (*temporary!(__tmp_0, {
                                temporary!(__tmp_1 = CxxAllocator::zero_init());
                                throwing_vector_construct_16(
                                    &raw mut __tmp_0,
                                    *n,
                                    LvalueRef::bind(&mut __tmp_1),
                                )
                            }))
                            .size()
                        };
                    }
                ),
            );
            run_9(
                c"insert".as_ptr(),
                lambda!(
                    {
                        let n: *mut usize = &mut n;
                    },
                    || {
                        object!(v, CxxVector<i64>, |v| Constructor::construct(v, (1_usize,)));
                        {
                            temporary!(__tmp_3: RandomAccessIterator<i64> = ZeroInitialization::zero_init());
                            temporary!(__tmp_2: RandomAccessIterator<i64> = ZeroInitialization::zero_init());
                            temporary!(__tmp_4: i64 = ZeroInitialization::zero_init());
                            {
                                let mut __v: RandomAccessIterator<i64> =
                                    ZeroInitialization::zero_init();
                                {
                                    let _self_: *mut CxxVector<i64> = &mut v;
                                    temporary!(
                                        __tmp_2,
                                        Constructor::construct(
                                            &raw mut __tmp_2,
                                            ((temporary!(__tmp_3 = (v).begin()))
                                                .bind_lvalue_const(),)
                                        )
                                    );
                                    temporary!(__tmp_4 = 2_i64);
                                    throwing_vector_insert_17(
                                        &raw mut __v,
                                        LvalueRef::bind(_self_),
                                        ParameterObject::bind(&mut __tmp_2),
                                        *n,
                                        LvalueRef::bind(&mut __tmp_4),
                                    )
                                };
                            }
                        };
                        throwing_vector_resize_18(LvalueRef::bind(&mut v), *n);
                        libc::printf(c"%zu\n".as_ptr() as *const libc::c_char, (v).size());
                    }
                ),
            );
        }
    }
    run_10(
        c"string".as_ptr(),
        FnPtr::<fn()>::new(|| unsafe {
            {
                temporary!(__tmp_6: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
                temporary!(__tmp_5: Vec<libc::c_char> = ZeroInitialization::zero_init());
                (*temporary!(__tmp_5, {
                    temporary!(__tmp_6 = CxxAllocator::zero_init());
                    throwing_basic_string_construct_19(
                        &raw mut __tmp_5,
                        parse_4(c"-1".as_ptr()),
                        'x' as libc::c_char,
                        LvalueRef::bind(&mut __tmp_6),
                    )
                }))
                .len()
                    - 1
            };
        }),
    );
    run_11(
        c"resize".as_ptr(),
        FnPtr::<fn()>::new(|| unsafe {
            let mut s: Vec<libc::c_char> = vec![0];
            let _dtor_s = DestroyGuard::new(&raw mut s);
            throwing_basic_string_resize_20(
                LvalueRef::bind(&mut s),
                parse_4(c"-1".as_ptr()),
                'x' as libc::c_char,
            );
        }),
    );
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (({
            let mut __tmp_7 = { parse_4(c"-1".as_ptr()) };
            c_malloc(__tmp_7)
        })
        .is_null()) as i32,
    );
    set_new_handler_3(Some(handler_2 as unsafe fn()));
    run_12(
        c"handler".as_ptr(),
        FnPtr::<fn()>::new(|| unsafe {
            c_free(throwing_operator_New_15(parse_4(c"-1".as_ptr())));
        }),
    );
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        *std::cell::LazyCell::force_mut(&mut *&raw mut calls_1),
    );
    0
}
pub unsafe fn current_new_handler_21() -> LvalueRef<Option<unsafe fn()>> {
    return LvalueRef::bind(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut handler_22)));
}
pub unsafe fn set_new_handler_3(mut handler: Option<unsafe fn()>) -> Option<unsafe fn()> {
    let _noexcept = ::libcc2rs::NoExcept::new();
    let mut old: Option<unsafe fn()> =
        *((current_new_handler_21()).as_ptr() as *mut Option<unsafe fn()>);
    (*((current_new_handler_21()).as_ptr() as *mut Option<unsafe fn()>)) = handler;
    return old;
}
pub unsafe fn get_new_handler_23() -> Option<unsafe fn()> {
    let _noexcept = ::libcc2rs::NoExcept::new();
    return *((current_new_handler_21()).as_ptr() as *mut Option<unsafe fn()>);
}
static mut handler_22: std::cell::LazyCell<Option<unsafe fn()>> =
    std::cell::LazyCell::new(|| unsafe { None });
pub unsafe fn allocator_max_size_24(_a0: LvalueRef<Const<CxxAllocator<i64>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i64>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i64>() as u64) as usize;
}
pub unsafe fn allocator_construct_25(_a0: LvalueRef<CxxAllocator<i64>>, mut object: *mut i64) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i64>;
    {
        let __p: *mut i64 = (object as *mut ::libc::c_void).cast();
        (__p).write(0_i64);
        __p
    };
}
pub unsafe fn allocator_construct_26(
    _a0: LvalueRef<CxxAllocator<i64>>,
    mut object: *mut i64,
    args: LvalueRef<Const<i64>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i64>;
    let args = args.as_ptr() as *const i64;
    {
        let __p: *mut i64 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_27(
    _a0: LvalueRef<CxxAllocator<i64>>,
    mut object: *mut i64,
    args: RvalueRef<i64>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i64>;
    let args = args.as_ptr() as *mut i64;
    {
        let __p: *mut i64 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_destroy_28(_a0: LvalueRef<CxxAllocator<i64>>, mut object: *mut i64) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i64>;
}
pub unsafe fn throwing_allocator_allocate_29(
    self_: LvalueRef<CxxAllocator<i64>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut i64 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<i64>;
    if (n)
        > ((9223372036854775807_usize as u64).wrapping_div(::std::mem::size_of::<i64>() as u64)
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
        > ((((1_usize) << (47)) as u64).wrapping_div(::std::mem::size_of::<i64>() as u64) as usize)
    {
        throwing___throw_bad_alloc_30();
    }
    return <CxxAllocator<i64> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn throwing___throw_length_error_31(mut what: *const libc::c_char) {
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
pub unsafe fn throwing___throw_bad_alloc_30() {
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
pub unsafe fn throwing___throw_bad_array_new_length_32() {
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
pub unsafe fn checked_array_size_13(mut n: usize) -> usize {
    if (n)
        > (((-1_i32 as usize) as u64).wrapping_div(::std::mem::size_of::<libc::c_char>() as u64)
            as usize)
    {
        throwing___throw_bad_array_new_length_32();
    }
    if (((n as u64).wrapping_mul(::std::mem::size_of::<libc::c_char>() as u64)) >> (47)) != (0_u64)
    {
        throwing___throw_bad_alloc_30();
    }
    return n;
}
pub unsafe fn checked_array_size_14(mut n: usize) -> usize {
    if (n)
        > (((-1_i32 as usize) as u64).wrapping_div(::std::mem::size_of::<Object>() as u64) as usize)
    {
        throwing___throw_bad_array_new_length_32();
    }
    if (((n as u64).wrapping_mul(::std::mem::size_of::<Object>() as u64)) >> (47)) != (0_u64) {
        throwing___throw_bad_alloc_30();
    }
    return n;
}
pub unsafe fn throwing_operator_New_15(mut size: usize) -> *mut ::libc::c_void {
    'loop_: while true {
        let mut p: *mut ::libc::c_void = if ((size) >> (47)) == (0_usize) {
            c_malloc(if (size) != (0_usize) { size } else { 1_usize })
        } else {
            std::ptr::null_mut()
        };
        if !((p).is_null()) {
            return p;
        }
        let mut handler: Option<unsafe fn()> = get_new_handler_23();
        if (handler).is_none() {
            throwing___throw_bad_alloc_30();
        }
        (handler).unwrap()();
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn basic_string_max_size_33(_a0: LvalueRef<Const<Vec<libc::c_char>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const Vec<libc::c_char>;
    return ((((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<libc::c_char>() as u64) as u64)
        .wrapping_sub(1_u64) as usize;
}
pub unsafe fn basic_string_resize_34(
    self_: LvalueRef<Vec<libc::c_char>>,
    mut n: usize,
    mut c: libc::c_char,
) {
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    if (n) > ((*self_).len() - 1) {
        {
            (*self_).splice(
                (*self_).len() - 1..(*self_).len() - 1,
                ::std::vec::from_elem(
                    c,
                    ((n as u64).wrapping_sub(((*self_).len() - 1) as u64) as usize) as usize,
                ),
            );
        };
    } else {
        throwing_basic_string_resize_35(LvalueRef::bind(self_), n);
    }
}
pub unsafe fn check_memory_of_string_36(mut n: usize) {
    if (n)
        > ((((1_usize) << (47)) as u64).wrapping_div(::std::mem::size_of::<libc::c_char>() as u64)
            as usize)
    {
        throwing___throw_bad_alloc_30();
    }
}
pub unsafe fn throwing_basic_string_construct_19(
    __return: *mut Vec<libc::c_char>,
    mut n: usize,
    mut c: libc::c_char,
    allocator: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<libc::c_char>;
    if (n)
        >= ((9223372036854775807_usize as u64)
            .wrapping_div(::std::mem::size_of::<libc::c_char>() as u64) as usize)
    {
        throwing___throw_length_error_31(c"basic_string::_M_create".as_ptr());
    }
    check_memory_of_string_36(n);
    __return.write(
        vec![c; (n) as usize]
            .iter()
            .cloned()
            .chain(std::iter::once(0))
            .collect::<Vec<_>>(),
    );
    return;
}
pub unsafe fn throwing_basic_string_resize_35(self_: LvalueRef<Vec<libc::c_char>>, mut n: usize) {
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    if (n) > (basic_string_max_size_33(LvalueRef::bind(self_)) as usize) {
        throwing___throw_length_error_31(c"basic_string::_M_replace_aux".as_ptr());
    }
    check_memory_of_string_36(n);
    {
        let mut __tmp_8 = { n };
        (*self_).pop();
        (*self_).resize((__tmp_8) as usize, 0);
        (*self_).push(0)
    };
}
pub unsafe fn throwing_basic_string_resize_20(
    self_: LvalueRef<Vec<libc::c_char>>,
    mut n: usize,
    mut c: libc::c_char,
) {
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    if (n) > (basic_string_max_size_33(LvalueRef::bind(self_)) as usize) {
        throwing___throw_length_error_31(c"basic_string::_M_replace_aux".as_ptr());
    }
    check_memory_of_string_36(n);
    basic_string_resize_34(LvalueRef::bind(self_), n, c);
}
pub unsafe fn check_memory_of_vector_37(mut n: usize) {
    if (n)
        > ((((1_usize) << (47)) as u64).wrapping_div(::std::mem::size_of::<i64>() as u64) as usize)
    {
        throwing___throw_bad_alloc_30();
    }
}
pub unsafe fn throwing_vector_construct_16(
    __return: *mut CxxVector<i64>,
    mut n: usize,
    allocator: LvalueRef<Const<CxxAllocator<i64>>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i64>;
    if (n)
        > ((9223372036854775807_usize as u64).wrapping_div(::std::mem::size_of::<i64>() as u64)
            as usize)
    {
        throwing___throw_length_error_31(
            c"cannot create std::vector larger than max_size()".as_ptr(),
        );
    }
    check_memory_of_vector_37(n);
    Constructor::construct(__return, (n,));
    return;
}
pub unsafe fn throwing_vector_resize_18(self_: LvalueRef<CxxVector<i64>>, mut n: usize) {
    let self_ = self_.as_ptr() as *mut CxxVector<i64>;
    if (n) > ((*self_).max_size()) {
        throwing___throw_length_error_31(c"vector::_M_default_append".as_ptr());
    }
    check_memory_of_vector_37(n);
    CxxVector::resize((self_).bind_lvalue(), n);
}
pub unsafe fn throwing_vector_insert_17(
    __return: *mut RandomAccessIterator<i64>,
    self_: LvalueRef<CxxVector<i64>>,
    position: ParameterObject<RandomAccessIterator<i64>>,
    mut n: usize,
    value: LvalueRef<Const<i64>>,
) {
    let position = position.as_ptr() as *mut RandomAccessIterator<i64>;
    let self_ = self_.as_ptr() as *mut CxxVector<i64>;
    let value = value.as_ptr() as *const i64;
    if (n) > (((*self_).max_size()).wrapping_sub((*self_).size())) {
        throwing___throw_length_error_31(c"vector::_M_fill_insert".as_ptr());
    }
    check_memory_of_vector_37(((*self_).size() as u64).wrapping_add(n as u64) as usize);
    {
        temporary!(__tmp_9: RandomAccessIterator<i64> = ZeroInitialization::zero_init());
        __return.write(CxxVector::insert_fill(
            (self_).bind_lvalue(),
            (temporary!(
                __tmp_9,
                Constructor::construct(&raw mut __tmp_9, ((position).bind_lvalue_const(),))
            ))
            .bind_parameter_object(),
            n,
            (value).bind_lvalue_const(),
        ));
        return;
    };
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const calls_1);
}
