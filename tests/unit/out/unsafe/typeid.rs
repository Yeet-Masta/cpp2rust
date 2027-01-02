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
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_type_info {
    name_: *const libc::c_char,
}
impl std_type_info {
    pub unsafe fn constructor_1(this: *mut Self, mut name: *const libc::c_char) {
        (&raw mut (*this).name_).write(name);
    }
    pub unsafe fn name(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_type_info;
        return (*this).name_;
    }
    pub unsafe fn before(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_type_info;
        let other = other.as_ptr() as *const std_type_info;
        return (std_type_info::__compare(LvalueRef::bind(this), LvalueRef::bind(other))) < (0);
    }
    pub unsafe fn hash_code(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_type_info;
        let mut hash: usize = 14695981039346656037_u64 as usize;
        {
            let mut c: *const libc::c_char = (*this).name_;
            'loop_: while ((*c) as i32) != (0) {
                'for_body: {
                    hash = (((hash) ^ (((*c) as u8) as usize)) as u64)
                        .wrapping_mul(1099511628211_u64 as u64) as usize;
                }
                c.prefix_inc();
            }
        }
        return hash;
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_type_info;
        let other = other.as_ptr() as *const std_type_info;
        return (std_type_info::__compare(LvalueRef::bind(this), LvalueRef::bind(other))) == (0);
    }
    pub unsafe fn operator_ne(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_type_info;
        let other = other.as_ptr() as *const std_type_info;
        return (std_type_info::__compare(LvalueRef::bind(this), LvalueRef::bind(other))) != (0);
    }
    unsafe fn __compare(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> i32 {
        let this = this.as_ptr() as *const std_type_info;
        let other = other.as_ptr() as *const std_type_info;
        let mut a: *const libc::c_char = (*this).name_;
        let mut b: *const libc::c_char = (*other).name_;
        'loop_: while (((*a) as i32) != (0)) && (((*a) as i32) == ((*b) as i32)) {
            a.prefix_inc();
            b.prefix_inc();
        }
        return (((*a) as u8) as i32) - (((*b) as u8) as i32);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_bad_typeid {
    pub __base: std_exception,
}
impl std_bad_typeid {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_typeid>(c"St10bad_typeid"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_bad_typeid, __base) as *mut std_bad_typeid;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_bad_typeid>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_bad_typeid, __base) as *mut std_bad_typeid;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_bad_typeid, __base) as *mut std_bad_typeid;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_bad_typeid::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_bad_typeid,
                __base
            ) as *const std_bad_typeid))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_bad_typeid>>) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std_bad_typeid,
            __base
        ) as *const std_exception))
    }
}
impl std_bad_typeid {
    unsafe fn delete_virtual(__p: *mut std_bad_typeid) {
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_bad_typeid {
    unsafe fn destroy_virtual(this: LvalueRef<std_bad_typeid>) {
        let __p = this.as_ptr() as *mut std_bad_typeid;
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_bad_typeid {
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_bad_typeid;
        return c"std::bad_typeid".as_ptr();
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_bad_typeid>>) {
        let _a0 = _a0.as_ptr() as *const std_bad_typeid;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_typeid::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std_bad_typeid>) {
        let _a0 = _a0.as_ptr() as *mut std_bad_typeid;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_typeid::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_exception::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_typeid::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___any_construct {
    __empty: EmptyObject,
}
pub static mut value_0: std::cell::LazyCell<libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { 0 as libc::c_char });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___any_tag_double_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std___any_value {
    pub __vptr: VPtr<std___any_value_VTable>,
}
pub struct std___any_value_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std___any_value, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std___any_value),
    pub __destroy: unsafe fn(*mut std___any_value),
    pub clone: unsafe fn(LvalueRef<Const<std___any_value>>) -> *mut std___any_value,
    pub tag: unsafe fn(LvalueRef<Const<std___any_value>>) -> *const libc::c_char,
    pub type_: unsafe fn(LvalueRef<Const<std___any_value>>) -> LvalueRef<Const<std_type_info>>,
}
impl std___any_value {
    const __VTABLE_0: std___any_value_VTable = std___any_value_VTable {
        __type: TypeInfo::of::<std___any_value>(c"St11__any_value"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        clone: |__this| pure_virtual_call(),
        tag: |__this| pure_virtual_call(),
        type_: |__this| pure_virtual_call(),
    };
    pub unsafe fn clone_virtual(this: LvalueRef<Const<std___any_value>>) -> *mut std___any_value {
        let __f = (*(this.as_ptr() as *const std___any_value))
            .__vptr
            .get()
            .clone;
        __f(this)
    }
    pub unsafe fn tag_virtual(this: LvalueRef<Const<std___any_value>>) -> *const libc::c_char {
        let __f = (*(this.as_ptr() as *const std___any_value))
            .__vptr
            .get()
            .tag;
        __f(this)
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<Const<std___any_value>>,
    ) -> LvalueRef<Const<std_type_info>> {
        let __f = (*(this.as_ptr() as *const std___any_value))
            .__vptr
            .get()
            .type_;
        __f(this)
    }
}
impl std___any_value {
    unsafe fn delete_virtual(__p: *mut std___any_value) {
        let __p = __p as *mut std___any_value;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___any_value {
    unsafe fn destroy_virtual(this: LvalueRef<std___any_value>) {
        let __p = this.as_ptr() as *mut std___any_value;
        let __p = __p as *mut std___any_value;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___any_value {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std___any_value>>) {
        let _a0 = _a0.as_ptr() as *const std___any_value;
        (&raw mut (*this).__vptr).write(VPtr::new(&std___any_value::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std___any_value::__VTABLE_0));
    }
}
impl Destructible for std___any_value {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___any_value;
        (&raw mut (*this).__vptr).write(VPtr::new(&std___any_value::__VTABLE_0));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
impl std___any_holder_double_ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        mut _a0: std___any_construct,
        args: RvalueRef<f64>,
    ) {
        let args = args.as_ptr() as *mut f64;
        std___any_value::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___any_holder_double_::__VTABLE_0));
        (&raw mut (*this).value).write(*args);
    }
}
impl std___any_holder_double_ {
    pub unsafe fn constructor_1_2(
        this: *mut Self,
        mut _a0: std___any_construct,
        args: LvalueRef<Const<f64>>,
    ) {
        let args = args.as_ptr() as *const f64;
        std___any_value::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___any_holder_double_::__VTABLE_0));
        (&raw mut (*this).value).write(*args);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___any_holder_double_ {
    pub __base: std___any_value,
    pub value: f64,
}
impl std___any_holder_double_ {
    const __VTABLE_0: std___any_value_VTable = std___any_value_VTable {
        __type: TypeInfo::of::<std___any_holder_double_>(c"St12__any_holderIdE"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std___any_holder_double_, __base)
                as *mut std___any_holder_double_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___any_holder_double_>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std___any_holder_double_, __base)
                as *mut std___any_holder_double_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std___any_holder_double_, __base)
                as *mut std___any_holder_double_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        clone: |__this| unsafe {
            std___any_holder_double_::clone(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std___any_value,
                std___any_holder_double_,
                __base
            )
                as *const std___any_holder_double_))
        },
        tag: |__this| unsafe {
            std___any_holder_double_::tag(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std___any_value,
                std___any_holder_double_,
                __base
            )
                as *const std___any_holder_double_))
        },
        type_: |__this| unsafe {
            std___any_holder_double_::type_(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std___any_value,
                std___any_holder_double_,
                __base
            )
                as *const std___any_holder_double_))
        },
    };
    pub unsafe fn clone_virtual(
        this: LvalueRef<Const<std___any_holder_double_>>,
    ) -> *mut std___any_value {
        std___any_value::clone_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std___any_holder_double_,
            __base
        ) as *const std___any_value))
    }
    pub unsafe fn tag_virtual(
        this: LvalueRef<Const<std___any_holder_double_>>,
    ) -> *const libc::c_char {
        std___any_value::tag_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std___any_holder_double_,
            __base
        ) as *const std___any_value))
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<Const<std___any_holder_double_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        std___any_value::type__virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std___any_holder_double_,
            __base
        ) as *const std___any_value))
    }
}
impl std___any_holder_double_ {
    unsafe fn delete_virtual(__p: *mut std___any_holder_double_) {
        let __p = base_ptr!(__p, __base) as *mut std___any_value;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___any_holder_double_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___any_holder_double_>) {
        let __p = this.as_ptr() as *mut std___any_holder_double_;
        let __p = base_ptr!(__p, __base) as *mut std___any_value;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___any_holder_double_ {
    pub unsafe fn clone(this: LvalueRef<Const<Self>>) -> *mut std___any_value {
        let this = this.as_ptr() as *const std___any_holder_double_;
        return base_ptr!(
            {
                let __p: *mut std___any_holder_double_ =
                    Box::leak(Box::new(<std___any_holder_double_>::zero_init()));
                std___any_holder_double_::constructor_1_2(
                    __p,
                    <std___any_construct>::default(),
                    LvalueRef::bind(&(*this).value),
                );
                __p
            },
            __base
        ) as *mut std___any_value;
    }
    pub unsafe fn tag(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std___any_holder_double_;
        return &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut value_0))
            as *const libc::c_char;
    }
    pub unsafe fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *const std___any_holder_double_;
        return LvalueRef::bind((type_info_of_1(c"d".as_ptr())).as_ptr() as *const std_type_info);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___any_holder_double_>>) {
        let _a0 = _a0.as_ptr() as *const std___any_holder_double_;
        std___any_value::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___any_holder_double_::__VTABLE_0));
        (&raw mut (*this).value).write((*_a0).value);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___any_holder_double_>) {
        let _a0 = _a0.as_ptr() as *mut std___any_holder_double_;
        std___any_value::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___any_holder_double_::__VTABLE_0));
        (&raw mut (*this).value).write((*_a0).value);
    }
}
impl std_any {
    pub unsafe fn constructor_4_1(this: *mut Self, value: RvalueRef<f64>) {
        let value = value.as_ptr() as *mut f64;
        (&raw mut (*this).value_).write(base_ptr!(
            {
                let __p: *mut std___any_holder_double_ =
                    Box::leak(Box::new(<std___any_holder_double_>::zero_init()));
                std___any_holder_double_::constructor_1_1(
                    __p,
                    <std___any_construct>::default(),
                    RvalueRef::bind(value),
                );
                __p
            },
            __base
        ) as *mut std___any_value);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_any {
    value_: *mut std___any_value,
}
impl std_any {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, other: LvalueRef<Const<std_any>>) {
        let other = other.as_ptr() as *const std_any;
        (&raw mut (*this).value_).write(if ((*other).value_).is_null() {
            std::ptr::null_mut()
        } else {
            std___any_value::clone_virtual(LvalueRef::bind(
                &raw const (*((*other).value_).cast_const()),
            ))
        });
    }
    pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std_any>) {
        let other = other.as_ptr() as *mut std_any;
        (&raw mut (*this).value_).write((*other).value_);
        (*other).value_ = std::ptr::null_mut();
    }
    pub unsafe fn reset(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_any;
        {
            let __p = (*this).value_;
            if !__p.is_null() {
                let __p = __p as *mut std___any_value;
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
        (*this).value_ = std::ptr::null_mut();
    }
    pub unsafe fn swap(this: LvalueRef<Self>, other: LvalueRef<std_any>) {
        let this = this.as_ptr() as *mut std_any;
        let other = other.as_ptr() as *mut std_any;
        let mut value: *mut std___any_value = (*this).value_;
        (*this).value_ = (*other).value_;
        (*other).value_ = value;
    }
    pub unsafe fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_any;
        return !(((*this).value_).is_null());
    }
    pub unsafe fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *const std_any;
        return LvalueRef::bind(if ((*this).value_).is_null() {
            (type_info_of_1(c"v".as_ptr())).as_ptr() as *const std_type_info
        } else {
            (std___any_value::type__virtual(LvalueRef::bind(
                &raw const (*((*this).value_).cast_const()),
            )))
            .as_ptr() as *const std_type_info
        });
    }
}
impl Destructible for std_any {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_any;
        std_any::reset(LvalueRef::bind(this));
    }
}
impl CopyAssignable for std_any {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_any>>,
    ) -> LvalueRef<std_any> {
        let this = this.as_ptr() as *mut std_any;
        let other = other.as_ptr() as *const std_any;
        object!(copy, std_any::constructor_2(LvalueRef::bind(other)));
        std_any::swap(LvalueRef::bind(this), LvalueRef::bind(&mut copy));
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for std_any {
    unsafe fn move_assign(this: LvalueRef<Self>, other: RvalueRef<std_any>) -> LvalueRef<std_any> {
        let this = this.as_ptr() as *mut std_any;
        let other = other.as_ptr() as *mut std_any;
        object!(moved, std_any::constructor_3(RvalueRef::bind(other)));
        std_any::swap(LvalueRef::bind(this), LvalueRef::bind(&mut moved));
        return LvalueRef::bind(&mut (*this));
    }
}
impl Default for std_any {
    fn default() -> Self {
        unsafe {
            std_any {
                value_: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false__
{
    base_: std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_,
}
impl
    std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false__
{
}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false__ { type DifferenceType = isize ; type ValueType = (std_type_index, i32) ; type Pointer = *mut (std_type_index, i32) ; type Reference = LvalueRef<(std_type_index, i32) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___true__
{
    base_: std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___true__ { type DifferenceType = isize ; type ValueType = (std_type_index, i32) ; type Pointer = *const (std_type_index, i32) ; type Reference = LvalueRef<Const<(std_type_index, i32) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_allocator_arg_t {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_mapped {
    __empty: EmptyObject,
}
pub unsafe fn __cpp2rust_new_node_2(
    allocator: LvalueRef<Const<CxxAllocator<(std_type_index, Vec<libc::c_char>)>>>,
    args: LvalueRef<Const<(std_type_index, Vec<libc::c_char>)>>,
) -> *mut std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(std_type_index, Vec<libc::c_char>)>;
    let args = args.as_ptr() as *const (std_type_index, Vec<libc::c_char>);
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___  = Box::leak(Box::new(<std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___ >::zero_init()));
            std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___::constructor_1_1(__p, LvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_3(
    allocator: LvalueRef<Const<CxxAllocator<(std_type_index, Vec<libc::c_char>)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<std_type_index>,
) -> *mut std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(std_type_index, Vec<libc::c_char>)>;
    let args_1 = args_1.as_ptr() as *mut std___cpp2rust_mapped;
    let args_2 = args_2.as_ptr() as *mut std_type_index;
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___  = Box::leak(Box::new(<std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___ >::zero_init()));
            std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___::constructor_2_2(__p,   * args_1   , RvalueRef::bind(args_2 )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_4(
    allocator: LvalueRef<Const<CxxAllocator<(std_type_index, i32)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<std_type_index>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_std_type_index__int__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(std_type_index, i32)>;
    let args_1 = args_1.as_ptr() as *mut std___cpp2rust_mapped;
    let args_2 = args_2.as_ptr() as *mut std_type_index;
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_type_index__int__ =
                Box::leak(Box::new(
                    <std___cpp2rust_tree_node_std_pair_const_std_type_index__int__>::zero_init(),
                ));
            std___cpp2rust_tree_node_std_pair_const_std_type_index__int__::constructor_2_1(
                __p,
                *args_1,
                RvalueRef::bind(args_2),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_5(
    allocator: LvalueRef<Const<CxxAllocator<(std_type_index, i32)>>>,
    args: LvalueRef<Const<(std_type_index, i32)>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_std_type_index__int__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(std_type_index, i32)>;
    let args = args.as_ptr() as *const (std_type_index, i32);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_type_index__int__ =
                Box::leak(Box::new(
                    <std___cpp2rust_tree_node_std_pair_const_std_type_index__int__>::zero_init(),
                ));
            std___cpp2rust_tree_node_std_pair_const_std_type_index__int__::constructor_1_2(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_6(
    allocator: LvalueRef<Const<CxxAllocator<(std_type_index, i32)>>>,
    args: RvalueRef<(std_type_index, i32)>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_std_type_index__int__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(std_type_index, i32)>;
    let args = args.as_ptr() as *mut (std_type_index, i32);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_type_index__int__ =
                Box::leak(Box::new(
                    <std___cpp2rust_tree_node_std_pair_const_std_type_index__int__>::zero_init(),
                ));
            std___cpp2rust_tree_node_std_pair_const_std_type_index__int__::constructor_1_3(
                __p,
                RvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_7(
    allocator: LvalueRef<Const<CxxAllocator<(std_type_index, Vec<libc::c_char>)>>>,
    args: LvalueRef<(std_type_index, Vec<libc::c_char>)>,
) -> *mut std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(std_type_index, Vec<libc::c_char>)>;
    let args = args.as_ptr() as *mut (std_type_index, Vec<libc::c_char>);
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___  = Box::leak(Box::new(<std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___ >::zero_init()));
            std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___::constructor_1_3(__p, LvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_8(
    allocator: LvalueRef<Const<CxxAllocator<(std_type_index, Vec<libc::c_char>)>>>,
    args: RvalueRef<(std_type_index, Vec<libc::c_char>)>,
) -> *mut std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(std_type_index, Vec<libc::c_char>)>;
    let args = args.as_ptr() as *mut (std_type_index, Vec<libc::c_char>);
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___  = Box::leak(Box::new(<std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___ >::zero_init()));
            std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___::constructor_1_4(__p, RvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_9(
    allocator: LvalueRef<Const<CxxAllocator<(std_type_index, Vec<libc::c_char>)>>>,
    mut object : *mut std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(std_type_index, Vec<libc::c_char>)>;
    {
        {
            let __p = object;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_delete_10(
    allocator: LvalueRef<Const<CxxAllocator<(std_type_index, i32)>>>,
    mut object: *mut std___cpp2rust_tree_node_std_pair_const_std_type_index__int__,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(std_type_index, i32)>;
    {
        {
            let __p = object;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_copied_11(
    __return: *mut CxxAllocator<(std_type_index, i32)>,
    allocator: LvalueRef<Const<CxxAllocator<(std_type_index, i32)>>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(std_type_index, i32)>;
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copied_12(
    __return: *mut CxxAllocator<(std_type_index, Vec<libc::c_char>)>,
    allocator: LvalueRef<Const<CxxAllocator<(std_type_index, Vec<libc::c_char>)>>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(std_type_index, Vec<libc::c_char>)>;
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_13(
    a: LvalueRef<Const<CxxAllocator<(std_type_index, i32)>>>,
    b: LvalueRef<Const<CxxAllocator<(std_type_index, i32)>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<(std_type_index, i32)>;
    let b = b.as_ptr() as *const CxxAllocator<(std_type_index, i32)>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_14(
    a: LvalueRef<Const<CxxAllocator<(std_type_index, Vec<libc::c_char>)>>>,
    b: LvalueRef<Const<CxxAllocator<(std_type_index, Vec<libc::c_char>)>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<(std_type_index, Vec<libc::c_char>)>;
    let b = b.as_ptr() as *const CxxAllocator<(std_type_index, Vec<libc::c_char>)>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_15(
    a: LvalueRef<Const<CxxAllocator<(std_type_index, i32)>>>,
    b: LvalueRef<Const<CxxAllocator<(std_type_index, i32)>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<(std_type_index, i32)>;
    let b = b.as_ptr() as *const CxxAllocator<(std_type_index, i32)>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_16(
    a: LvalueRef<Const<CxxAllocator<(std_type_index, Vec<libc::c_char>)>>>,
    b: LvalueRef<Const<CxxAllocator<(std_type_index, Vec<libc::c_char>)>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<(std_type_index, Vec<libc::c_char>)>;
    let b = b.as_ptr() as *const CxxAllocator<(std_type_index, Vec<libc::c_char>)>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_move_allocator_17(
    allocator: LvalueRef<CxxAllocator<(std_type_index, i32)>>,
    other: LvalueRef<CxxAllocator<(std_type_index, i32)>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(std_type_index, i32)>;
    let other = other.as_ptr() as *mut CxxAllocator<(std_type_index, i32)>;
    {}
}
pub unsafe fn __cpp2rust_move_allocator_18(
    allocator: LvalueRef<CxxAllocator<(std_type_index, Vec<libc::c_char>)>>,
    other: LvalueRef<CxxAllocator<(std_type_index, Vec<libc::c_char>)>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(std_type_index, Vec<libc::c_char>)>;
    let other = other.as_ptr() as *mut CxxAllocator<(std_type_index, Vec<libc::c_char>)>;
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_19(
    allocator: LvalueRef<CxxAllocator<(std_type_index, i32)>>,
    other: LvalueRef<Const<CxxAllocator<(std_type_index, i32)>>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(std_type_index, i32)>;
    let other = other.as_ptr() as *const CxxAllocator<(std_type_index, i32)>;
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_20(
    allocator: LvalueRef<CxxAllocator<(std_type_index, Vec<libc::c_char>)>>,
    other: LvalueRef<Const<CxxAllocator<(std_type_index, Vec<libc::c_char>)>>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(std_type_index, Vec<libc::c_char>)>;
    let other = other.as_ptr() as *const CxxAllocator<(std_type_index, Vec<libc::c_char>)>;
    {}
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_equal_to_std_type_index_ {
    __empty: EmptyObject,
}
impl std_equal_to_std_type_index_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<std_type_index>>,
        b: LvalueRef<Const<std_type_index>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_equal_to_std_type_index_;
        let a = a.as_ptr() as *const std_type_index;
        let b = b.as_ptr() as *const std_type_index;
        return std_type_index::operator_eq(LvalueRef::bind(&raw const (*a)), LvalueRef::bind(b));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_std_type_index_ {
    __empty: EmptyObject,
}
impl std_less_std_type_index_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<std_type_index>>,
        b: LvalueRef<Const<std_type_index>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_less_std_type_index_;
        let a = a.as_ptr() as *const std_type_index;
        let b = b.as_ptr() as *const std_type_index;
        return std_type_index::operator_lt(LvalueRef::bind(&raw const (*a)), LvalueRef::bind(b));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_std_type_index__std_basic_string_char__ {
    __empty: EmptyObject,
}
impl std___cpp2rust_key_of_map_std_type_index__std_basic_string_char__ {
    pub unsafe fn key(
        value: LvalueRef<Const<(std_type_index, Vec<libc::c_char>)>>,
    ) -> LvalueRef<Const<std_type_index>> {
        let value = value.as_ptr() as *const (std_type_index, Vec<libc::c_char>);
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_std_type_index__int_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_key_of_map_std_type_index__int_ {
    pub unsafe fn key(
        value: LvalueRef<Const<(std_type_index, i32)>>,
    ) -> LvalueRef<Const<std_type_index>> {
        let value = value.as_ptr() as *const (std_type_index, i32);
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char_____std_pair_const_std_type_index__std_basic_string_char____std_allocator_std_pair_const_std_type_index__std_basic_string_char____
{
    pub __node_:
        *mut std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___,
    pub __allocator_: *mut CxxAllocator<(std_type_index, Vec<libc::c_char>)>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char_____std_pair_const_std_type_index__std_basic_string_char____std_allocator_std_pair_const_std_type_index__std_basic_string_char____ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char_____std_pair_const_std_type_index__std_basic_string_char____std_allocator_std_pair_const_std_type_index__std_basic_string_char____ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char_____std_pair_const_std_type_index__std_basic_string_char____std_allocator_std_pair_const_std_type_index__std_basic_string_char____  ; (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char_____std_pair_const_std_type_index__std_basic_string_char____std_allocator_std_pair_const_std_type_index__std_basic_string_char____ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char_____std_pair_const_std_type_index__std_basic_string_char____std_allocator_std_pair_const_std_type_index__std_basic_string_char____  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char_____std_pair_const_std_type_index__std_basic_string_char____std_allocator_std_pair_const_std_type_index__std_basic_string_char____  ; let mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(std_type_index, Vec<libc::c_char>)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char_____std_pair_const_std_type_index__std_basic_string_char____std_allocator_std_pair_const_std_type_index__std_basic_string_char____ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char_____std_pair_const_std_type_index__std_basic_string_char____std_allocator_std_pair_const_std_type_index__std_basic_string_char____ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char_____std_pair_const_std_type_index__std_basic_string_char____std_allocator_std_pair_const_std_type_index__std_basic_string_char____ > { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char_____std_pair_const_std_type_index__std_basic_string_char____std_allocator_std_pair_const_std_type_index__std_basic_string_char____  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char_____std_pair_const_std_type_index__std_basic_string_char____std_allocator_std_pair_const_std_type_index__std_basic_string_char____  ; object!(taken, std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char_____std_pair_const_std_type_index__std_basic_string_char____std_allocator_std_pair_const_std_type_index__std_basic_string_char____::constructor_3(RvalueRef::bind(other ))); ;
;
if   ( this ) != (   other   )   { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char_____std_pair_const_std_type_index__std_basic_string_char____std_allocator_std_pair_const_std_type_index__std_basic_string_char____::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char_____std_pair_const_std_type_index__std_basic_string_char____std_allocator_std_pair_const_std_type_index__std_basic_string_char____ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char_____std_pair_const_std_type_index__std_basic_string_char____std_allocator_std_pair_const_std_type_index__std_basic_string_char____  ; if ! ( ( ( * this ) . __node_ ).is_null() ) {   { let _allocator: *const CxxAllocator<(std_type_index, Vec<libc::c_char>)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___  = ( * this ) . __node_ ; __cpp2rust_delete_9 ( LvalueRef ::bind ( _allocator ) , _object , ) }   ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char_____std_pair_const_std_type_index__std_basic_string_char____std_allocator_std_pair_const_std_type_index__std_basic_string_char____ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char_____std_pair_const_std_type_index__std_basic_string_char____std_allocator_std_pair_const_std_type_index__std_basic_string_char____ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__int____std_pair_const_std_type_index__int___std_allocator_std_pair_const_std_type_index__int___
{
    pub __node_: *mut std___cpp2rust_tree_node_std_pair_const_std_type_index__int__,
    pub __allocator_: *mut CxxAllocator<(std_type_index, i32)>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__int____std_pair_const_std_type_index__int___std_allocator_std_pair_const_std_type_index__int___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__int____std_pair_const_std_type_index__int___std_allocator_std_pair_const_std_type_index__int___ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__int____std_pair_const_std_type_index__int___std_allocator_std_pair_const_std_type_index__int___  ; (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__int____std_pair_const_std_type_index__int___std_allocator_std_pair_const_std_type_index__int___ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__int____std_pair_const_std_type_index__int___std_allocator_std_pair_const_std_type_index__int___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__int____std_pair_const_std_type_index__int___std_allocator_std_pair_const_std_type_index__int___  ; let mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_type_index__int__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(std_type_index, i32)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__int____std_pair_const_std_type_index__int___std_allocator_std_pair_const_std_type_index__int___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__int____std_pair_const_std_type_index__int___std_allocator_std_pair_const_std_type_index__int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__int____std_pair_const_std_type_index__int___std_allocator_std_pair_const_std_type_index__int___ > { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__int____std_pair_const_std_type_index__int___std_allocator_std_pair_const_std_type_index__int___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__int____std_pair_const_std_type_index__int___std_allocator_std_pair_const_std_type_index__int___  ; object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__int____std_pair_const_std_type_index__int___std_allocator_std_pair_const_std_type_index__int___::constructor_3(RvalueRef::bind(other ))); ;
;
if   ( this ) != (   other   )   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__int____std_pair_const_std_type_index__int___std_allocator_std_pair_const_std_type_index__int___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__int____std_pair_const_std_type_index__int___std_allocator_std_pair_const_std_type_index__int___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__int____std_pair_const_std_type_index__int___std_allocator_std_pair_const_std_type_index__int___  ; if ! ( ( ( * this ) . __node_ ).is_null() ) {   { let _allocator: *const CxxAllocator<(std_type_index, i32)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_std_type_index__int__  = ( * this ) . __node_ ; __cpp2rust_delete_10 ( LvalueRef ::bind ( _allocator ) , _object , ) }   ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__int____std_pair_const_std_type_index__int___std_allocator_std_pair_const_std_type_index__int___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__int____std_pair_const_std_type_index__int___std_allocator_std_pair_const_std_type_index__int___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char_____std_pair_const_std_type_index__std_basic_string_char____std_allocator_std_pair_const_std_type_index__std_basic_string_char_____ { pub position : std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char_____std_pair_const_std_type_index__std_basic_string_char____std_allocator_std_pair_const_std_type_index__std_basic_string_char____ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char_____std_pair_const_std_type_index__std_basic_string_char____std_allocator_std_pair_const_std_type_index__std_basic_string_char_____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char_____std_pair_const_std_type_index__std_basic_string_char____std_allocator_std_pair_const_std_type_index__std_basic_string_char_____ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char_____std_pair_const_std_type_index__std_basic_string_char____std_allocator_std_pair_const_std_type_index__std_basic_string_char_____  ; (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char_____std_pair_const_std_type_index__std_basic_string_char____std_allocator_std_pair_const_std_type_index__std_basic_string_char____::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).node));
 } }); } pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char_____std_pair_const_std_type_index__std_basic_string_char____std_allocator_std_pair_const_std_type_index__std_basic_string_char_____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char_____std_pair_const_std_type_index__std_basic_string_char____std_allocator_std_pair_const_std_type_index__std_basic_string_char_____ { position : <std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char_____std_pair_const_std_type_index__std_basic_string_char____std_allocator_std_pair_const_std_type_index__std_basic_string_char____ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__int____std_pair_const_std_type_index__int___std_allocator_std_pair_const_std_type_index__int____ { pub position : std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__int____std_pair_const_std_type_index__int___std_allocator_std_pair_const_std_type_index__int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__int____std_pair_const_std_type_index__int___std_allocator_std_pair_const_std_type_index__int____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__int____std_pair_const_std_type_index__int___std_allocator_std_pair_const_std_type_index__int____ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__int____std_pair_const_std_type_index__int___std_allocator_std_pair_const_std_type_index__int____  ; (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__int____std_pair_const_std_type_index__int___std_allocator_std_pair_const_std_type_index__int___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).node));
 } }); } pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__int____std_pair_const_std_type_index__int___std_allocator_std_pair_const_std_type_index__int____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__int____std_pair_const_std_type_index__int___std_allocator_std_pair_const_std_type_index__int____ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__int____std_pair_const_std_type_index__int___std_allocator_std_pair_const_std_type_index__int___ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_link {
    pub parent: *mut std___cpp2rust_tree_link,
    pub left: *mut std___cpp2rust_tree_link,
    pub right: *mut std___cpp2rust_tree_link,
    pub red: bool,
}
impl std___cpp2rust_tree_link {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tree_link {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_link {
                parent: std::ptr::null_mut(),
                left: std::ptr::null_mut(),
                right: std::ptr::null_mut(),
                red: true,
            }
        }
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_type_index__int__ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: LvalueRef<Const<(std_type_index, i32)>>) {
        let args = args.as_ptr() as *const (std_type_index, i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(&raw mut (*this).value, ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_type_index__int__ {
    pub unsafe fn constructor_1_3(this: *mut Self, args: RvalueRef<(std_type_index, i32)>) {
        let args = args.as_ptr() as *mut (std_type_index, i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        move_keyed_pair(&raw mut (*this).value, (args).bind_rvalue());
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_type_index__int__ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<std_type_index>,
    ) {
        let key = key.as_ptr() as *mut std_type_index;
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write(*key);
            (&raw mut (*&raw mut (*this).value).1).write(0_i32);
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_node_std_pair_const_std_type_index__int__ {
    pub __base: std___cpp2rust_tree_link,
    pub value: (std_type_index, i32),
}
pub unsafe fn __cpp2rust_tree_next_21(
    mut link: *mut std___cpp2rust_tree_link,
) -> *mut std___cpp2rust_tree_link {
    if !(((*link).right).is_null()) {
        link = (*link).right;
        'loop_: while !(((*link).left).is_null()) {
            link = (*link).left;
        }
        return link;
    }
    let mut parent: *mut std___cpp2rust_tree_link = (*link).parent;
    'loop_: while (link) == ((*parent).right) {
        link = parent;
        parent = (*parent).parent;
    }
    return if ((*link).right) != (parent) {
        parent
    } else {
        link
    };
}
pub unsafe fn __cpp2rust_tree_previous_22(
    mut link: *mut std___cpp2rust_tree_link,
) -> *mut std___cpp2rust_tree_link {
    if ((*link).red) && ((((*link).parent).is_null()) || (((*(*link).parent).parent) == (link))) {
        return (*link).right;
    }
    if !(((*link).left).is_null()) {
        link = (*link).left;
        'loop_: while !(((*link).right).is_null()) {
            link = (*link).right;
        }
        return link;
    }
    let mut parent: *mut std___cpp2rust_tree_link = (*link).parent;
    'loop_: while (link) == ((*parent).left) {
        link = parent;
        parent = (*parent).parent;
    }
    return parent;
}
pub unsafe fn __cpp2rust_tree_replace_23(
    mut header: *mut std___cpp2rust_tree_link,
    mut from: *mut std___cpp2rust_tree_link,
    mut to: *mut std___cpp2rust_tree_link,
) {
    let mut parent: *mut std___cpp2rust_tree_link = (*from).parent;
    if (parent) == (header) {
        (*header).parent = to;
    } else if (from) == ((*parent).left) {
        (*parent).left = to;
    } else {
        (*parent).right = to;
    }
    if !((to).is_null()) {
        (*to).parent = parent;
    }
}
pub unsafe fn __cpp2rust_tree_rotate_left_24(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).right;
    (*link).right = (*up).left;
    if !(((*up).left).is_null()) {
        (*(*up).left).parent = link;
    }
    __cpp2rust_tree_replace_23(header, link, up);
    (*up).left = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_rotate_right_25(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).left;
    (*link).left = (*up).right;
    if !(((*up).right).is_null()) {
        (*(*up).right).parent = link;
    }
    __cpp2rust_tree_replace_23(header, link, up);
    (*up).right = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_insert_26(
    mut header: *mut std___cpp2rust_tree_link,
    mut parent: *mut std___cpp2rust_tree_link,
    mut left: bool,
    mut link: *mut std___cpp2rust_tree_link,
) {
    (*link).parent = parent;
    (*link).left = std::ptr::null_mut();
    (*link).right = std::ptr::null_mut();
    (*link).red = true;
    if (parent) == (header) {
        (*header).parent = link;
        (*header).left = link;
        (*header).right = link;
    } else if left {
        (*parent).left = link;
        if (parent) == ((*header).left) {
            (*header).left = link;
        }
    } else {
        (*parent).right = link;
        if (parent) == ((*header).right) {
            (*header).right = link;
        }
    }
    'loop_: while ((link) != ((*header).parent)) && ((*(*link).parent).red) {
        parent = (*link).parent;
        let mut grandparent: *mut std___cpp2rust_tree_link = (*parent).parent;
        let mut parent_left: bool = (parent) == ((*grandparent).left);
        let mut uncle: *mut std___cpp2rust_tree_link = if parent_left {
            (*grandparent).right
        } else {
            (*grandparent).left
        };
        if (!((uncle).is_null())) && ((*uncle).red) {
            (*parent).red = false;
            (*uncle).red = false;
            (*grandparent).red = true;
            link = grandparent;
            continue 'loop_;
        }
        if parent_left {
            if (link) == ((*parent).right) {
                __cpp2rust_tree_rotate_left_24(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_right_25(header, grandparent);
        } else {
            if (link) == ((*parent).left) {
                __cpp2rust_tree_rotate_right_25(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_left_24(header, grandparent);
        }
    }
    (*(*header).parent).red = false;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(std_type_index, i32)> {
        let this = this.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_;
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_pair_const_std_type_index__int__,
                __base
            )
                as *mut std___cpp2rust_tree_node_std_pair_const_std_type_index__int__))
                .value,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut (std_type_index, i32) {
        let this = this.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_;
        return &mut (*(derived_ptr!(
            (*this).__link_,
            std___cpp2rust_tree_node_std_pair_const_std_type_index__int__,
            __base
        )
            as *mut std___cpp2rust_tree_node_std_pair_const_std_type_index__int__))
            .value as *mut (std_type_index, i32);
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_> {
        let this = this.as_ptr()
            as *mut std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_;
        (*this).__link_ = __cpp2rust_tree_next_21((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_ {
        let this = this.as_ptr()
            as *mut std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_;
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_ =
            *this;
        (*this).__link_ = __cpp2rust_tree_next_21((*this).__link_);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_ {
    type DifferenceType = isize;
    type ValueType = (std_type_index, i32);
    type Pointer = *mut (std_type_index, i32);
    type Reference = LvalueRef<(std_type_index, i32)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<
            Const<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_>,
        >,
    ) {
        let other = other.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_;
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___true_ {}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___true_ {
    type DifferenceType = isize;
    type ValueType = (std_type_index, i32);
    type Pointer = *const (std_type_index, i32);
    type Reference = LvalueRef<Const<(std_type_index, i32)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub unsafe fn operator_ne_27(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_>>,
) -> bool {
    let a = a.as_ptr()
        as *const std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_;
    let b = b.as_ptr()
        as *const std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_;
    return ((*a).__link_) != ((*b).__link_);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_std_type_index_,
    allocator_: CxxAllocator<(std_type_index, i32)>,
}
impl std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_std_type_index_ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_ >>, ) { let other =  other.as_ptr() as *const std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_  ; (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_11 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_  ; (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); ( * other ) . header_ =  Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ;
std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_  ; return ( * this ) . size_ ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<std_type_index >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_  ; let key =  key.as_ptr() as *const std_type_index  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::__lower_bound_81_class_std_type_index ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_type_index__int__ , ) { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_  ; __cpp2rust_delete_10 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_  ; if   { let _a: *const CxxAllocator<(std_type_index, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(std_type_index, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_13 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_ = std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_0: std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_ = ZeroInitialization::zero_init());  { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_  = & position ; temporary!(__tmp_0 = std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_27 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_0 ) , ) }   } { 'for_body: { { temporary!(__tmp_1: std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_ = ZeroInitialization::zero_init());  { let __object = this ; let _hint: std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_1 = std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_type_index__int__  = std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::__new_77_struct_std_pair_const_class_std_type_index__int_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (std_type_index, i32) ) ) ) , ) ; std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::__insert_hint ( LvalueRef::bind(__object) , _hint , _node , ) }   } ;
} std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<std_type_index >> { return LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_type_index__int_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_type_index__int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_type_index__int__ ) ) . value ) , ) ).as_ptr() as *const std_type_index   ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_type_index >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_  ; let key =  key.as_ptr() as *const std_type_index  ; let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_std_type_index_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const std_type_index   ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if   ( parent ) == ( ( * ( * this ) . header_ ) . left )   { return parent ;
} previous = __cpp2rust_tree_previous_22 ( parent , ) ;
} return if std_less_std_type_index_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const std_type_index   ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_type_index__int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_  ; let mut left : bool = (   ( parent ) == ( ( * this ) . header_ )   ) || ( std_less_std_type_index_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_type_index__int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const std_type_index   ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const std_type_index   ) , ) ) ;
;
;
__cpp2rust_tree_insert_26 ( ( * this ) . header_ , parent , left ,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_type_index__int__ , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_  ; { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_type_index__int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const std_type_index   ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_ = std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::lower_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_type_index__int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const std_type_index   ) , ) ;
;
;
std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ( position  ,  false  ) ) ;
return ;
;
} __return .write ( ( std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::__attach ( LvalueRef::bind(this ) , parent , node , )  ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_type_index__int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_  ; { return { temporary!(__tmp_2: (std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_, bool) = ZeroInitialization::zero_init());( *temporary!(__tmp_2, std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_2 , node , ) )   ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_  ; ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_  ; 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) ,  derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_type_index__int__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_type_index__int__   , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_  ; let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link =  base_ptr!(std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::__new_77_const_struct_std_pair_const_class_std_type_index__int__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_std_type_index__int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_type_index__int__ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link   ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_ >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_  ; if   ( ( * other ) . size_ ) == ( 0_usize )   { ;
return ;
;
} ( * ( * this ) . header_ ) . parent =   { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) }   ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} unsafe fn __new_77_struct_std___cpp2rust_mapped_class_std_type_index ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<std_type_index >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_type_index__int__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_  ; let args_0 =  args_0.as_ptr() as *mut std___cpp2rust_mapped  ; let args_1 =  args_1.as_ptr() as *mut std_type_index  ; return __cpp2rust_new_node_4 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_77_const_struct_std_pair_const_class_std_type_index__int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(std_type_index, i32) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_type_index__int__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_  ; let args =  args.as_ptr() as *const (std_type_index, i32)  ; return __cpp2rust_new_node_5 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_77_struct_std_pair_const_class_std_type_index__int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(std_type_index, i32) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_type_index__int__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_  ; let args =  args.as_ptr() as *mut (std_type_index, i32)  ; return __cpp2rust_new_node_6 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_81_class_std_type_index ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_type_index >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_  ; let key =  key.as_ptr() as *const std_type_index  ; let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_std_type_index_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const std_type_index   ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_  ; if   ( ( this ) .cast_const() ) != (   other   )   { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::clear ( LvalueRef::bind(this ) , ) ;
_ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
  { let _allocator: *mut CxxAllocator<(std_type_index, i32)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(std_type_index, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_19 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_  ; if   ( this ) != (   other   )   { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::clear ( LvalueRef::bind(this ) , ) ;
if   { let _a: *const CxxAllocator<(std_type_index, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(std_type_index, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_15 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   {   { let _allocator: *mut CxxAllocator<(std_type_index, i32)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(std_type_index, i32)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_17 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} _ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_std_type_index__int__value_compare {
    compare_: std_less_std_type_index_,
}
impl std_map_std_type_index__int__value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_std_type_index__int__std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int___ { pub __base : std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_ , }
impl std_map_std_type_index__int__std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int___ { pub unsafe fn constructor_1(this: *mut Self, ) { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::constructor_1(&raw mut (*this).__base) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn operator_index_5 ( this: LvalueRef<Self> , key: RvalueRef<std_type_index >, ) -> LvalueRef<i32 > { let this =  this.as_ptr() as *mut std_map_std_type_index__int__std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int___  ; let key =  key.as_ptr() as *mut std_type_index  ; return LvalueRef ::bind ( { temporary!(__tmp_3: (std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_, bool) = ZeroInitialization::zero_init());& mut (  * std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_ :: operator_arrow ( LvalueRef::bind(& ( *temporary!(__tmp_3, std_map_std_type_index__int__std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int___::try_emplace_11 ( LvalueRef::bind(this ) , &raw mut __tmp_3 , RvalueRef ::bind ( key ) , ) )   ).0 ) , )   ).1 } ) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_map_std_type_index__int__std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int___ >>, ) { let _a0 =  _a0.as_ptr() as *const std_map_std_type_index__int__std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int___  ; std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_map_std_type_index__int__std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int___ >, ) { let _a0 =  _a0.as_ptr() as *mut std_map_std_type_index__int__std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int___  ; std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn try_emplace_11 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_, bool) , key: RvalueRef<std_type_index >, ) { let this =  this.as_ptr() as *mut std_map_std_type_index__int__std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int___  ; let key =  key.as_ptr() as *mut std_type_index  ; std_map_std_type_index__int__std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int___::__try_emplace_18_class_std_type_index ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , ) ;
return ;
;
} unsafe fn __try_emplace_18_class_std_type_index ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_, bool) , key: RvalueRef<std_type_index >, ) { let this =  this.as_ptr() as *mut std_map_std_type_index__int__std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int___  ; let key =  key.as_ptr() as *mut std_type_index  ; let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ( std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::lower_bound_60 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , )  ,  false  ) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_4: std___cpp2rust_mapped = ZeroInitialization::zero_init());(   { let __object = &raw mut ( * this ) . __base ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_type_index__int__  =   { temporary!(__tmp_4 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::__new_77_struct_std___cpp2rust_mapped_class_std_type_index ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_4 ) , RvalueRef ::bind ( key ) , ) }   ; std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::__attach ( LvalueRef::bind(__object) , parent , _node , ) }    ,  true  ) } ) ;
return ;
;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_hash_std_type_index_ {
    __empty: EmptyObject,
}
impl std_hash_std_type_index_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        index: LvalueRef<Const<std_type_index>>,
    ) -> usize {
        let this = this.as_ptr() as *const std_hash_std_type_index_;
        let index = index.as_ptr() as *const std_type_index;
        return std_type_index::hash_code(LvalueRef::bind(&raw const (*index)));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_B_ {
    __empty: EmptyObject,
}
impl std_default_delete_B_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut B) {
        let this = this.as_ptr() as *const std_default_delete_B_;
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((::std::mem::size_of::<B>()) > (0_usize), "sizeof(T) > 0");;
        {
            let __p = p;
            if !__p.is_null() {
                let __p = __p as *mut B;
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_M_ {
    __empty: EmptyObject,
}
impl std_default_delete_M_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut M) {
        let this = this.as_ptr() as *const std_default_delete_M_;
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((::std::mem::size_of::<M>()) > (0_usize), "sizeof(T) > 0");;
        {
            let __p = p;
            if !__p.is_null() {
                let __p = base_ptr!(__p, __base_1.__base) as *mut B;
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_M_ptr__std_default_delete_M___true_ {
    pub pointer_: *mut M,
}
impl std___unique_ptr_data_M_ptr__std_default_delete_M___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut M) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut M) {
        let this = this.as_ptr() as *mut std___unique_ptr_data_M_ptr__std_default_delete_M___true_;
        let mut deleter: std_default_delete_M_ = <std_default_delete_M_>::default();
        std_default_delete_M_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
}
impl std___unique_ptr_data_B_ptr__std_default_delete_B___true_ {
    pub unsafe fn constructor_4_1(
        this: *mut Self,
        mut p: *mut B,
        _a1: LvalueRef<std___unique_ptr_data_M_ptr__std_default_delete_M___true_>,
        mut _a2: TrueType,
    ) {
        let _a1 = _a1.as_ptr() as *mut std___unique_ptr_data_M_ptr__std_default_delete_M___true_;
        (&raw mut (*this).pointer_).write(p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_B_ptr__std_default_delete_B___true_ {
    pub pointer_: *mut B,
}
impl std___unique_ptr_data_B_ptr__std_default_delete_B___true_ {
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut B) {
        let this = this.as_ptr() as *mut std___unique_ptr_data_B_ptr__std_default_delete_B___true_;
        let mut deleter: std_default_delete_B_ = <std_default_delete_B_>::default();
        std_default_delete_B_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
}
impl std_unique_ptr_B__std_default_delete_B__ {
    pub unsafe fn constructor_7_1(
        this: *mut Self,
        other: RvalueRef<std_unique_ptr_M__std_default_delete_M__>,
    ) {
        let other = other.as_ptr() as *mut std_unique_ptr_M__std_default_delete_M__;
        std___unique_ptr_data_B_ptr__std_default_delete_B___true_::constructor_4_1(
            &raw mut (*this).data_,
            base_ptr!(
                std_unique_ptr_M__std_default_delete_M__::release(LvalueRef::bind(
                    &raw mut (*other)
                ),),
                __base_1.__base
            ) as *mut B,
            LvalueRef::bind(&mut (*other).data_),
            TrueType,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_B__std_default_delete_B__ {
    data_: std___unique_ptr_data_B_ptr__std_default_delete_B___true_,
}
impl std_unique_ptr_B__std_default_delete_B__ {
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<B> {
        let this = this.as_ptr() as *const std_unique_ptr_B__std_default_delete_B__;
        return LvalueRef::bind(&mut (*(*this).data_.pointer_));
    }
}
impl Destructible for std_unique_ptr_B__std_default_delete_B__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std_unique_ptr_B__std_default_delete_B__;
        if !(((*this).data_.pointer_).is_null()) {
            {
                let _p: *mut B = (*this).data_.pointer_;
                std___unique_ptr_data_B_ptr__std_default_delete_B___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            };
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl std_unique_ptr_M__std_default_delete_M__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut M) {
        std___unique_ptr_data_M_ptr__std_default_delete_M___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_M__std_default_delete_M__ {
    data_: std___unique_ptr_data_M_ptr__std_default_delete_M___true_,
}
impl std_unique_ptr_M__std_default_delete_M__ {
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut M {
        let this = this.as_ptr() as *mut std_unique_ptr_M__std_default_delete_M__;
        let mut p: *mut M = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible for std_unique_ptr_M__std_default_delete_M__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std_unique_ptr_M__std_default_delete_M__;
        if !(((*this).data_.pointer_).is_null()) {
            {
                let _p: *mut M = (*this).data_.pointer_;
                std___unique_ptr_data_M_ptr__std_default_delete_M___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            };
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
pub unsafe fn make_unique_28(__return: *mut std_unique_ptr_M__std_default_delete_M__) {
    std_unique_ptr_M__std_default_delete_M__::constructor_3_1(__return, {
        let __p: *mut M = Box::leak(Box::new(<M>::zero_init()));
        M::constructor_1(__p);
        __p
    });
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_type_index {
    info_: *const std_type_info,
}
impl std_type_index {
    pub unsafe fn constructor_1(this: *mut Self, info: LvalueRef<Const<std_type_info>>) {
        let info = info.as_ptr() as *const std_type_info;
        (&raw mut (*this).info_).write(info);
    }
    pub unsafe fn name(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_type_index;
        return std_type_info::name(LvalueRef::bind(&raw const (*(*this).info_)));
    }
    pub unsafe fn hash_code(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_type_index;
        return std_type_info::hash_code(LvalueRef::bind(&raw const (*(*this).info_)));
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_index>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_type_index;
        let other = other.as_ptr() as *const std_type_index;
        return {
            let _other: *const std_type_info = &(*(*other).info_);
            std_type_info::operator_eq(
                LvalueRef::bind(&raw const (*(*this).info_)),
                LvalueRef::bind(_other),
            )
        };
    }
    pub unsafe fn operator_ne(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_index>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_type_index;
        let other = other.as_ptr() as *const std_type_index;
        return {
            let _other: *const std_type_info = &(*(*other).info_);
            std_type_info::operator_ne(
                LvalueRef::bind(&raw const (*(*this).info_)),
                LvalueRef::bind(_other),
            )
        };
    }
    pub unsafe fn operator_lt(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_index>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_type_index;
        let other = other.as_ptr() as *const std_type_index;
        return {
            let _other: *const std_type_info = &(*(*other).info_);
            std_type_info::before(
                LvalueRef::bind(&raw const (*(*this).info_)),
                LvalueRef::bind(_other),
            )
        };
    }
    pub unsafe fn operator_gt(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_index>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_type_index;
        let other = other.as_ptr() as *const std_type_index;
        return {
            let _other: *const std_type_info = &(*(*this).info_);
            std_type_info::before(
                LvalueRef::bind(&raw const (*(*other).info_)),
                LvalueRef::bind(_other),
            )
        };
    }
    pub unsafe fn operator_le(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_index>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_type_index;
        let other = other.as_ptr() as *const std_type_index;
        return !({
            let _other: *const std_type_info = &(*(*this).info_);
            std_type_info::before(
                LvalueRef::bind(&raw const (*(*other).info_)),
                LvalueRef::bind(_other),
            )
        });
    }
    pub unsafe fn operator_ge(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_index>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_type_index;
        let other = other.as_ptr() as *const std_type_index;
        return !({
            let _other: *const std_type_info = &(*(*other).info_);
            std_type_info::before(
                LvalueRef::bind(&raw const (*(*this).info_)),
                LvalueRef::bind(_other),
            )
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_link {
    pub next: *mut std___cpp2rust_hash_link,
}
impl std___cpp2rust_hash_link {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_hash_link {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_hash_link {
                next: std::ptr::null_mut(),
            }
        }
    }
}
impl std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        args: LvalueRef<Const<(std_type_index, Vec<libc::c_char>)>>,
    ) {
        let args = args.as_ptr() as *const (std_type_index, Vec<libc::c_char>);
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        Constructor::construct(&raw mut (*this).value, ((args).bind_lvalue_const(),));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
            }
        });
    }
}
impl std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___ {
    pub unsafe fn constructor_1_3(
        this: *mut Self,
        args: LvalueRef<(std_type_index, Vec<libc::c_char>)>,
    ) {
        let args = args.as_ptr() as *mut (std_type_index, Vec<libc::c_char>);
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        Constructor::construct(&raw mut (*this).value, ((args).bind_lvalue_const(),));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
            }
        });
    }
}
impl std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___ {
    pub unsafe fn constructor_1_4(
        this: *mut Self,
        args: RvalueRef<(std_type_index, Vec<libc::c_char>)>,
    ) {
        let args = args.as_ptr() as *mut (std_type_index, Vec<libc::c_char>);
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        move_keyed_pair(&raw mut (*this).value, (args).bind_rvalue());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
            }
        });
    }
}
impl std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___ {
    pub unsafe fn constructor_2_2(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<std_type_index>,
    ) {
        let key = key.as_ptr() as *mut std_type_index;
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        {
            (&raw mut (*&raw mut (*this).value).0).write(*key);
            (&raw mut (*&raw mut (*this).value).1).write(vec![0]);
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, CopyAssignable, MoveAssignable)]
pub struct std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___ {
    pub __base: std___cpp2rust_hash_link,
    pub code: usize,
    pub value: (std_type_index, Vec<libc::c_char>),
}
impl std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        _a0: RvalueRef<
            std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___,
        >,
    ) {
        let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___  ;
        (&raw mut (*this).__base).write((*_a0).__base);
        (&raw mut (*this).code).write((*_a0).code);
        move_keyed_pair(&raw mut (*this).value, (&mut (*_a0).value).bind_rvalue());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
            }
        });
    }
}
pub unsafe fn __cpp2rust_next_bucket_count_30(mut n: usize) -> usize {
    if (n) < (14_usize) {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut small_31))[n] as usize;
    }
    let mut count: usize = (::std::mem::size_of::<[u32; 239]>() as usize)
        .wrapping_div(::std::mem::size_of::<u32>() as usize);
    let mut first: usize = 0_usize;
    'loop_: while (count) > (0_usize) {
        let mut half: usize = (count).wrapping_div(2_usize);
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut primes_32))[(first).wrapping_add(half)]
            as usize)
            < (n)
        {
            first = (first).wrapping_add((half).wrapping_add(1_usize));
            count = (count).wrapping_sub((half).wrapping_add(1_usize));
        } else {
            count = half;
        }
    }
    return if (first)
        < ((::std::mem::size_of::<[u32; 239]>() as usize)
            .wrapping_div(::std::mem::size_of::<u32>() as usize))
    {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut primes_32))[first] as usize
    } else {
        (n) | (1_usize)
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_
{
    pub __link_: *mut std___cpp2rust_hash_link,
}
impl std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_hash_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<(std_type_index, Vec<libc::c_char>)> {
        let this =  this.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_  ;
        return LvalueRef ::bind ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___ ) ) . value ) ;
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<
        std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_,
    > {
        let this =  this.as_ptr() as *mut std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_  ;
        (*this).__link_ = (*(*this).__link_).next;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_
    {
        let this =  this.as_ptr() as *mut std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_  ;
        let mut old : std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_ =   * this   ;
        (*this).__link_ = (*(*this).__link_).next;
        return old;
    }
}
impl IteratorTraits
    for std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_
{
    type DifferenceType = isize;
    type ValueType = (std_type_index, Vec<libc::c_char>);
    type Pointer = *mut (std_type_index, Vec<libc::c_char>);
    type Reference = LvalueRef<(std_type_index, Vec<libc::c_char>)>;
    type IteratorCategory = ForwardIteratorTag;
}
impl Default
    for std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_
{
    fn default() -> Self {
        unsafe {
            std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_ { __link_ : std::ptr::null_mut() , }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____true_
{
    pub __link_: *mut std___cpp2rust_hash_link,
}
impl std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____true_ {}
impl IteratorTraits
    for std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____true_
{
    type DifferenceType = isize;
    type ValueType = (std_type_index, Vec<libc::c_char>);
    type Pointer = *const (std_type_index, Vec<libc::c_char>);
    type Reference = LvalueRef<Const<(std_type_index, Vec<libc::c_char>)>>;
    type IteratorCategory = ForwardIteratorTag;
}
pub unsafe fn operator_ne_33(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_ >>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_ >>,
) -> bool {
    let a =  a.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_  ;
    let b =  b.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_  ;
    return ((*a).__link_) != ((*b).__link_);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_local_iterator_std_pair_const_std_type_index__std_basic_string_char____false_
{
    pub __base:
        std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_,
    pub __bucket_: usize,
    pub __bucket_count_: usize,
}
impl std___cpp2rust_hash_local_iterator_std_pair_const_std_type_index__std_basic_string_char____false_ { }
impl IteratorTraits for std___cpp2rust_hash_local_iterator_std_pair_const_std_type_index__std_basic_string_char____false_ { type DifferenceType = isize ; type ValueType = (std_type_index, Vec<libc::c_char>) ; type Pointer = *mut (std_type_index, Vec<libc::c_char>) ; type Reference = LvalueRef<(std_type_index, Vec<libc::c_char>) >; type IteratorCategory = ForwardIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_local_iterator_std_pair_const_std_type_index__std_basic_string_char____true_
{
    pub __base:
        std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____true_,
    pub __bucket_: usize,
    pub __bucket_count_: usize,
}
impl
    std___cpp2rust_hash_local_iterator_std_pair_const_std_type_index__std_basic_string_char____true_
{
}
impl IteratorTraits for std___cpp2rust_hash_local_iterator_std_pair_const_std_type_index__std_basic_string_char____true_ { type DifferenceType = isize ; type ValueType = (std_type_index, Vec<libc::c_char>) ; type Pointer = *const (std_type_index, Vec<libc::c_char>) ; type Reference = LvalueRef<Const<(std_type_index, Vec<libc::c_char>) >>; type IteratorCategory = ForwardIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_
{
    head_: *mut std___cpp2rust_hash_link,
    buckets_: *mut *mut std___cpp2rust_hash_link,
    bucket_count_: usize,
    size_: usize,
    max_load_factor_: f32,
    next_resize_: usize,
    hash_: std_hash_std_type_index_,
    equal_: std_equal_to_std_type_index_,
    allocator_: CxxAllocator<(std_type_index, Vec<libc::c_char>)>,
}
impl std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_ { pub unsafe fn constructor_9(this: *mut Self, values: ParameterObject<CxxInitializerList<(std_type_index, Vec<libc::c_char>)> >, mut buckets: usize , hash: LvalueRef<Const<std_hash_std_type_index_ >>, equal: LvalueRef<Const<std_equal_to_std_type_index_ >>, allocator: LvalueRef<Const<CxxAllocator<(std_type_index, Vec<libc::c_char>)> >>, ) { let values =  values.as_ptr() as *mut CxxInitializerList<(std_type_index, Vec<libc::c_char>)>  ; let hash =  hash.as_ptr() as *const std_hash_std_type_index_  ; let equal =  equal.as_ptr() as *const std_equal_to_std_type_index_  ; let allocator =  allocator.as_ptr() as *const CxxAllocator<(std_type_index, Vec<libc::c_char>)>  ; (&raw mut (*this).head_).write( Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link   ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(  * hash   ); (&raw mut (*this).equal_).write(  * equal   ); (&raw mut (*this).allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__reset ( LvalueRef::bind(this ) , 1_usize , ) ;
  { let _first: *const (std_type_index, Vec<libc::c_char>)  = (  * values   ).begin() ; let _last: *const (std_type_index, Vec<libc::c_char>)  = (  * values   ).end() ; std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__insert_all_80_const_struct_std_pair_const_class_std_type_index__class_std_basic_string_char____ptr ( LvalueRef::bind(this ) , _first , _last , buckets , ) }   ;
} pub unsafe fn constructor_13(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_ >>, ) { let other =  other.as_ptr() as *const std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_  ; (&raw mut (*this).head_).write( Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link   ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); __cpp2rust_copied_12 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_15(this: *mut Self, other: RvalueRef<std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_  ; (&raw mut (*this).head_).write(( * other ) . head_ ); (&raw mut (*this).buckets_).write(( * other ) . buckets_ ); (&raw mut (*this).bucket_count_).write(( * other ) . bucket_count_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).max_load_factor_).write(( * other ) . max_load_factor_ ); (&raw mut (*this).next_resize_).write(( * other ) . next_resize_ ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); (&raw mut (*this).allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); ( * other ) . head_ =  Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link   ;
( * other ) . buckets_ = std::ptr::null_mut() ;
( * other ) . size_ = 0_usize ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} pub unsafe fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_  ; return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_::constructor_2(&raw mut __v, ( * ( * this ) . head_ ) . next ) ;
__v } ;
} pub unsafe fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_  ; return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_::constructor_2(&raw mut __v, std::ptr::null_mut() ) ;
__v } ;
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_  ; return ( * this ) . size_ ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_  ; std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__destroy ( LvalueRef::bind(this ) , ) ;
  { let _count: usize  = ( * this ) . bucket_count_ ; std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__reset ( LvalueRef::bind(this ) , _count , ) }   ;
} pub unsafe fn insert_41 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_, bool) , value: LvalueRef<Const<(std_type_index, Vec<libc::c_char>) >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_  ; let value =  value.as_ptr() as *const (std_type_index, Vec<libc::c_char>)  ; { let mut code : usize = std_hash_std_type_index_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . hash_ ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_type_index__std_basic_string_char__::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const std_type_index   ) , ) ;
;
;
{ let mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___ = std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__find_91_class_std_type_index ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_type_index__std_basic_string_char__::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const std_type_index   ) , code , ) ;
;
;
if ! ( node ).is_null() { __return .write ( ( { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ) ;
__v }  ,  false  ) ) ;
return ;
;
} } __return .write ( (   { let __object = this ; let _node: *mut std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___  = std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__new_77_const_struct_std_pair_const_class_std_type_index__class_std_basic_string_char____ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( value ) , ) ; std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__attach ( LvalueRef::bind(__object) , _node , code , std::ptr::null_mut() , ) }    ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___ , ) { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_  ; __cpp2rust_delete_9 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_  ; swap((& mut ( * this ) . head_ ).bind_lvalue(), (& mut ( * other ) . head_ ).bind_lvalue()) ;
swap((& mut ( * this ) . buckets_ ).bind_lvalue(), (& mut ( * other ) . buckets_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . max_load_factor_ ).bind_lvalue(), (& mut ( * other ) . max_load_factor_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . hash_ ).bind_lvalue(), (& mut ( * other ) . hash_ ).bind_lvalue()) ;
swap((& mut ( * this ) . equal_ ).bind_lvalue(), (& mut ( * other ) . equal_ ).bind_lvalue()) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_  ; if   { let _a: *const CxxAllocator<(std_type_index, Vec<libc::c_char>)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(std_type_index, Vec<libc::c_char>)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_14 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} else { { let mut position : std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_ = std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::begin_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_5: std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_ = ZeroInitialization::zero_init());  { let _a: *const std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_  = & position ; temporary!(__tmp_5 = std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::end_24 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_33 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_5 ) , ) }   } { 'for_body: { { let mut __v: (std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_, bool)  = ZeroInitialization::zero_init();   { let __object = this ; let _node: *mut std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___  = std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__new_77_struct_std_pair_const_class_std_type_index__class_std_basic_string_char___ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (std_type_index, Vec<libc::c_char>) ) ) ) , ) ; std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__insert_node ( LvalueRef::bind(__object) , &raw mut __v , _node , ) }   ;
} ;
} std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} } unsafe fn __key ( mut link : *const std___cpp2rust_hash_link , ) -> LvalueRef<Const<std_type_index >> { return LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_type_index__std_basic_string_char__::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___, __base) as *const std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___ ) ) . value ) , ) ).as_ptr() as *const std_type_index   ) ;
} unsafe fn __bucket ( this: LvalueRef<Const<Self>> , mut link : *const std___cpp2rust_hash_link , ) -> usize { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_  ; return ( ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___, __base) as *const std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___ ) ) . code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
} unsafe fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_  ; let mut count : usize = __cpp2rust_next_bucket_count_30 ( n , ) ;
;
;
if   ( n ) != ( 0_usize )   { ( * this ) . next_resize_ =   (   (   count as f64   ) * (   ( * this ) . max_load_factor_ as f64   )   ) as usize   ;
} return count ;
} unsafe fn __grow ( this: LvalueRef<Self> , mut n : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_  ; if   ( ( ( * this ) . size_ ) . wrapping_add ( n ) ) <= ( ( * this ) . next_resize_ )   { ;
return ;
;
} let mut size : usize = ( ( * this ) . size_ ) . wrapping_add ( n ) ;
;
;
if (   ( ( * this ) . next_resize_ ) == ( 0_usize )   ) && (   ( size ) < ( 11_usize )   ) { size = 11_usize ;
} let mut needed : f64 =   (   size as f64   ) / (   ( * this ) . max_load_factor_ as f64   )   ;
;
;
if   ( needed ) >= (   ( * this ) . bucket_count_ as f64   )   { let mut count : usize = (   needed as usize   ) . wrapping_add ( 1_usize ) ;
;
;
if   ( count ) < ( ( ( * this ) . bucket_count_ ) . wrapping_mul ( 2_usize ) )   { count = ( ( * this ) . bucket_count_ ) . wrapping_mul ( 2_usize ) ;
} ( { let __object = this ; let _count: usize  = std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__next_bucket_count ( LvalueRef::bind(this ) , count , ) ; std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__rehash ( LvalueRef::bind(__object) , _count , ) } ) ;
} else { ( * this ) . next_resize_ =   (   (   ( * this ) . bucket_count_ as f64   ) * (   ( * this ) . max_load_factor_ as f64   )   ) as usize   ;
} } unsafe fn __attach ( this: LvalueRef<Self> , mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___ , mut code : usize , mut hint : *mut std___cpp2rust_hash_link , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_  ; { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__grow ( LvalueRef::bind(this ) , 1_usize , ) ;
( * node ) . code = code ;
  { let _bucket: usize  = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ; std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__link_first ( LvalueRef::bind(this ) ,  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   , _bucket , ) }   ;
} ( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ) ;
__v } ;
} unsafe fn __link_first ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_hash_link , mut bucket : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_  ; if ! ( (   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   ).is_null() ) { ( * link ) . next = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next = link ;
;
return ;
;
} ( * link ) . next = ( * ( * this ) . head_ ) . next ;
( * ( * this ) . head_ ) . next = link ;
if ! ( ( ( * link ) . next ).is_null() ) { ( * ( * this ) . buckets_ . offset ( ( std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( ( * link ) . next ) .cast_const() , ) ) as isize ) ) = link ;
} ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = ( * this ) . head_ ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_, bool) , mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___ , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_  ; let mut code : usize = std_hash_std_type_index_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . hash_ ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_type_index__std_basic_string_char__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const std_type_index   ) , ) ;
;
;
{ { let mut found : *mut std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___ = std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__find_91_class_std_type_index ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_type_index__std_basic_string_char__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const std_type_index   ) , code , ) ;
;
;
if ! ( found ).is_null() { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ( { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_::constructor_2(&raw mut __v,  base_ptr!(found , __base) as *mut std___cpp2rust_hash_link   ) ;
__v }  ,  false  ) ) ;
return ;
;
} } __return .write ( ( std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__attach ( LvalueRef::bind(this ) , node , code , std::ptr::null_mut() , )  ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_  ; let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__reset_buckets ( LvalueRef::bind(this ) , count , ) ;
let mut previous : *mut std___cpp2rust_hash_link = std::ptr::null_mut() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
let mut bucket : usize = std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( link ) .cast_const() , ) ;
;
;
{ std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__link_first ( LvalueRef::bind(this ) , link , bucket , ) ;
} previous = link ;
previous_bucket = bucket ;
link = next ;
} } unsafe fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_  ; if (   ( count ) != ( ( * this ) . bucket_count_ )   ) || ( ( ( * this ) . buckets_ ).is_null() ) { { let __p = ( * this ) . buckets_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std___cpp2rust_hash_link >()))) } } ;
( * this ) . buckets_ = Box::leak((0..checked_array_size_34 ( count , ) ).map(|_| std::ptr::null_mut()).collect::<Box<[*mut std___cpp2rust_hash_link ]>>()) .as_mut_ptr() ;
( * this ) . bucket_count_ = count ;
} { let mut i : usize = 0_usize ;
;
;
'loop_: while   ( i ) < ( count )   { 'for_body: { ( * ( * this ) . buckets_ . offset ( ( i ) as isize ) ) = std::ptr::null_mut() ;
} i .prefix_inc() ;
} } } unsafe fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_  ; ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
( * this ) . size_ = 0_usize ;
std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__reset_buckets ( LvalueRef::bind(this ) , count , ) ;
} unsafe fn __destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_  ; let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) ,  derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___   , ) ;
link = next ;
} ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_ >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_  ; std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__reset ( LvalueRef::bind(this ) , ( * other ) . bucket_count_ , ) ;
let mut last : *mut std___cpp2rust_hash_link = ( * this ) . head_ ;
;
;
{ let mut link : *mut std___cpp2rust_hash_link = ( * ( * other ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___ = std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__new_77_struct_std_pair_const_class_std_type_index__class_std_basic_string_char____ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & mut ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___ ) ) . value ) , ) ;
;
;
( * node ) . code = ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___ ) ) . code ;
( * last ) . next =  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ;
let mut bucket : usize = std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) ,  base_ptr!(node , __base) as *const std___cpp2rust_hash_link   , ) ;
;
;
if (   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   ).is_null() { ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = last ;
} last =  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ;
} link = ( * link ) . next ;
} } ( * this ) . size_ = ( * other ) . size_ ;
( * this ) . max_load_factor_ = ( * other ) . max_load_factor_ ;
( * this ) . next_resize_ = ( * other ) . next_resize_ ;
} unsafe fn __new_77_const_struct_std_pair_const_class_std_type_index__class_std_basic_string_char____ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(std_type_index, Vec<libc::c_char>) >>, ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_  ; let args =  args.as_ptr() as *const (std_type_index, Vec<libc::c_char>)  ; return __cpp2rust_new_node_2 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_77_struct_std___cpp2rust_mapped_class_std_type_index ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<std_type_index >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_  ; let args_0 =  args_0.as_ptr() as *mut std___cpp2rust_mapped  ; let args_1 =  args_1.as_ptr() as *mut std_type_index  ; return __cpp2rust_new_node_3 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_77_struct_std_pair_const_class_std_type_index__class_std_basic_string_char____ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<(std_type_index, Vec<libc::c_char>) >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_  ; let args =  args.as_ptr() as *mut (std_type_index, Vec<libc::c_char>)  ; return __cpp2rust_new_node_7 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_77_struct_std_pair_const_class_std_type_index__class_std_basic_string_char___ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(std_type_index, Vec<libc::c_char>) >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_  ; let args =  args.as_ptr() as *mut (std_type_index, Vec<libc::c_char>)  ; return __cpp2rust_new_node_8 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __insert_all_80_const_struct_std_pair_const_class_std_type_index__class_std_basic_string_char____ptr ( this: LvalueRef<Self> , mut first : *const (std_type_index, Vec<libc::c_char>) , mut last : *const (std_type_index, Vec<libc::c_char>) , mut buckets : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_  ; { } ( { let __object = this ; let _count: usize  = std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__next_bucket_count ( LvalueRef::bind(this ) , buckets , ) ; std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__reset ( LvalueRef::bind(__object) , _count , ) } ) ;
'loop_: while   ( first ) != ( last )   { { let mut __v: (std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_, bool)  = ZeroInitialization::zero_init(); std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::insert_41 ( LvalueRef::bind(this ) , &raw mut __v , LvalueRef ::bind ( & ( * first ) ) , ) ;
} ;
first .prefix_inc() ;
} } unsafe fn __find_91_class_std_type_index ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_type_index >>, mut code : usize , ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_  ; let key =  key.as_ptr() as *const std_type_index  ; let mut bucket : usize = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
;
;
if (   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   ).is_null() { return std::ptr::null_mut() ;
} let mut link : *mut std___cpp2rust_hash_link = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && (   ( std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__bucket ( LvalueRef::bind(this ) , ( link ) .cast_const() , ) ) == ( bucket )   ) { let mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___ =  derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___   ;
;
;
if (   ( ( * node ) . code ) == ( code )   ) && ( std_equal_to_std_type_index_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . equal_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const std_type_index   ) , ) ) { return node ;
} link = ( * link ) . next ;
} return std::ptr::null_mut() ;
} }
impl Destructible for std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_  ; std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__destroy ( LvalueRef::bind(this ) , ) ;
{ let __p = ( * this ) . buckets_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std___cpp2rust_hash_link >()))) } } ;
{ let __p = ( * this ) . head_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_  ; if   ( ( this ) .cast_const() ) != (   other   )   { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__destroy ( LvalueRef::bind(this ) , ) ;
_ = ( &raw const ( * this ) . hash_ , ( * other ) . hash_ ) ;
_ = ( &raw const ( * this ) . equal_ , ( * other ) . equal_ ) ;
  { let _allocator: *mut CxxAllocator<(std_type_index, Vec<libc::c_char>)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(std_type_index, Vec<libc::c_char>)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_20 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_  ; if   ( this ) != (   other   )   { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::clear ( LvalueRef::bind(this ) , ) ;
if   { let _a: *const CxxAllocator<(std_type_index, Vec<libc::c_char>)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(std_type_index, Vec<libc::c_char>)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_16 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   {   { let _allocator: *mut CxxAllocator<(std_type_index, Vec<libc::c_char>)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(std_type_index, Vec<libc::c_char>)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_18 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} else { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} } return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
static mut small_31: std::cell::LazyCell<[u32; 14]> = std::cell::LazyCell::new(|| unsafe {
    [
        1_u32, 2_u32, 2_u32, 3_u32, 5_u32, 5_u32, 7_u32, 7_u32, 11_u32, 11_u32, 11_u32, 11_u32,
        13_u32, 13_u32,
    ]
});
static mut primes_32: std::cell::LazyCell<[u32; 239]> = std::cell::LazyCell::new(|| unsafe {
    [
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
    ]
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_unordered_map_std_type_index__std_basic_string_char___std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char____ { pub __base : std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_ , }
impl std_unordered_map_std_type_index__std_basic_string_char___std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char____ { pub unsafe fn operator_index_4 ( this: LvalueRef<Self> , key: RvalueRef<std_type_index >, ) -> LvalueRef<Vec<libc::c_char> > { let this =  this.as_ptr() as *mut std_unordered_map_std_type_index__std_basic_string_char___std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char____  ; let key =  key.as_ptr() as *mut std_type_index  ; let mut code : usize = std_hash_std_type_index_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . __base . hash_ ) , LvalueRef ::bind ( key ) , ) ;
;
;
let mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___ = std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__find_91_class_std_type_index ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , code , ) ;
;
;
if ( node ).is_null() { { temporary!(__tmp_6: std___cpp2rust_mapped = ZeroInitialization::zero_init());node =   { temporary!(__tmp_6 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__new_77_struct_std___cpp2rust_mapped_class_std_type_index ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_6 ) , RvalueRef ::bind ( key ) , ) }   } ;
std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , node , code , std::ptr::null_mut() , ) ;
} return LvalueRef ::bind ( & mut (( * node ) . value ).1 ) ;
} pub unsafe fn at_5 ( this: LvalueRef<Self> , key: LvalueRef<Const<std_type_index >>, ) -> LvalueRef<Vec<libc::c_char> > { let this =  this.as_ptr() as *mut std_unordered_map_std_type_index__std_basic_string_char___std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char____  ; let key =  key.as_ptr() as *const std_type_index  ; let mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___ =   { let __object = &raw const ( * this ) . __base ; let _key: *const std_type_index  = key ; let _code: usize  = std_hash_std_type_index_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . __base . hash_ ) , LvalueRef ::bind ( key ) , ) ; std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__find_91_class_std_type_index ( LvalueRef::bind(__object) , LvalueRef ::bind ( _key ) , _code , ) }   ;
;
;
if ( node ).is_null() { throwing___throw_out_of_range_35 ( c"unordered_map::at" .as_ptr() , ) ;
} return LvalueRef ::bind ( & mut (( * node ) . value ).1 ) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_unordered_map_std_type_index__std_basic_string_char___std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char____ >>, ) { let _a0 =  _a0.as_ptr() as *const std_unordered_map_std_type_index__std_basic_string_char___std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char____  ; std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::constructor_13(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_unordered_map_std_type_index__std_basic_string_char___std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char____ >, ) { let _a0 =  _a0.as_ptr() as *mut std_unordered_map_std_type_index__std_basic_string_char___std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char____  ; std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::constructor_15(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn constructor_13(this: *mut Self, __a0: ParameterObject<CxxInitializerList<(std_type_index, Vec<libc::c_char>)> >, mut __a1: usize , __a2: LvalueRef<Const<std_hash_std_type_index_ >>, __a3: LvalueRef<Const<std_equal_to_std_type_index_ >>, __a4: LvalueRef<Const<CxxAllocator<(std_type_index, Vec<libc::c_char>)> >>, ) { let __a0 =  __a0.as_ptr() as *mut CxxInitializerList<(std_type_index, Vec<libc::c_char>)>  ; let __a2 =  __a2.as_ptr() as *const std_hash_std_type_index_  ; let __a3 =  __a3.as_ptr() as *const std_equal_to_std_type_index_  ; let __a4 =  __a4.as_ptr() as *const CxxAllocator<(std_type_index, Vec<libc::c_char>)>  ; std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::constructor_9(&raw mut (*this).__base, ParameterObject::bind(__a0) , __a1 , LvalueRef::bind(__a2 ), LvalueRef::bind(__a3 ), LvalueRef::bind(__a4 )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct B {
    pub __vptr: VPtr<B_VTable>,
}
pub struct B_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut B, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut B),
    pub __destroy: unsafe fn(*mut B),
}
impl B {
    const __VTABLE_0: B_VTable = B_VTable {
        __type: TypeInfo::of::<B>(c"1B"),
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
impl B {
    unsafe fn delete_virtual(__p: *mut B) {
        let __p = __p as *mut B;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl B {
    unsafe fn destroy_virtual(this: LvalueRef<B>) {
        let __p = this.as_ptr() as *mut B;
        let __p = __p as *mut B;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl B {
    pub unsafe fn self_(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const B;
        return std_type_info::name(LvalueRef::bind(
            &raw const (*((type_info_of_1({
                let __p: *const B = this;
                if __p.is_null() {
                    std::ptr::null()
                } else {
                    let __p = __p as *mut B;
                    (*__p).__vptr.get().__type.name_unsafe()
                }
            }))
            .as_ptr() as *const std_type_info)),
        ));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<B>>) {
        let _a0 = _a0.as_ptr() as *const B;
        (&raw mut (*this).__vptr).write(VPtr::new(&B::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&B::__VTABLE_0));
    }
}
impl Destructible for B {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut B;
        (&raw mut (*this).__vptr).write(VPtr::new(&B::__VTABLE_0));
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
pub struct D {
    pub __base: B,
}
impl D {
    const __VTABLE_0: B_VTable = B_VTable {
        __type: TypeInfo::of::<D>(c"1D"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, D, __base) as *mut D;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<D>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, D, __base) as *mut D;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, D, __base) as *mut D;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl D {
    unsafe fn delete_virtual(__p: *mut D) {
        let __p = base_ptr!(__p, __base) as *mut B;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl D {
    unsafe fn destroy_virtual(this: LvalueRef<D>) {
        let __p = this.as_ptr() as *mut D;
        let __p = base_ptr!(__p, __base) as *mut B;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl D {
    pub unsafe fn constructor_1(this: *mut Self) {
        B::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&D::__VTABLE_0));
        libc::printf(
            c"ctor %s\n".as_ptr() as *const libc::c_char,
            B::self_(LvalueRef::bind(&raw const (*this).__base)),
        );
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<D>>) {
        let _a0 = _a0.as_ptr() as *const D;
        B::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&D::__VTABLE_0));
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<D>) {
        let _a0 = _a0.as_ptr() as *mut D;
        B::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&D::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Other {
    pub __vptr: VPtr<Other_VTable>,
    pub x: i32,
}
pub struct Other_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut Other, ::std::any::TypeId) -> *mut (),
    pub f: unsafe fn(LvalueRef<Other>),
}
impl Other {
    const __VTABLE_0: Other_VTable = Other_VTable {
        __type: TypeInfo::of::<Other>(c"5Other"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        f: |__this| unsafe { Other::f(LvalueRef::bind(__this.as_ptr() as *mut Other)) },
    };
    pub unsafe fn f_virtual(this: LvalueRef<Other>) {
        let __f = (*(this.as_ptr() as *mut Other)).__vptr.get().f;
        __f(this)
    }
}
impl Other {
    pub unsafe fn f(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Other;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&Other::__VTABLE_0));
        (&raw mut (*this).x).write(0);
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Other>>) {
        let _a0 = _a0.as_ptr() as *const Other;
        (&raw mut (*this).__vptr).write(VPtr::new(&Other::__VTABLE_0));
        (&raw mut (*this).x).write((*_a0).x);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Other>) {
        let _a0 = _a0.as_ptr() as *mut Other;
        (&raw mut (*this).__vptr).write(VPtr::new(&Other::__VTABLE_0));
        (&raw mut (*this).x).write((*_a0).x);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct M {
    pub __base: Other,
    pub __base_1: D,
}
impl M {
    const __VTABLE_0: Other_VTable = Other_VTable {
        __type: TypeInfo::of::<M>(c"1M"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, M, __base) as *mut M;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<M>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<D>() {
                return (base_ptr!(__p, __base_1) as *mut D).cast();
            }
            if __type == ::std::any::TypeId::of::<B>() {
                return (base_ptr!(__p, __base_1.__base) as *mut B).cast();
            }
            ::core::ptr::null_mut()
        },
        f: |__this| unsafe { Other::f(LvalueRef::bind(__this.as_ptr() as *mut Other)) },
    };
    const __VTABLE_1: B_VTable = B_VTable {
        __type: TypeInfo::of::<M>(c"1M"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, M, __base_1.__base) as *mut M;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<M>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Other>() {
                return (base_ptr!(__p, __base) as *mut Other).cast();
            }
            if __type == ::std::any::TypeId::of::<D>() {
                return (base_ptr!(__p, __base_1) as *mut D).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, M, __base_1.__base) as *mut M;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, M, __base_1.__base) as *mut M;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl M {
    unsafe fn delete_virtual(__p: *mut M) {
        let __p = base_ptr!(__p, __base_1.__base) as *mut B;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl M {
    unsafe fn destroy_virtual(this: LvalueRef<M>) {
        let __p = this.as_ptr() as *mut M;
        let __p = base_ptr!(__p, __base_1.__base) as *mut B;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl M {
    pub unsafe fn constructor_1(this: *mut Self) {
        Other::constructor_1(&raw mut (*this).__base);
        D::constructor_1(&raw mut (*this).__base_1);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base_1));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&M::__VTABLE_0));
        (&raw mut (*this).__base_1.__base.__vptr).write(VPtr::new(&M::__VTABLE_1));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<M>>) {
        let _a0 = _a0.as_ptr() as *const M;
        Other::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        D::constructor_3(&raw mut (*this).__base_1, LvalueRef::bind(&(*_a0).__base_1));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base_1));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&M::__VTABLE_0));
        (&raw mut (*this).__base_1.__base.__vptr).write(VPtr::new(&M::__VTABLE_1));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<M>) {
        let _a0 = _a0.as_ptr() as *mut M;
        Other::constructor_3(&raw mut (*this).__base, RvalueRef::bind(&mut (*_a0).__base));
        D::constructor_4(
            &raw mut (*this).__base_1,
            RvalueRef::bind(&mut (*_a0).__base_1),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base_1));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&M::__VTABLE_0));
        (&raw mut (*this).__base_1.__base.__vptr).write(VPtr::new(&M::__VTABLE_1));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Box_ns_E_ {
    __empty: EmptyObject,
}
pub type ns_E = i32;
pub const ns_E_A: ns_E = 0;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct ns_S {
    __empty: EmptyObject,
}
pub unsafe fn name_of_36() -> *const libc::c_char {
    return std_type_info::name(LvalueRef::bind(
        &raw const (*((type_info_of_1(c"3BoxIN2ns1EEE".as_ptr())).as_ptr()
            as *const std_type_info)),
    ));
}
pub unsafe fn name_of_37() -> *const libc::c_char {
    return std_type_info::name(LvalueRef::bind(
        &raw const (*((type_info_of_1(c"PFicN2ns1SEE".as_ptr())).as_ptr() as *const std_type_info)),
    ));
}
pub unsafe fn name_of_38() -> *const libc::c_char {
    return std_type_info::name(LvalueRef::bind(
        &raw const (*((type_info_of_1(c"A3_i".as_ptr())).as_ptr() as *const std_type_info)),
    ));
}
pub unsafe fn name_of_39() -> *const libc::c_char {
    return std_type_info::name(LvalueRef::bind(
        &raw const (*((type_info_of_1(c"St6vectorIiSaIiEE".as_ptr())).as_ptr()
            as *const std_type_info)),
    ));
}
pub static mut calls_40: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn get_41(b: LvalueRef<B>) -> LvalueRef<B> {
    let b = b.as_ptr() as *mut B;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut calls_40)).prefix_inc();
    return LvalueRef::bind(b);
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(d, D::constructor_1());
    let b: *mut B = &mut d.__base;
    object!(m, M::constructor_1());
    let mut pm: *mut B = &mut m.__base_1.__base as *mut B;
    object!(cd, D::constructor_1());
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        ({
            let __object = &raw const (*((type_info_of_1({
                let __p: *const B = b;
                if __p.is_null() {
                    std::ptr::null()
                } else {
                    let __p = __p as *mut B;
                    (*__p).__vptr.get().__type.name_unsafe()
                }
            }))
            .as_ptr() as *const std_type_info));
            let _other: *const std_type_info =
                (type_info_of_1(c"1D".as_ptr())).as_ptr() as *const std_type_info;
            std_type_info::operator_eq(LvalueRef::bind(__object), LvalueRef::bind(_other))
        }) as i32,
        ({
            let __object =
                &raw const (*((type_info_of_1(c"i".as_ptr())).as_ptr() as *const std_type_info));
            let _other: *const std_type_info =
                (type_info_of_1(c"l".as_ptr())).as_ptr() as *const std_type_info;
            std_type_info::operator_eq(LvalueRef::bind(__object), LvalueRef::bind(_other))
        }) as i32,
    );
    libc::printf(
        c"%s %s %s %s\n".as_ptr() as *const libc::c_char,
        std_type_info::name(LvalueRef::bind(
            &raw const (*((type_info_of_1({
                let __p: *const B = pm;
                if __p.is_null() {
                    std::ptr::null()
                } else {
                    let __p = __p as *mut B;
                    (*__p).__vptr.get().__type.name_unsafe()
                }
            }))
            .as_ptr() as *const std_type_info)),
        )),
        std_type_info::name(LvalueRef::bind(
            &raw const (*((type_info_of_1(c"P1B".as_ptr())).as_ptr() as *const std_type_info)),
        )),
        std_type_info::name(LvalueRef::bind(
            &raw const (*((type_info_of_1(c"i".as_ptr())).as_ptr() as *const std_type_info)),
        )),
        std_type_info::name(LvalueRef::bind(
            &raw const (*((type_info_of_1({
                let __p: *const D = &cd;
                if __p.is_null() {
                    std::ptr::null()
                } else {
                    let __p = base_ptr!(__p, __base) as *mut B;
                    (*__p).__vptr.get().__type.name_unsafe()
                }
            }))
            .as_ptr() as *const std_type_info)),
        )),
    );
    libc::printf(
        c"%s %s %s\n".as_ptr() as *const libc::c_char,
        name_of_36(),
        name_of_37(),
        name_of_38(),
    );
    libc::printf(
        c"%s %s\n".as_ptr() as *const libc::c_char,
        std_type_info::name(LvalueRef::bind(
            &raw const (*((type_info_of_1(
                c"NSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE".as_ptr(),
            ))
            .as_ptr() as *const std_type_info)),
        )),
        name_of_39(),
    );
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (((type_info_of_1(c"i".as_ptr())).as_ptr() as *const std_type_info)
            == ((type_info_of_1(c"i".as_ptr())).as_ptr() as *const std_type_info)) as i32,
    );
    type_info_of_1({
        let __p: *const B = (get_41(LvalueRef::bind(b))).as_ptr() as *mut B;
        if __p.is_null() {
            std::ptr::null()
        } else {
            let __p = __p as *mut B;
            (*__p).__vptr.get().__type.name_unsafe()
        }
    });
    std_type_info::name(LvalueRef::bind(
        &raw const (*((type_info_of_1({
            let __p: *const B = (get_41(LvalueRef::bind(b))).as_ptr() as *mut B;
            if __p.is_null() {
                std::ptr::null()
            } else {
                let __p = __p as *mut B;
                (*__p).__vptr.get().__type.name_unsafe()
            }
        }))
        .as_ptr() as *const std_type_info)),
    ));
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        *std::cell::LazyCell::force_mut(&mut *&raw mut calls_40),
    );
    std_type_info::name(LvalueRef::bind(
        &raw const (*((type_info_of_1(c"i".as_ptr())).as_ptr() as *const std_type_info)),
    ));
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        *std::cell::LazyCell::force_mut(&mut *&raw mut calls_40),
    );
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        ({
            let __object =
                &raw const (*((type_info_of_1(c"i".as_ptr())).as_ptr() as *const std_type_info));
            let _other: *const std_type_info =
                (type_info_of_1(c"c".as_ptr())).as_ptr() as *const std_type_info;
            std_type_info::operator_ne(LvalueRef::bind(__object), LvalueRef::bind(_other))
        }) as i32,
        ({
            let __object =
                &raw const (*((type_info_of_1(c"i".as_ptr())).as_ptr() as *const std_type_info));
            let _other: *const std_type_info =
                (type_info_of_1(c"i".as_ptr())).as_ptr() as *const std_type_info;
            std_type_info::before(LvalueRef::bind(__object), LvalueRef::bind(_other))
        }) as i32,
    );
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        ((std_type_info::hash_code(LvalueRef::bind(
            &raw const (*((type_info_of_1(c"i".as_ptr())).as_ptr() as *const std_type_info)),
        ))) == (std_type_info::hash_code(LvalueRef::bind(
            &raw const (*((type_info_of_1(c"i".as_ptr())).as_ptr() as *const std_type_info)),
        )))) as i32,
    );
    object!(names,  std_unordered_map_std_type_index__std_basic_string_char___std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char____  , |names| { temporary!(__tmp_8: [ (std_type_index, Vec<libc::c_char>) ; 2] = ZeroInitialization::zero_init());temporary!(__tmp_7: CxxInitializerList<(std_type_index, Vec<libc::c_char>)> = ZeroInitialization::zero_init());temporary!(__tmp_9: std_hash_std_type_index_ = ZeroInitialization::zero_init());temporary!(__tmp_10: std_equal_to_std_type_index_ = ZeroInitialization::zero_init());temporary!(__tmp_11: CxxAllocator<(std_type_index, Vec<libc::c_char>)> = ZeroInitialization::zero_init());std_unordered_map_std_type_index__std_basic_string_char___std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char____::constructor_13(names, ParameterObject::bind(temporary!(__tmp_7 = CxxInitializerList::new(  temporary!(__tmp_8, { let mut _elements = ::libcc2rs::ElementsGuard::new({ let __first = &raw mut (*&raw mut __tmp_8)[0]; move |__i| { Destructible::destroy(ReferenceBinding::bind_lvalue(__first.add(__i))); } }); pair_construct_42 ( &raw mut (*&raw mut __tmp_8)[0] , LvalueRef ::bind (  (type_info_of_1 ( c"i" .as_ptr() , ) ).as_ptr() as *const std_type_info   ) , & std::mem::transmute(*b"int\0") , ) ;
_elements.constructed(); pair_construct_43 ( &raw mut (*&raw mut __tmp_8)[1] , LvalueRef ::bind (  (type_info_of_1 ( c"1D" .as_ptr() , ) ).as_ptr() as *const std_type_info   ) , & std::mem::transmute(*b"D\0") , ) ;
_elements.constructed(); } )  as *const (std_type_index, Vec<libc::c_char>)   , 2) )) , 0_usize , LvalueRef::bind(temporary!(__tmp_9 = <std_hash_std_type_index_ >::default() ) ), LvalueRef::bind(temporary!(__tmp_10 = <std_equal_to_std_type_index_ >::default() ) ), LvalueRef::bind(temporary!(__tmp_11 = CxxAllocator::zero_init() ) ))  });
    {
        temporary!(__tmp_13: std_type_index = ZeroInitialization::zero_init());
        match ( ((  { let __object = &raw mut names ; temporary!(__tmp_13, std_type_index::constructor_1(&raw mut __tmp_13, LvalueRef::bind( (type_info_of_1 ( c"d" .as_ptr() , ) ).as_ptr() as *const std_type_info   )) ); std_unordered_map_std_type_index__std_basic_string_char___std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char____ :: operator_index_4 ( LvalueRef::bind(__object) , RvalueRef ::bind ( & mut __tmp_13 ) , ) }   ).as_ptr() as *mut Vec<libc::c_char> )  as *mut Vec<libc::c_char>  ,) { (__tmp_12,) => { {let mut __s = ::std::slice::from_raw_parts( c"double" .as_ptr()  , libc::strlen( c"double" .as_ptr()  )).to_vec(); __s.push(0); (  * __tmp_12   ) = __s;} } }
    };
    {
        temporary!(__tmp_14: std_type_index = ZeroInitialization::zero_init());
        temporary!(__tmp_15: std_type_index = ZeroInitialization::zero_init());
        libc:: printf ( c"%s %s %zu\n" .as_ptr() as *const libc::c_char ,   (  * ((  { let __object = &raw mut names ; temporary!(__tmp_14, std_type_index::constructor_1(&raw mut __tmp_14, LvalueRef::bind( (type_info_of_1 ( { let __p: *const B  = b ; if __p.is_null() { std::ptr::null() } else { let __p =  __p as *mut B  ; (*__p).__vptr.get().__type.name_unsafe() } } , ) ).as_ptr() as *const std_type_info   )) ); std_unordered_map_std_type_index__std_basic_string_char___std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char____ :: operator_index_4 ( LvalueRef::bind(__object) , RvalueRef ::bind ( & mut __tmp_14 ) , ) }   ).as_ptr() as *mut Vec<libc::c_char> )   ).as_ptr()   ,   (  * ((  { let __object = &raw mut names ; temporary!(__tmp_15, std_type_index::constructor_1(&raw mut __tmp_15, LvalueRef::bind( (type_info_of_1 ( c"d" .as_ptr() , ) ).as_ptr() as *const std_type_info   )) ); std_unordered_map_std_type_index__std_basic_string_char___std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char____::at_5 ( LvalueRef::bind(__object) , LvalueRef ::bind ( & mut __tmp_15 ) , ) }   ).as_ptr() as *mut Vec<libc::c_char> )   ).as_ptr()   ,   std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::size ( LvalueRef::bind(&raw const names . __base ) , )   , )
    };
    object!(order, std_map_std_type_index__int__std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int___::constructor_1());
    {
        temporary!(__tmp_16: std_type_index = ZeroInitialization::zero_init());
        ( * ((  { let __object = &raw mut order ; temporary!(__tmp_16, std_type_index::constructor_1(&raw mut __tmp_16, LvalueRef::bind( (type_info_of_1 ( c"i" .as_ptr() , ) ).as_ptr() as *const std_type_info   )) ); std_map_std_type_index__int__std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int___ :: operator_index_5 ( LvalueRef::bind(__object) , RvalueRef ::bind ( & mut __tmp_16 ) , ) }   ).as_ptr() as *mut i32 ) ) = 1
    };
    {
        temporary!(__tmp_17: std_type_index = ZeroInitialization::zero_init());
        ( * ((  { let __object = &raw mut order ; temporary!(__tmp_17, std_type_index::constructor_1(&raw mut __tmp_17, LvalueRef::bind( (type_info_of_1 ( c"i" .as_ptr() , ) ).as_ptr() as *const std_type_info   )) ); std_map_std_type_index__int__std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int___ :: operator_index_5 ( LvalueRef::bind(__object) , RvalueRef ::bind ( & mut __tmp_17 ) , ) }   ).as_ptr() as *mut i32 ) ) .postfix_inc()
    };
    {
        temporary!(__tmp_18: std_type_index = ZeroInitialization::zero_init());
        ( * ((  { let __object = &raw mut order ; temporary!(__tmp_18, std_type_index::constructor_1(&raw mut __tmp_18, LvalueRef::bind( (type_info_of_1 ( c"c" .as_ptr() , ) ).as_ptr() as *const std_type_info   )) ); std_map_std_type_index__int__std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int___ :: operator_index_5 ( LvalueRef::bind(__object) , RvalueRef ::bind ( & mut __tmp_18 ) , ) }   ).as_ptr() as *mut i32 ) ) = 5
    };
    {
        temporary!(__tmp_19: std_type_index = ZeroInitialization::zero_init());
        libc:: printf ( c"%zu %d\n" .as_ptr() as *const libc::c_char ,   std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::size ( LvalueRef::bind(&raw const order . __base ) , )   ,     * ((  { let __object = &raw mut order ; temporary!(__tmp_19, std_type_index::constructor_1(&raw mut __tmp_19, LvalueRef::bind( (type_info_of_1 ( c"i" .as_ptr() , ) ).as_ptr() as *const std_type_info   )) ); std_map_std_type_index__int__std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int___ :: operator_index_5 ( LvalueRef::bind(__object) , RvalueRef ::bind ( & mut __tmp_19 ) , ) }   ).as_ptr() as *mut i32 )     , )
    };
    object!(a, std_any, |a| {
        temporary!(__tmp_20: f64 = ZeroInitialization::zero_init());
        std_any::constructor_4_1(a, RvalueRef::bind(temporary!(__tmp_20 = 3.5_f64)))
    });
    libc::printf(
        c"%s %d\n".as_ptr() as *const libc::c_char,
        std_type_info::name(LvalueRef::bind(
            &raw const (*((std_any::type_(LvalueRef::bind(&raw const a))).as_ptr()
                as *const std_type_info)),
        )),
        std_type_info::operator_eq(
            LvalueRef::bind(
                &raw const (*((std_any::type_(LvalueRef::bind(&raw const a))).as_ptr()
                    as *const std_type_info)),
            ),
            LvalueRef::bind((type_info_of_1(c"d".as_ptr())).as_ptr() as *const std_type_info),
        ) as i32,
    );
    std_any::reset(LvalueRef::bind(&raw mut a));
    libc::printf(
        c"%s\n".as_ptr() as *const libc::c_char,
        std_type_info::name(LvalueRef::bind(
            &raw const (*((std_any::type_(LvalueRef::bind(&raw const a))).as_ptr()
                as *const std_type_info)),
        )),
    );
    let mut null: *mut B = std::ptr::null_mut();
    match ::libcc2rs::catch::<()>(&["St10bad_typeid"], || unsafe {
        libc::printf(
            c"%s\n".as_ptr() as *const libc::c_char,
            std_type_info::name(LvalueRef::bind(
                &raw const (*((type_info_of_1({
                    let __p: *const B = null;
                    if __p.is_null() {
                        std::ptr::null()
                    } else {
                        let __p = __p as *mut B;
                        (*__p).__vptr.get().__type.name_unsafe()
                    }
                }))
                .as_ptr() as *const std_type_info)),
            )),
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_bad_typeid>("St10bad_typeid") {
                let e: *const std_bad_typeid = __thrown;
                libc::printf(
                    c"%s\n".as_ptr() as *const libc::c_char,
                    std_bad_typeid::what_virtual(LvalueRef::bind(&raw const (*e))),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    object!(up, std_unique_ptr_B__std_default_delete_B__, |up| {
        temporary!(__tmp_21: std_unique_ptr_M__std_default_delete_M__ = ZeroInitialization::zero_init());
        std_unique_ptr_B__std_default_delete_B__::constructor_7_1(
            up,
            RvalueRef::bind(temporary!(__tmp_21, make_unique_28(&raw mut __tmp_21,))),
        )
    });
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        ({
            let __object = &raw const (*((type_info_of_1({
                let __p: *const B = (std_unique_ptr_B__std_default_delete_B__::operator_deref(
                    LvalueRef::bind(&raw const up),
                ))
                .as_ptr() as *mut B;
                if __p.is_null() {
                    std::ptr::null()
                } else {
                    let __p = __p as *mut B;
                    (*__p).__vptr.get().__type.name_unsafe()
                }
            }))
            .as_ptr() as *const std_type_info));
            let _other: *const std_type_info =
                (type_info_of_1(c"1M".as_ptr())).as_ptr() as *const std_type_info;
            std_type_info::operator_eq(LvalueRef::bind(__object), LvalueRef::bind(_other))
        }) as i32,
    );
    0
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
pub struct std_out_of_range {
    pub __base: std_logic_error,
}
impl std_out_of_range {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_out_of_range>(c"St12out_of_range"),
        __cast: |__this, __type| unsafe {
            let __p =
                derived_ptr!(__this, std_out_of_range, __base.__base) as *mut std_out_of_range;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_out_of_range>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_logic_error>() {
                return (base_ptr!(__p, __base) as *mut std_logic_error).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p =
                derived_ptr!(__this, std_out_of_range, __base.__base) as *mut std_out_of_range;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p =
                derived_ptr!(__this, std_out_of_range, __base.__base) as *mut std_out_of_range;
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
impl std_out_of_range {
    unsafe fn delete_virtual(__p: *mut std_out_of_range) {
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_out_of_range {
    unsafe fn destroy_virtual(this: LvalueRef<std_out_of_range>) {
        let __p = this.as_ptr() as *mut std_out_of_range;
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_out_of_range {
    pub unsafe fn constructor_1(this: *mut Self, what: LvalueRef<Const<Vec<libc::c_char>>>) {
        let what = what.as_ptr() as *const Vec<libc::c_char>;
        std_logic_error::constructor_1(&raw mut (*this).__base, LvalueRef::bind(what));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_out_of_range::__VTABLE_0));
    }
    pub unsafe fn constructor_2(this: *mut Self, mut what: *const libc::c_char) {
        std_logic_error::constructor_2(&raw mut (*this).__base, what);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_out_of_range::__VTABLE_0));
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std_out_of_range>>) {
        let _a0 = _a0.as_ptr() as *const std_out_of_range;
        std_logic_error::constructor_3(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_out_of_range::__VTABLE_0));
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_out_of_range>) {
        let _a0 = _a0.as_ptr() as *mut std_out_of_range;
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
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_out_of_range::__VTABLE_0));
    }
}
pub unsafe fn allocator_max_size_44(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub unsafe fn allocator_destroy_45(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
}
pub unsafe fn throwing_allocator_allocate_46(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut i32 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<i32>;
    if (n)
        > ((9223372036854775807_usize as u64).wrapping_div(::std::mem::size_of::<i32>() as u64)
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
        > ((((1_usize) << (47)) as u64).wrapping_div(::std::mem::size_of::<i32>() as u64) as usize)
    {
        throwing___throw_bad_alloc_47();
    }
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn type_info_of_1(mut name: *const libc::c_char) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        throwing___throw_bad_typeid_50();
    }
    {
        let mut node: *mut Node_48 = *std::cell::LazyCell::force_mut(&mut *&raw mut first_49);
        'loop_: while !((node).is_null()) {
            'for_body: {
                if (libc::strcmp(
                    std_type_info::name(LvalueRef::bind(&raw const (*node).info)),
                    name,
                )) == (0)
                {
                    return LvalueRef::bind(&(*node).info);
                }
            }
            node = (*node).next;
        }
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut first_49)) = {
        let __p: *mut Node_48 = Box::leak(Box::new(<Node_48>::zero_init()));
        {
            std_type_info::constructor_1(&raw mut (*__p).info, name);
            (&raw mut (*__p).next).write(*std::cell::LazyCell::force_mut(&mut *&raw mut first_49));
        };
        __p
    };
    return LvalueRef::bind(&(*(*std::cell::LazyCell::force_mut(&mut *&raw mut first_49))).info);
}
pub unsafe fn throwing___throw_out_of_range_35(mut what: *const libc::c_char) {
    ::libcc2rs::throw_unsafe(
        {
            let __p: *mut std_out_of_range = Box::leak(Box::new(<std_out_of_range>::zero_init()));
            std_out_of_range::constructor_2(__p, what);
            __p
        },
        "std::out_of_range",
        [
            ("St12out_of_range", |__p| Box::new(__p)),
            ("St11logic_error", |__p| {
                Box::new(base_ptr!(__p, __base) as *mut std_logic_error)
            }),
            ("St9exception", |__p| {
                Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
            }),
        ],
    );
}
pub unsafe fn throwing___throw_bad_alloc_47() {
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
pub unsafe fn throwing___throw_bad_array_new_length_51() {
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
pub unsafe fn checked_array_size_34(mut n: usize) -> usize {
    if (n)
        > (((-1_i32 as usize) as u64)
            .wrapping_div(::std::mem::size_of::<*mut std___cpp2rust_hash_link>() as u64)
            as usize)
    {
        throwing___throw_bad_array_new_length_51();
    }
    if (((n as u64).wrapping_mul(::std::mem::size_of::<*mut std___cpp2rust_hash_link>() as u64))
        >> (47))
        != (0_u64)
    {
        throwing___throw_bad_alloc_47();
    }
    return n;
}
pub unsafe fn throwing___throw_bad_typeid_50() {
    ::libcc2rs::throw_unsafe(
        {
            let __p: *mut std_bad_typeid = Box::leak(Box::new(<std_bad_typeid>::zero_init()));
            std_bad_typeid::constructor_1(__p);
            __p
        },
        "std::bad_typeid",
        [
            ("St10bad_typeid", |__p| Box::new(__p)),
            ("St9exception", |__p| {
                Box::new(base_ptr!(__p, __base) as *mut std_exception)
            }),
        ],
    );
}
pub unsafe fn pair_construct_42(
    __return: *mut (std_type_index, Vec<libc::c_char>),
    first: LvalueRef<Const<std_type_info>>,
    second: *const [libc::c_char; 4],
) {
    let first = first.as_ptr() as *const std_type_info;
    {
        std_type_index::constructor_1(&raw mut (*__return).0, LvalueRef::bind(first));
        (&raw mut (*__return).1).write({
            let mut __tmp_22 = { (*second).as_ptr() };
            std::slice::from_raw_parts(
                __tmp_22,
                (0..).take_while(|&i| *(__tmp_22).add(i) != 0).count() + 1,
            )
            .to_vec()
        });
    };
    return;
}
pub unsafe fn pair_construct_43(
    __return: *mut (std_type_index, Vec<libc::c_char>),
    first: LvalueRef<Const<std_type_info>>,
    second: *const [libc::c_char; 2],
) {
    let first = first.as_ptr() as *const std_type_info;
    {
        std_type_index::constructor_1(&raw mut (*__return).0, LvalueRef::bind(first));
        (&raw mut (*__return).1).write({
            let mut __tmp_23 = { (*second).as_ptr() };
            std::slice::from_raw_parts(
                __tmp_23,
                (0..).take_while(|&i| *(__tmp_23).add(i) != 0).count() + 1,
            )
            .to_vec()
        });
    };
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Node_48 {
    pub info: std_type_info,
    pub next: *mut Node_48,
}
static mut first_49: std::cell::LazyCell<*mut Node_48> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
impl Swappable
    for std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_
{
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_
{
    type IndirectionResult = LvalueRef<(std_type_index, Vec<libc::c_char>)>;
    unsafe fn indirection(
        a: LvalueRef<Const<Self>>,
    ) -> LvalueRef<(std_type_index, Vec<libc::c_char>)> {
        let a = a.as_ptr() as *const Self;
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut (std_type_index, Vec<libc::c_char>))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_ptr() as *mut Self;
        LvalueRef::bind(
            &mut (*((Self::operator_inc_6(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_
{
    type IndirectionResult = LvalueRef<(std_type_index, i32)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(std_type_index, i32)> {
        let a = a.as_ptr() as *const Self;
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut (std_type_index, i32))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_ptr() as *mut Self;
        LvalueRef::bind(
            &mut (*((Self::operator_inc_6(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std_type_index {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_hash_std_type_index_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_equal_to_std_type_index_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_type_index {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl MoveAssignable for std_unique_ptr_B__std_default_delete_B__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_B__std_default_delete_B__::move_assign is never defined")
    }
}
impl MoveAssignable for std_unique_ptr_M__std_default_delete_M__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_M__std_default_delete_M__::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const value_0);
    std::cell::LazyCell::force(&*&raw const calls_40);
}
