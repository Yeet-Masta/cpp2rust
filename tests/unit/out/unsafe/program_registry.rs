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
pub struct std_bad_cast {
    pub __base: std_exception,
}
impl std_bad_cast {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_cast>(c"St8bad_cast"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_bad_cast, __base) as *mut std_bad_cast;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_bad_cast>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_bad_cast, __base) as *mut std_bad_cast;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_bad_cast, __base) as *mut std_bad_cast;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_bad_cast::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_bad_cast,
                __base
            ) as *const std_bad_cast))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_bad_cast>>) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std_bad_cast,
            __base
        ) as *const std_exception))
    }
}
impl std_bad_cast {
    unsafe fn delete_virtual(__p: *mut std_bad_cast) {
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_bad_cast {
    unsafe fn destroy_virtual(this: LvalueRef<std_bad_cast>) {
        let __p = this.as_ptr() as *mut std_bad_cast;
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_bad_cast {
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_bad_cast;
        return c"std::bad_cast".as_ptr();
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_bad_cast>>) {
        let _a0 = _a0.as_ptr() as *const std_bad_cast;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_cast::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std_bad_cast>) {
        let _a0 = _a0.as_ptr() as *mut std_bad_cast;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_cast::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_exception::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_cast::__VTABLE_0));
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
pub struct std_plus_void_ {
    __empty: EmptyObject,
}
impl std_plus_void_ {
    pub unsafe fn operator_call_1_double_double(
        this: LvalueRef<Const<Self>>,
        a: RvalueRef<f64>,
        b: RvalueRef<f64>,
    ) -> f64 {
        let this = this.as_ptr() as *const std_plus_void_;
        let a = a.as_ptr() as *mut f64;
        let b = b.as_ptr() as *mut f64;
        return (*a) + (*b);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_multiplies_void_ {
    __empty: EmptyObject,
}
impl std_multiplies_void_ {
    pub unsafe fn operator_call_1_double_double(
        this: LvalueRef<Const<Self>>,
        a: RvalueRef<f64>,
        b: RvalueRef<f64>,
    ) -> f64 {
        let this = this.as_ptr() as *const std_multiplies_void_;
        let a = a.as_ptr() as *mut f64;
        let b = b.as_ptr() as *mut f64;
        return (*a) * (*b);
    }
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
}pub unsafe fn __cpp2rust_new_node_0 ( allocator: LvalueRef<Const<CxxAllocator<(std_type_index, std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__)> >>, args_1: RvalueRef<std___cpp2rust_mapped >, args_2: RvalueRef<std_type_index >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____{
    let allocator = allocator.as_ptr()
        as *const CxxAllocator<(
            std_type_index,
            std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__,
        )>;
    let args_1 = args_1.as_ptr() as *mut std___cpp2rust_mapped;
    let args_2 = args_2.as_ptr() as *mut std_type_index;
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____  = Box::leak(Box::new(<std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____ >::zero_init()));
            std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____::constructor_2_1(__p,   * args_1   , RvalueRef::bind(args_2 )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_new_node_1 ( allocator: LvalueRef<Const<CxxAllocator<(std_type_index, std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__)> >>, args: RvalueRef<(std_type_index, std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__) >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____{
    let allocator = allocator.as_ptr()
        as *const CxxAllocator<(
            std_type_index,
            std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__,
        )>;
    let args = args.as_ptr()
        as *mut (
            std_type_index,
            std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__,
        );
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____  = Box::leak(Box::new(<std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____ >::zero_init()));
            std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____::constructor_1_2(__p, RvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_2(
    allocator: LvalueRef<
        Const<
            CxxAllocator<(
                std_type_index,
                std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__,
            )>,
        >,
    >,
    mut object : *mut std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____,
) {
    let allocator = allocator.as_ptr()
        as *const CxxAllocator<(
            std_type_index,
            std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__,
        )>;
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
pub unsafe fn __cpp2rust_copied_3(
    __return: *mut CxxAllocator<(
        std_type_index,
        std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__,
    )>,
    allocator: LvalueRef<
        Const<
            CxxAllocator<(
                std_type_index,
                std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__,
            )>,
        >,
    >,
) {
    let allocator = allocator.as_ptr()
        as *const CxxAllocator<(
            std_type_index,
            std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__,
        )>;
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_4(
    a: LvalueRef<
        Const<
            CxxAllocator<(
                std_type_index,
                std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__,
            )>,
        >,
    >,
    b: LvalueRef<
        Const<
            CxxAllocator<(
                std_type_index,
                std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__,
            )>,
        >,
    >,
) -> bool {
    let a = a.as_ptr()
        as *const CxxAllocator<(
            std_type_index,
            std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__,
        )>;
    let b = b.as_ptr()
        as *const CxxAllocator<(
            std_type_index,
            std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__,
        )>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_5(
    a: LvalueRef<
        Const<
            CxxAllocator<(
                std_type_index,
                std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__,
            )>,
        >,
    >,
    b: LvalueRef<
        Const<
            CxxAllocator<(
                std_type_index,
                std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__,
            )>,
        >,
    >,
) -> bool {
    let a = a.as_ptr()
        as *const CxxAllocator<(
            std_type_index,
            std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__,
        )>;
    let b = b.as_ptr()
        as *const CxxAllocator<(
            std_type_index,
            std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__,
        )>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_move_allocator_6(
    allocator: LvalueRef<
        CxxAllocator<(
            std_type_index,
            std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__,
        )>,
    >,
    other: LvalueRef<
        CxxAllocator<(
            std_type_index,
            std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__,
        )>,
    >,
) {
    let allocator = allocator.as_ptr()
        as *mut CxxAllocator<(
            std_type_index,
            std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__,
        )>;
    let other = other.as_ptr()
        as *mut CxxAllocator<(
            std_type_index,
            std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__,
        )>;
    {}
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry___
{
    __empty: EmptyObject,
}
impl std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry___ { pub unsafe fn key ( value: LvalueRef<Const<(std_type_index, std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__) >>, ) -> LvalueRef<Const<std_type_index >> { let value =  value.as_ptr() as *const (std_type_index, std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__)  ; return LvalueRef ::bind ( & (  * value   ).0 ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____ { pub __node_ : *mut std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____ , pub __allocator_ : *mut CxxAllocator<(std_type_index, std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__)> , }
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____  ; (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____  ; let mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(std_type_index, std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____ > { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____  ; object!(taken, std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____::constructor_3(RvalueRef::bind(other ))); ;
;
if   ( this ) != (   other   )   { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____  ; if ! ( ( ( * this ) . __node_ ).is_null() ) {   { let _allocator: *const CxxAllocator<(std_type_index, std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____  = ( * this ) . __node_ ; __cpp2rust_delete_2 ( LvalueRef ::bind ( _allocator ) , _object , ) }   ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______ { pub position : std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______  ; (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).node));
 } }); } pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______ { position : <std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____ >::default() , } } } }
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
impl std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____ { }
impl std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____ { pub unsafe fn constructor_1_2(this: *mut Self, args: RvalueRef<(std_type_index, std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__) >, ) { let args =  args.as_ptr() as *mut (std_type_index, std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__)  ; (&raw mut (*this).__base).write(<std___cpp2rust_hash_link >::default() ); (&raw mut (*this).code).write(0_usize ); move_keyed_pair( &raw mut (*this).value , (args ).bind_rvalue()) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
 } }); } }
impl std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____ { pub unsafe fn constructor_2_1(this: *mut Self, mut _a0: std___cpp2rust_mapped , key: RvalueRef<std_type_index >, ) { let key =  key.as_ptr() as *mut std_type_index  ; (&raw mut (*this).__base).write(<std___cpp2rust_hash_link >::default() ); (&raw mut (*this).code).write(0_usize ); { (&raw mut (*&raw mut (*this).value).0).write(  * key   ) ;
std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__::construct(&raw mut (*&raw mut (*this).value).1) ;
} ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
 } }); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
pub struct std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____
{
    pub __base: std___cpp2rust_hash_link,
    pub code: usize,
    pub value: (
        std_type_index,
        std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__,
    ),
}
impl std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____ { pub unsafe fn constructor_6(this: *mut Self, _a0: RvalueRef<std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____  ; (&raw mut (*this).__base).write(( * _a0 ) . __base ); (&raw mut (*this).code).write(( * _a0 ) . code ); move_keyed_pair( &raw mut (*this).value , (& mut ( * _a0 ) . value ).bind_rvalue()) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
 } }); } }
pub unsafe fn __cpp2rust_next_bucket_count_7(mut n: usize) -> usize {
    if (n) < (14_usize) {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut small_8))[n] as usize;
    }
    let mut count: usize = (::std::mem::size_of::<[u32; 239]>() as usize)
        .wrapping_div(::std::mem::size_of::<u32>() as usize);
    let mut first: usize = 0_usize;
    'loop_: while (count) > (0_usize) {
        let mut half: usize = (count).wrapping_div(2_usize);
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut primes_9))[(first).wrapping_add(half)]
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut primes_9))[first] as usize
    } else {
        (n) | (1_usize)
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_
{
    pub __link_: *mut std___cpp2rust_hash_link,
}
impl std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_hash_link , ) { (&raw mut (*this).__link_).write(link ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(std_type_index, std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__) > { let this =  this.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_  ; return LvalueRef ::bind ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____ ) ) . value ) ;
} pub unsafe fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> *mut (std_type_index, std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__) { let this =  this.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_  ; return   & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____ ) ) . value as *mut (std_type_index, std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__)   ;
} pub unsafe fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ > { let this =  this.as_ptr() as *mut std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_  ; ( * this ) . __link_ = ( * ( * this ) . __link_ ) . next ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_  ; let mut old : std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ =   * this   ;
;
;
( * this ) . __link_ = ( * ( * this ) . __link_ ) . next ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ { type DifferenceType = isize ; type ValueType = (std_type_index, std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__) ; type Pointer = *mut (std_type_index, std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__) ; type Reference = LvalueRef<(std_type_index, std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__) >; type IteratorCategory = ForwardIteratorTag ; }
impl Default for std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ { fn default() -> Self { unsafe { std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ { __link_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____true_
{
    pub __link_: *mut std___cpp2rust_hash_link,
}
impl std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____true_ { }
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____true_ { type DifferenceType = isize ; type ValueType = (std_type_index, std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__) ; type Pointer = *const (std_type_index, std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__) ; type Reference = LvalueRef<Const<(std_type_index, std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__) >>; type IteratorCategory = ForwardIteratorTag ; }
pub unsafe fn operator_eq_10(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ >>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ >>,
) -> bool {
    let a =  a.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_  ;
    let b =  b.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_  ;
    return ((*a).__link_) == ((*b).__link_);
}
pub unsafe fn operator_ne_11(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ >>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ >>,
) -> bool {
    let a =  a.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_  ;
    let b =  b.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_  ;
    return ((*a).__link_) != ((*b).__link_);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_local_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ { pub __base : std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ , pub __bucket_ : usize , pub __bucket_count_ : usize , }
impl std___cpp2rust_hash_local_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ { }
impl IteratorTraits for std___cpp2rust_hash_local_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ { type DifferenceType = isize ; type ValueType = (std_type_index, std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__) ; type Pointer = *mut (std_type_index, std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__) ; type Reference = LvalueRef<(std_type_index, std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__) >; type IteratorCategory = ForwardIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_local_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____true_ { pub __base : std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____true_ , pub __bucket_ : usize , pub __bucket_count_ : usize , }
impl std___cpp2rust_hash_local_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____true_ { }
impl IteratorTraits for std___cpp2rust_hash_local_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____true_ { type DifferenceType = isize ; type ValueType = (std_type_index, std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__) ; type Pointer = *const (std_type_index, std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__) ; type Reference = LvalueRef<Const<(std_type_index, std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__) >>; type IteratorCategory = ForwardIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_
{
    head_: *mut std___cpp2rust_hash_link,
    buckets_: *mut *mut std___cpp2rust_hash_link,
    bucket_count_: usize,
    size_: usize,
    max_load_factor_: f32,
    next_resize_: usize,
    hash_: std_hash_std_type_index_,
    equal_: std_equal_to_std_type_index_,
    allocator_: CxxAllocator<(
        std_type_index,
        std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__,
    )>,
}
impl std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_ { pub unsafe fn constructor_1(this: *mut Self, mut buckets: usize , hash: LvalueRef<Const<std_hash_std_type_index_ >>, equal: LvalueRef<Const<std_equal_to_std_type_index_ >>, allocator: LvalueRef<Const<CxxAllocator<(std_type_index, std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__)> >>, ) { let hash =  hash.as_ptr() as *const std_hash_std_type_index_  ; let equal =  equal.as_ptr() as *const std_equal_to_std_type_index_  ; let allocator =  allocator.as_ptr() as *const CxxAllocator<(std_type_index, std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__)>  ; (&raw mut (*this).head_).write( Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link   ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(  * hash   ); (&raw mut (*this).equal_).write(  * equal   ); (&raw mut (*this).allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::__reset ( LvalueRef::bind(this ) , 1_usize , ) ;
  { let __object = this ; let _count: usize  = std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::__next_bucket_count ( LvalueRef::bind(this ) , buckets , ) ; std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::__reset ( LvalueRef::bind(__object) , _count , ) }   ;
} pub unsafe fn constructor_15(this: *mut Self, other: RvalueRef<std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_  ; (&raw mut (*this).head_).write(( * other ) . head_ ); (&raw mut (*this).buckets_).write(( * other ) . buckets_ ); (&raw mut (*this).bucket_count_).write(( * other ) . bucket_count_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).max_load_factor_).write(( * other ) . max_load_factor_ ); (&raw mut (*this).next_resize_).write(( * other ) . next_resize_ ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); (&raw mut (*this).allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); ( * other ) . head_ =  Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link   ;
( * other ) . buckets_ = std::ptr::null_mut() ;
( * other ) . size_ = 0_usize ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} pub unsafe fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_  ; return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_::constructor_2(&raw mut __v, ( * ( * this ) . head_ ) . next ) ;
__v } ;
} pub unsafe fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_  ; return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_::constructor_2(&raw mut __v, std::ptr::null_mut() ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_  ; std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::__destroy ( LvalueRef::bind(this ) , ) ;
  { let _count: usize  = ( * this ) . bucket_count_ ; std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::__reset ( LvalueRef::bind(this ) , _count , ) }   ;
} pub unsafe fn find_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<std_type_index >>, ) -> std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_  ; let key =  key.as_ptr() as *const std_type_index  ; return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_::constructor_2(&raw mut __v,  base_ptr!(  { let __object = ( this ) .cast_const() ; let _key: *const std_type_index  = key ; let _code: usize  = std_hash_std_type_index_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . hash_ ) , LvalueRef ::bind ( key ) , ) ; std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::__find_91_class_std_type_index ( LvalueRef::bind(__object) , LvalueRef ::bind ( _key ) , _code , ) }   , __base) as *mut std___cpp2rust_hash_link   ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____ , ) { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_  ; __cpp2rust_delete_2 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_  ; swap((& mut ( * this ) . head_ ).bind_lvalue(), (& mut ( * other ) . head_ ).bind_lvalue()) ;
swap((& mut ( * this ) . buckets_ ).bind_lvalue(), (& mut ( * other ) . buckets_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . max_load_factor_ ).bind_lvalue(), (& mut ( * other ) . max_load_factor_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . hash_ ).bind_lvalue(), (& mut ( * other ) . hash_ ).bind_lvalue()) ;
swap((& mut ( * this ) . equal_ ).bind_lvalue(), (& mut ( * other ) . equal_ ).bind_lvalue()) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_  ; if   { let _a: *const CxxAllocator<(std_type_index, std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(std_type_index, std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_4 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} else { { let mut position : std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ = std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::begin_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_0: std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ = ZeroInitialization::zero_init());  { let _a: *const std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_  = & position ; temporary!(__tmp_0 = std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::end_24 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_11 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_0 ) , ) }   } { 'for_body: { { let mut __v: (std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_, bool)  = ZeroInitialization::zero_init();   { let __object = this ; let _node: *mut std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____  = std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::__new_77_struct_std_pair_const_class_std_type_index__class_std_unique_ptr_struct_Registry_Entry___ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (std_type_index, std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__) ) ) ) , ) ; std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::__insert_node ( LvalueRef::bind(__object) , &raw mut __v , _node , ) }   ;
} ;
} std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} } unsafe fn __key ( mut link : *const std___cpp2rust_hash_link , ) -> LvalueRef<Const<std_type_index >> { return LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry___::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____, __base) as *const std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____ ) ) . value ) , ) ).as_ptr() as *const std_type_index   ) ;
} unsafe fn __bucket ( this: LvalueRef<Const<Self>> , mut link : *const std___cpp2rust_hash_link , ) -> usize { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_  ; return ( ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____, __base) as *const std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____ ) ) . code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
} unsafe fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_  ; let mut count : usize = __cpp2rust_next_bucket_count_7 ( n , ) ;
;
;
if   ( n ) != ( 0_usize )   { ( * this ) . next_resize_ =   (   (   count as f64   ) * (   ( * this ) . max_load_factor_ as f64   )   ) as usize   ;
} return count ;
} unsafe fn __grow ( this: LvalueRef<Self> , mut n : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_  ; if   ( ( ( * this ) . size_ ) . wrapping_add ( n ) ) <= ( ( * this ) . next_resize_ )   { ;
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
} ( { let __object = this ; let _count: usize  = std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::__next_bucket_count ( LvalueRef::bind(this ) , count , ) ; std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::__rehash ( LvalueRef::bind(__object) , _count , ) } ) ;
} else { ( * this ) . next_resize_ =   (   (   ( * this ) . bucket_count_ as f64   ) * (   ( * this ) . max_load_factor_ as f64   )   ) as usize   ;
} } unsafe fn __attach ( this: LvalueRef<Self> , mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____ , mut code : usize , mut hint : *mut std___cpp2rust_hash_link , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_  ; { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::__grow ( LvalueRef::bind(this ) , 1_usize , ) ;
( * node ) . code = code ;
  { let _bucket: usize  = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ; std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::__link_first ( LvalueRef::bind(this ) ,  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   , _bucket , ) }   ;
} ( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ) ;
__v } ;
} unsafe fn __link_first ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_hash_link , mut bucket : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_  ; if ! ( (   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   ).is_null() ) { ( * link ) . next = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next = link ;
;
return ;
;
} ( * link ) . next = ( * ( * this ) . head_ ) . next ;
( * ( * this ) . head_ ) . next = link ;
if ! ( ( ( * link ) . next ).is_null() ) { ( * ( * this ) . buckets_ . offset ( ( std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( ( * link ) . next ) .cast_const() , ) ) as isize ) ) = link ;
} ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = ( * this ) . head_ ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_, bool) , mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____ , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_  ; let mut code : usize = std_hash_std_type_index_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . hash_ ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry___::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const std_type_index   ) , ) ;
;
;
{ { let mut found : *mut std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____ = std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::__find_91_class_std_type_index ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry___::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const std_type_index   ) , code , ) ;
;
;
if ! ( found ).is_null() { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ( { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_::constructor_2(&raw mut __v,  base_ptr!(found , __base) as *mut std___cpp2rust_hash_link   ) ;
__v }  ,  false  ) ) ;
return ;
;
} } __return .write ( ( std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::__attach ( LvalueRef::bind(this ) , node , code , std::ptr::null_mut() , )  ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_  ; let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::__reset_buckets ( LvalueRef::bind(this ) , count , ) ;
let mut previous : *mut std___cpp2rust_hash_link = std::ptr::null_mut() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
let mut bucket : usize = std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( link ) .cast_const() , ) ;
;
;
{ std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::__link_first ( LvalueRef::bind(this ) , link , bucket , ) ;
} previous = link ;
previous_bucket = bucket ;
link = next ;
} } unsafe fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_  ; if (   ( count ) != ( ( * this ) . bucket_count_ )   ) || ( ( ( * this ) . buckets_ ).is_null() ) { { let __p = ( * this ) . buckets_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std___cpp2rust_hash_link >()))) } } ;
( * this ) . buckets_ = Box::leak((0..checked_array_size_12 ( count , ) ).map(|_| std::ptr::null_mut()).collect::<Box<[*mut std___cpp2rust_hash_link ]>>()) .as_mut_ptr() ;
( * this ) . bucket_count_ = count ;
} { let mut i : usize = 0_usize ;
;
;
'loop_: while   ( i ) < ( count )   { 'for_body: { ( * ( * this ) . buckets_ . offset ( ( i ) as isize ) ) = std::ptr::null_mut() ;
} i .prefix_inc() ;
} } } unsafe fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_  ; ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
( * this ) . size_ = 0_usize ;
std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::__reset_buckets ( LvalueRef::bind(this ) , count , ) ;
} unsafe fn __destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_  ; let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) ,  derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____   , ) ;
link = next ;
} ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
} unsafe fn __new_77_struct_std___cpp2rust_mapped_class_std_type_index ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<std_type_index >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_  ; let args_0 =  args_0.as_ptr() as *mut std___cpp2rust_mapped  ; let args_1 =  args_1.as_ptr() as *mut std_type_index  ; return __cpp2rust_new_node_0 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_77_struct_std_pair_const_class_std_type_index__class_std_unique_ptr_struct_Registry_Entry___ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(std_type_index, std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__) >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_  ; let args =  args.as_ptr() as *mut (std_type_index, std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__)  ; return __cpp2rust_new_node_1 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __find_91_class_std_type_index ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_type_index >>, mut code : usize , ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_  ; let key =  key.as_ptr() as *const std_type_index  ; let mut bucket : usize = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
;
;
if (   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   ).is_null() { return std::ptr::null_mut() ;
} let mut link : *mut std___cpp2rust_hash_link = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && (   ( std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::__bucket ( LvalueRef::bind(this ) , ( link ) .cast_const() , ) ) == ( bucket )   ) { let mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____ =  derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____   ;
;
;
if (   ( ( * node ) . code ) == ( code )   ) && ( std_equal_to_std_type_index_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . equal_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const std_type_index   ) , ) ) { return node ;
} link = ( * link ) . next ;
} return std::ptr::null_mut() ;
} }
impl Destructible for std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_  ; std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::__destroy ( LvalueRef::bind(this ) , ) ;
{ let __p = ( * this ) . buckets_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std___cpp2rust_hash_link >()))) } } ;
{ let __p = ( * this ) . head_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl MoveAssignable for std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_  ; if   ( this ) != (   other   )   { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::clear ( LvalueRef::bind(this ) , ) ;
if   { let _a: *const CxxAllocator<(std_type_index, std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(std_type_index, std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_5 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   {   { let _allocator: *mut CxxAllocator<(std_type_index, std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(std_type_index, std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_6 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} else { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} } return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
static mut small_8: std::cell::LazyCell<[u32; 14]> = std::cell::LazyCell::new(|| unsafe {
    [
        1_u32, 2_u32, 2_u32, 3_u32, 5_u32, 5_u32, 7_u32, 7_u32, 11_u32, 11_u32, 11_u32, 11_u32,
        13_u32, 13_u32,
    ]
});
static mut primes_9: std::cell::LazyCell<[u32; 239]> = std::cell::LazyCell::new(|| unsafe {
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
#[derive(TypeTraits, CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std_unordered_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____ { pub __base : std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_ , }
impl std_unordered_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____ { pub unsafe fn constructor_1(this: *mut Self, ) { { temporary!(__tmp_1: std_hash_std_type_index_ = ZeroInitialization::zero_init());temporary!(__tmp_2: std_equal_to_std_type_index_ = ZeroInitialization::zero_init());temporary!(__tmp_3: CxxAllocator<(std_type_index, std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__)> = ZeroInitialization::zero_init());std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::constructor_1(&raw mut (*this).__base, 0_usize , LvalueRef::bind(temporary!(__tmp_1 = <std_hash_std_type_index_ >::default() ) ), LvalueRef::bind(temporary!(__tmp_2 = <std_equal_to_std_type_index_ >::default() ) ), LvalueRef::bind(temporary!(__tmp_3 = CxxAllocator::zero_init() ) )) } ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn operator_index_4 ( this: LvalueRef<Self> , key: RvalueRef<std_type_index >, ) -> LvalueRef<std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__ > { let this =  this.as_ptr() as *mut std_unordered_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____  ; let key =  key.as_ptr() as *mut std_type_index  ; let mut code : usize = std_hash_std_type_index_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . __base . hash_ ) , LvalueRef ::bind ( key ) , ) ;
;
;
let mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____ = std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::__find_91_class_std_type_index ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , code , ) ;
;
;
if ( node ).is_null() { { temporary!(__tmp_4: std___cpp2rust_mapped = ZeroInitialization::zero_init());node =   { temporary!(__tmp_4 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::__new_77_struct_std___cpp2rust_mapped_class_std_type_index ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_4 ) , RvalueRef ::bind ( key ) , ) }   } ;
std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , node , code , std::ptr::null_mut() , ) ;
} return LvalueRef ::bind ( & mut (( * node ) . value ).1 ) ;
} pub unsafe fn at_5 ( this: LvalueRef<Self> , key: LvalueRef<Const<std_type_index >>, ) -> LvalueRef<std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__ > { let this =  this.as_ptr() as *mut std_unordered_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____  ; let key =  key.as_ptr() as *const std_type_index  ; let mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____ =   { let __object = &raw const ( * this ) . __base ; let _key: *const std_type_index  = key ; let _code: usize  = std_hash_std_type_index_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . __base . hash_ ) , LvalueRef ::bind ( key ) , ) ; std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::__find_91_class_std_type_index ( LvalueRef::bind(__object) , LvalueRef ::bind ( _key ) , _code , ) }   ;
;
;
if ( node ).is_null() { throwing___throw_out_of_range_13 ( c"unordered_map::at" .as_ptr() , ) ;
} return LvalueRef ::bind ( & mut (( * node ) . value ).1 ) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_unordered_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____ >, ) { let _a0 =  _a0.as_ptr() as *mut std_unordered_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____  ; std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::constructor_15(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } }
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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_Registry_Entry_ {
    __empty: EmptyObject,
}
impl std_default_delete_Registry_Entry_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut Registry_Entry) {
        let this = this.as_ptr() as *const std_default_delete_Registry_Entry_;
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            (::std::mem::size_of::<Registry_Entry>()) > (0_usize),
            "sizeof(T) > 0"
        );;
        {
            let __p = p;
            if !__p.is_null() {
                let __p = __p as *mut Registry_Entry;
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
pub struct std_default_delete_Widget_Impl_ {
    __empty: EmptyObject,
}
impl std_default_delete_Widget_Impl_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut Widget_Impl) {
        let this = this.as_ptr() as *const std_default_delete_Widget_Impl_;
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            (::std::mem::size_of::<Widget_Impl>()) > (0_usize),
            "sizeof(T) > 0"
        );;
        {
            let __p = p;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_Registry_Typed_std_basic_string_char___ {
    __empty: EmptyObject,
}
impl std_default_delete_Registry_Typed_std_basic_string_char___ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        mut p: *mut Registry_Typed_std_basic_string_char__,
    ) {
        let this =
            this.as_ptr() as *const std_default_delete_Registry_Typed_std_basic_string_char___;
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            (::std::mem::size_of::<Registry_Typed_std_basic_string_char__>()) > (0_usize),
            "sizeof(T) > 0"
        );;
        {
            let __p = p;
            if !__p.is_null() {
                let __p = base_ptr!(__p, __base) as *mut Registry_Entry;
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
pub struct std_default_delete_Registry_Typed_int__ {
    __empty: EmptyObject,
}
impl std_default_delete_Registry_Typed_int__ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut Registry_Typed_int_) {
        let this = this.as_ptr() as *const std_default_delete_Registry_Typed_int__;
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            (::std::mem::size_of::<Registry_Typed_int_>()) > (0_usize),
            "sizeof(T) > 0"
        );;
        {
            let __p = p;
            if !__p.is_null() {
                let __p = base_ptr!(__p, __base) as *mut Registry_Entry;
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
}
impl std___unique_ptr_data_Registry_Entry_ptr__std_default_delete_Registry_Entry___true_ {
    pub unsafe fn constructor_4_1(
        this: *mut Self,
        mut p: *mut Registry_Entry,
        _a1: LvalueRef<
            std___unique_ptr_data_Registry_Entry_ptr__std_default_delete_Registry_Entry___true_,
        >,
        mut _a2: TrueType,
    ) {
        let _a1 =  _a1.as_ptr() as *mut std___unique_ptr_data_Registry_Entry_ptr__std_default_delete_Registry_Entry___true_  ;
        (&raw mut (*this).pointer_).write(p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_Registry_Entry_ptr__std_default_delete_Registry_Entry___true_ {
    pub pointer_: *mut Registry_Entry,
}
impl std___unique_ptr_data_Registry_Entry_ptr__std_default_delete_Registry_Entry___true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut Registry_Entry) {
        let this =  this.as_ptr() as *mut std___unique_ptr_data_Registry_Entry_ptr__std_default_delete_Registry_Entry___true_  ;
        let mut deleter: std_default_delete_Registry_Entry_ =
            <std_default_delete_Registry_Entry_>::default();
        std_default_delete_Registry_Entry_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
    pub unsafe fn __reset(this: LvalueRef<Self>, mut p: *mut Registry_Entry) {
        let this =  this.as_ptr() as *mut std___unique_ptr_data_Registry_Entry_ptr__std_default_delete_Registry_Entry___true_  ;
        let mut old: *mut Registry_Entry = (*this).pointer_;
        (*this).pointer_ = p;
        if !((old).is_null()) {
            std___unique_ptr_data_Registry_Entry_ptr__std_default_delete_Registry_Entry___true_::__destroy ( LvalueRef::bind(this ) , old , ) ;
        }
    }
    pub unsafe fn __assign_8_struct_Registry_Typed_class_std_basic_string_char____ptr_struct_std_default_delete_struct_Registry_Typed_class_std_basic_string_char______1(
        this: LvalueRef<Self>,
        mut p: *mut Registry_Entry,
        _a1: LvalueRef<std___unique_ptr_data_Registry_Typed_std_basic_string_char___ptr__std_default_delete_Registry_Typed_std_basic_string_char_____true_ >,
    ) {
        let this =  this.as_ptr() as *mut std___unique_ptr_data_Registry_Entry_ptr__std_default_delete_Registry_Entry___true_  ;
        let _a1 =  _a1.as_ptr() as *mut std___unique_ptr_data_Registry_Typed_std_basic_string_char___ptr__std_default_delete_Registry_Typed_std_basic_string_char_____true_  ;
        std___unique_ptr_data_Registry_Entry_ptr__std_default_delete_Registry_Entry___true_::__reset ( LvalueRef::bind(this ) , p , ) ;
    }
    pub unsafe fn __assign_8_struct_Registry_Typed_int__ptr_struct_std_default_delete_struct_Registry_Typed_int____1(
        this: LvalueRef<Self>,
        mut p: *mut Registry_Entry,
        _a1: LvalueRef<std___unique_ptr_data_Registry_Typed_int__ptr__std_default_delete_Registry_Typed_int____true_ >,
    ) {
        let this =  this.as_ptr() as *mut std___unique_ptr_data_Registry_Entry_ptr__std_default_delete_Registry_Entry___true_  ;
        let _a1 =  _a1.as_ptr() as *mut std___unique_ptr_data_Registry_Typed_int__ptr__std_default_delete_Registry_Typed_int____true_  ;
        std___unique_ptr_data_Registry_Entry_ptr__std_default_delete_Registry_Entry___true_::__reset ( LvalueRef::bind(this ) , p , ) ;
    }
}
impl Default
    for std___unique_ptr_data_Registry_Entry_ptr__std_default_delete_Registry_Entry___true_
{
    fn default() -> Self {
        unsafe {
            std___unique_ptr_data_Registry_Entry_ptr__std_default_delete_Registry_Entry___true_ {
                pointer_: std::ptr::null_mut(),
            }
        }
    }
}
impl std___unique_ptr_data_Widget_Impl_ptr__std_default_delete_Widget_Impl___true_ {
    pub unsafe fn constructor_4_1(
        this: *mut Self,
        mut p: *mut Widget_Impl,
        _a1: LvalueRef<
            std___unique_ptr_data_Widget_Impl_ptr__std_default_delete_Widget_Impl___true_,
        >,
        mut _a2: TrueType,
    ) {
        let _a1 = _a1.as_ptr()
            as *mut std___unique_ptr_data_Widget_Impl_ptr__std_default_delete_Widget_Impl___true_;
        (&raw mut (*this).pointer_).write(p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_Widget_Impl_ptr__std_default_delete_Widget_Impl___true_ {
    pub pointer_: *mut Widget_Impl,
}
impl std___unique_ptr_data_Widget_Impl_ptr__std_default_delete_Widget_Impl___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut Widget_Impl) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut Widget_Impl) {
        let this = this.as_ptr()
            as *mut std___unique_ptr_data_Widget_Impl_ptr__std_default_delete_Widget_Impl___true_;
        let mut deleter: std_default_delete_Widget_Impl_ =
            <std_default_delete_Widget_Impl_>::default();
        std_default_delete_Widget_Impl_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_Registry_Typed_std_basic_string_char___ptr__std_default_delete_Registry_Typed_std_basic_string_char_____true_
{
    pub pointer_: *mut Registry_Typed_std_basic_string_char__,
}
impl std___unique_ptr_data_Registry_Typed_std_basic_string_char___ptr__std_default_delete_Registry_Typed_std_basic_string_char_____true_ { pub unsafe fn constructor_2(this: *mut Self, mut p: *mut Registry_Typed_std_basic_string_char__ , ) { (&raw mut (*this).pointer_).write(p ); } pub unsafe fn __destroy ( this: LvalueRef<Self> , mut p : *mut Registry_Typed_std_basic_string_char__ , ) { let this =  this.as_ptr() as *mut std___unique_ptr_data_Registry_Typed_std_basic_string_char___ptr__std_default_delete_Registry_Typed_std_basic_string_char_____true_  ; let mut deleter : std_default_delete_Registry_Typed_std_basic_string_char___ = <std_default_delete_Registry_Typed_std_basic_string_char___ >::default() ;
;
;
std_default_delete_Registry_Typed_std_basic_string_char___ :: operator_call ( LvalueRef::bind(&raw const deleter ) , p , ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_Registry_Typed_int__ptr__std_default_delete_Registry_Typed_int____true_
{
    pub pointer_: *mut Registry_Typed_int_,
}
impl std___unique_ptr_data_Registry_Typed_int__ptr__std_default_delete_Registry_Typed_int____true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut Registry_Typed_int_) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut Registry_Typed_int_) {
        let this =  this.as_ptr() as *mut std___unique_ptr_data_Registry_Typed_int__ptr__std_default_delete_Registry_Typed_int____true_  ;
        let mut deleter: std_default_delete_Registry_Typed_int__ =
            <std_default_delete_Registry_Typed_int__>::default();
        std_default_delete_Registry_Typed_int__::operator_call(
            LvalueRef::bind(&raw const deleter),
            p,
        );
    }
}
impl std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__ {
    pub unsafe fn construct(this: *mut Self) {
        (&raw mut (*this).data_).write(<std___unique_ptr_data_Registry_Entry_ptr__std_default_delete_Registry_Entry___true_ >::default() );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__ {
    data_: std___unique_ptr_data_Registry_Entry_ptr__std_default_delete_Registry_Entry___true_,
}
impl std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        other: RvalueRef<std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__>,
    ) {
        let other = other.as_ptr()
            as *mut std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__;
        std___unique_ptr_data_Registry_Entry_ptr__std_default_delete_Registry_Entry___true_::constructor_4_1(&raw mut (*this).data_, std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__::release ( LvalueRef::bind(&raw mut ( * other ) ) , ) , LvalueRef::bind(& mut ( * other ) . data_ ), TrueType ) ;
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Registry_Entry> {
        let this = this.as_ptr()
            as *const std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__;
        return LvalueRef::bind(&mut (*(*this).data_.pointer_));
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut Registry_Entry {
        let this = this.as_ptr()
            as *const std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__;
        return (*this).data_.pointer_;
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut Registry_Entry {
        let this = this.as_ptr()
            as *mut std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__;
        let mut p: *mut Registry_Entry = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
    pub unsafe fn operator_assign_12_struct_Registry_Typed_class_std_basic_string_char____struct_std_default_delete_struct_Registry_Typed_class_std_basic_string_char_____(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unique_ptr_Registry_Typed_std_basic_string_char____std_default_delete_Registry_Typed_std_basic_string_char____ >,
    ) -> LvalueRef<std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr()
            as *mut std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__;
        let other =  other.as_ptr() as *mut std_unique_ptr_Registry_Typed_std_basic_string_char____std_default_delete_Registry_Typed_std_basic_string_char____  ;
        {
            let __object = &raw mut (*this).data_;
            let _p: *mut Registry_Entry  =  base_ptr!(std_unique_ptr_Registry_Typed_std_basic_string_char____std_default_delete_Registry_Typed_std_basic_string_char____::release ( LvalueRef::bind(&raw mut ( * other ) ) , ) , __base) as *mut Registry_Entry   ;
            let _arg1: *mut std___unique_ptr_data_Registry_Typed_std_basic_string_char___ptr__std_default_delete_Registry_Typed_std_basic_string_char_____true_  = & mut ( * other ) . data_ ;
            std___unique_ptr_data_Registry_Entry_ptr__std_default_delete_Registry_Entry___true_::__assign_8_struct_Registry_Typed_class_std_basic_string_char____ptr_struct_std_default_delete_struct_Registry_Typed_class_std_basic_string_char______1 ( LvalueRef::bind(__object) , _p , LvalueRef ::bind ( _arg1 ) , )
        };
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_assign_12_struct_Registry_Typed_int__struct_std_default_delete_struct_Registry_Typed_int___(
        this: LvalueRef<Self>,
        other: RvalueRef<
            std_unique_ptr_Registry_Typed_int___std_default_delete_Registry_Typed_int___,
        >,
    ) -> LvalueRef<std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr()
            as *mut std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__;
        let other = other.as_ptr()
            as *mut std_unique_ptr_Registry_Typed_int___std_default_delete_Registry_Typed_int___;
        {
            let __object = &raw mut (*this).data_;
            let _p: *mut Registry_Entry  =  base_ptr!(std_unique_ptr_Registry_Typed_int___std_default_delete_Registry_Typed_int___::release ( LvalueRef::bind(&raw mut ( * other ) ) , ) , __base) as *mut Registry_Entry   ;
            let _arg1: *mut std___unique_ptr_data_Registry_Typed_int__ptr__std_default_delete_Registry_Typed_int____true_  = & mut ( * other ) . data_ ;
            std___unique_ptr_data_Registry_Entry_ptr__std_default_delete_Registry_Entry___true_::__assign_8_struct_Registry_Typed_int__ptr_struct_std_default_delete_struct_Registry_Typed_int____1 ( LvalueRef::bind(__object) , _p , LvalueRef ::bind ( _arg1 ) , )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl Destructible for std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr()
            as *mut std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__;
        if !(((*this).data_.pointer_).is_null()) {
            {
                let _p: *mut Registry_Entry = (*this).data_.pointer_;
                std___unique_ptr_data_Registry_Entry_ptr__std_default_delete_Registry_Entry___true_::__destroy ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , _p , )
            };
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl std_unique_ptr_Widget_Impl__std_default_delete_Widget_Impl__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut Widget_Impl) {
        std___unique_ptr_data_Widget_Impl_ptr__std_default_delete_Widget_Impl___true_::constructor_2(&raw mut (*this).data_, p ) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_Widget_Impl__std_default_delete_Widget_Impl__ {
    data_: std___unique_ptr_data_Widget_Impl_ptr__std_default_delete_Widget_Impl___true_,
}
impl std_unique_ptr_Widget_Impl__std_default_delete_Widget_Impl__ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        other: RvalueRef<std_unique_ptr_Widget_Impl__std_default_delete_Widget_Impl__>,
    ) {
        let other =
            other.as_ptr() as *mut std_unique_ptr_Widget_Impl__std_default_delete_Widget_Impl__;
        std___unique_ptr_data_Widget_Impl_ptr__std_default_delete_Widget_Impl___true_::constructor_4_1(&raw mut (*this).data_, std_unique_ptr_Widget_Impl__std_default_delete_Widget_Impl__::release ( LvalueRef::bind(&raw mut ( * other ) ) , ) , LvalueRef::bind(& mut ( * other ) . data_ ), TrueType ) ;
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut Widget_Impl {
        let this =
            this.as_ptr() as *const std_unique_ptr_Widget_Impl__std_default_delete_Widget_Impl__;
        return (*this).data_.pointer_;
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut Widget_Impl {
        let this =
            this.as_ptr() as *mut std_unique_ptr_Widget_Impl__std_default_delete_Widget_Impl__;
        let mut p: *mut Widget_Impl = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible for std_unique_ptr_Widget_Impl__std_default_delete_Widget_Impl__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this =
            this.as_ptr() as *mut std_unique_ptr_Widget_Impl__std_default_delete_Widget_Impl__;
        if !(((*this).data_.pointer_).is_null()) {
            {
                let _p: *mut Widget_Impl = (*this).data_.pointer_;
                std___unique_ptr_data_Widget_Impl_ptr__std_default_delete_Widget_Impl___true_::__destroy ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , _p , )
            };
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl std_unique_ptr_Registry_Typed_std_basic_string_char____std_default_delete_Registry_Typed_std_basic_string_char____ { pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut Registry_Typed_std_basic_string_char__ , ) { std___unique_ptr_data_Registry_Typed_std_basic_string_char___ptr__std_default_delete_Registry_Typed_std_basic_string_char_____true_::constructor_2(&raw mut (*this).data_, p ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_Registry_Typed_std_basic_string_char____std_default_delete_Registry_Typed_std_basic_string_char____ { data_ : std___unique_ptr_data_Registry_Typed_std_basic_string_char___ptr__std_default_delete_Registry_Typed_std_basic_string_char_____true_ , }
impl std_unique_ptr_Registry_Typed_std_basic_string_char____std_default_delete_Registry_Typed_std_basic_string_char____ { pub unsafe fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> *mut Registry_Typed_std_basic_string_char__ { let this =  this.as_ptr() as *const std_unique_ptr_Registry_Typed_std_basic_string_char____std_default_delete_Registry_Typed_std_basic_string_char____  ; return ( * this ) . data_ . pointer_ ;
} pub unsafe fn release ( this: LvalueRef<Self> , ) -> *mut Registry_Typed_std_basic_string_char__ { let this =  this.as_ptr() as *mut std_unique_ptr_Registry_Typed_std_basic_string_char____std_default_delete_Registry_Typed_std_basic_string_char____  ; let mut p : *mut Registry_Typed_std_basic_string_char__ = ( * this ) . data_ . pointer_ ;
;
;
( * this ) . data_ . pointer_ = std::ptr::null_mut() ;
return p ;
} }
impl Destructible for std_unique_ptr_Registry_Typed_std_basic_string_char____std_default_delete_Registry_Typed_std_basic_string_char____ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std_unique_ptr_Registry_Typed_std_basic_string_char____std_default_delete_Registry_Typed_std_basic_string_char____  ; if ! ( ( ( * this ) . data_ . pointer_ ).is_null() ) {   { let _p: *mut Registry_Typed_std_basic_string_char__  = ( * this ) . data_ . pointer_ ; std___unique_ptr_data_Registry_Typed_std_basic_string_char___ptr__std_default_delete_Registry_Typed_std_basic_string_char_____true_::__destroy ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , _p , ) }   ;
} ( * this ) . data_ . pointer_ = std::ptr::null_mut() ;
} }
impl std_unique_ptr_Registry_Typed_int___std_default_delete_Registry_Typed_int___ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut Registry_Typed_int_) {
        std___unique_ptr_data_Registry_Typed_int__ptr__std_default_delete_Registry_Typed_int____true_::constructor_2(&raw mut (*this).data_, p ) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_Registry_Typed_int___std_default_delete_Registry_Typed_int___ { data_ : std___unique_ptr_data_Registry_Typed_int__ptr__std_default_delete_Registry_Typed_int____true_ , }
impl std_unique_ptr_Registry_Typed_int___std_default_delete_Registry_Typed_int___ {
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut Registry_Typed_int_ {
        let this = this.as_ptr()
            as *const std_unique_ptr_Registry_Typed_int___std_default_delete_Registry_Typed_int___;
        return (*this).data_.pointer_;
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut Registry_Typed_int_ {
        let this = this.as_ptr()
            as *mut std_unique_ptr_Registry_Typed_int___std_default_delete_Registry_Typed_int___;
        let mut p: *mut Registry_Typed_int_ = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible for std_unique_ptr_Registry_Typed_int___std_default_delete_Registry_Typed_int___ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr()
            as *mut std_unique_ptr_Registry_Typed_int___std_default_delete_Registry_Typed_int___;
        if !(((*this).data_.pointer_).is_null()) {
            {
                let _p: *mut Registry_Typed_int_ = (*this).data_.pointer_;
                std___unique_ptr_data_Registry_Typed_int__ptr__std_default_delete_Registry_Typed_int____true_::__destroy ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , _p , )
            };
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
pub unsafe fn make_unique_15(
    __return: *mut std_unique_ptr_Registry_Typed_std_basic_string_char____std_default_delete_Registry_Typed_std_basic_string_char____,
    args_0: RvalueRef<i32>,
    args_1: RvalueRef<libc::c_char>,
) {
    let args_0 = args_0.as_ptr() as *mut i32;
    let args_1 = args_1.as_ptr() as *mut libc::c_char;
    std_unique_ptr_Registry_Typed_std_basic_string_char____std_default_delete_Registry_Typed_std_basic_string_char____::constructor_3_1(__return, { let __p: *mut Registry_Typed_std_basic_string_char__  = Box::leak(Box::new(<Registry_Typed_std_basic_string_char__ >::zero_init())); Registry_Typed_std_basic_string_char__::constructor_1_1(__p, RvalueRef::bind(args_0 ), RvalueRef::bind(args_1 )) ;
__p } ) ;
    return;
}
pub unsafe fn make_unique_16(
    __return: *mut std_unique_ptr_Registry_Typed_int___std_default_delete_Registry_Typed_int___,
    args: RvalueRef<i32>,
) {
    let args = args.as_ptr() as *mut i32;
    std_unique_ptr_Registry_Typed_int___std_default_delete_Registry_Typed_int___::constructor_3_1(
        __return,
        {
            let __p: *mut Registry_Typed_int_ =
                Box::leak(Box::new(<Registry_Typed_int_>::zero_init()));
            Registry_Typed_int_::constructor_1_1(__p, RvalueRef::bind(args));
            __p
        },
    );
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
impl InplaceFunction_int__int___48_ {
    pub unsafe fn constructor_2_1(this: *mut Self, f: RvalueRef<FnPtr<fn(i32) -> i32>>) {
        let f = f.as_ptr() as *mut FnPtr<fn(i32) -> i32>;
        (&raw mut (*this).buffer_).write([0_u8; 48]);
        (&raw mut (*this).invoke_).write(None);
        (&raw mut (*this).manage_).write(None);
        const _: () = assert!(
            (::std::mem::size_of::<FnPtr<fn(i32) -> i32>>()) <= (48_u64 as usize),
            "sizeof(D) <= Size"
        );;
        {
            let __p: *mut FnPtr<fn(i32) -> i32> =
                ((*this).buffer_.as_mut_ptr() as *mut ::libc::c_void).cast();
            (__p).write((*f).move_from());
            __p
        };
        ((*this).invoke_) = Some(|mut p: *mut ::libc::c_void, args: RvalueRef<i32>| -> i32 {
            unsafe {
                let args = args.as_ptr() as *mut i32;
                return (*(p as *mut FnPtr<fn(i32) -> i32>)).call(*args);
            }
        });
        ((*this).manage_) = Some(
            |mut to: *mut ::libc::c_void, mut from: *mut ::libc::c_void, mut op: i32| unsafe {
                if (op) == (0) {
                    {
                        let __p: *mut FnPtr<fn(i32) -> i32> = (to).cast();
                        (__p).write((*(from as *const FnPtr<fn(i32) -> i32>)).copy_from());
                        __p
                    };
                } else {
                }
            },
        );
    }
}
impl InplaceFunction_int__int___48_ {
    pub unsafe fn constructor_2_2(this: *mut Self, f: RvalueRef<FnPtr<fn(i32) -> i32>>) {
        let f = f.as_ptr() as *mut FnPtr<fn(i32) -> i32>;
        (&raw mut (*this).buffer_).write([0_u8; 48]);
        (&raw mut (*this).invoke_).write(None);
        (&raw mut (*this).manage_).write(None);
        const _: () = assert!(
            (::std::mem::size_of::<FnPtr<fn(i32) -> i32>>()) <= (48_u64 as usize),
            "sizeof(D) <= Size"
        );;
        {
            let __p: *mut FnPtr<fn(i32) -> i32> =
                ((*this).buffer_.as_mut_ptr() as *mut ::libc::c_void).cast();
            (__p).write((*f).move_from());
            __p
        };
        ((*this).invoke_) = Some(|mut p: *mut ::libc::c_void, args: RvalueRef<i32>| -> i32 {
            unsafe {
                let args = args.as_ptr() as *mut i32;
                return (*(p as *mut FnPtr<fn(i32) -> i32>)).call(*args);
            }
        });
        ((*this).manage_) = Some(
            |mut to: *mut ::libc::c_void, mut from: *mut ::libc::c_void, mut op: i32| unsafe {
                if (op) == (0) {
                    {
                        let __p: *mut FnPtr<fn(i32) -> i32> = (to).cast();
                        (__p).write((*(from as *const FnPtr<fn(i32) -> i32>)).copy_from());
                        __p
                    };
                } else {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(
                        to as *mut FnPtr<fn(i32) -> i32>,
                    ));
                }
            },
        );
    }
}
#[repr(C, align(16))]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct InplaceFunction_int__int___48_ {
    buffer_: [u8; 48],
    invoke_: Option<unsafe fn(*mut ::libc::c_void, RvalueRef<i32>) -> i32>,
    manage_: Option<unsafe fn(*mut ::libc::c_void, *mut ::libc::c_void, i32)>,
}
impl InplaceFunction_int__int___48_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        o: LvalueRef<Const<InplaceFunction_int__int___48_>>,
    ) {
        let o = o.as_ptr() as *const InplaceFunction_int__int___48_;
        (&raw mut (*this).buffer_).write([0_u8; 48]);
        (&raw mut (*this).invoke_).write((*o).invoke_);
        (&raw mut (*this).manage_).write((*o).manage_);
        if !((*this).manage_).is_none() {
            {
                let _arg0: *mut ::libc::c_void =
                    (*this).buffer_.as_mut_ptr() as *mut ::libc::c_void;
                let _arg1: *mut ::libc::c_void =
                    ((*o).buffer_.as_ptr()).cast_mut() as *mut ::libc::c_void;
                ((*this).manage_).unwrap()(_arg0, _arg1, 0)
            };
        }
    }
    pub unsafe fn copy_assign(
        this: LvalueRef<Self>,
        o: ParameterObject<InplaceFunction_int__int___48_>,
    ) -> LvalueRef<InplaceFunction_int__int___48_> {
        let o = o.as_ptr() as *mut InplaceFunction_int__int___48_;
        let this = this.as_ptr() as *mut InplaceFunction_int__int___48_;
        <InplaceFunction_int__int___48_ as Destructible>::destroy(LvalueRef::bind(this));
        {
            let __p: *mut InplaceFunction_int__int___48_ = (this as *mut ::libc::c_void).cast();
            InplaceFunction_int__int___48_::constructor_3(__p, LvalueRef::bind(o));
            __p
        };
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_call(this: LvalueRef<Self>, mut args: i32) -> i32 {
        let this = this.as_ptr() as *mut InplaceFunction_int__int___48_;
        return {
            let _arg0: *mut ::libc::c_void = (*this).buffer_.as_mut_ptr() as *mut ::libc::c_void;
            ((*this).invoke_).unwrap()(_arg0, RvalueRef::bind(&mut args))
        };
    }
}
impl Destructible for InplaceFunction_int__int___48_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut InplaceFunction_int__int___48_;
        if !((*this).manage_).is_none() {
            {
                let _arg0: *mut ::libc::c_void =
                    (*this).buffer_.as_mut_ptr() as *mut ::libc::c_void;
                ((*this).manage_).unwrap()(_arg0, std::ptr::null_mut(), 1)
            };
        }
    }
}
impl CopyAssignable for InplaceFunction_int__int___48_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, src: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        object!(
            __o,
            InplaceFunction_int__int___48_::constructor_3(LvalueRef::bind(
                src.as_ptr() as *const InplaceFunction_int__int___48_
            ))
        );
        InplaceFunction_int__int___48_::copy_assign(this, ParameterObject::bind(&raw mut __o));
        this
    }
}
impl MoveAssignable for InplaceFunction_int__int___48_ {
    unsafe fn move_assign(this: LvalueRef<Self>, src: RvalueRef<Self>) -> LvalueRef<Self> {
        object!(
            __o,
            InplaceFunction_int__int___48_::constructor_3(LvalueRef::bind(
                src.as_ptr() as *mut InplaceFunction_int__int___48_
            ))
        );
        InplaceFunction_int__int___48_::copy_assign(this, ParameterObject::bind(&raw mut __o));
        this
    }
}
impl Default for InplaceFunction_int__int___48_ {
    fn default() -> Self {
        unsafe {
            InplaceFunction_int__int___48_ {
                buffer_: [0_u8; 48],
                invoke_: None,
                manage_: None,
            }
        }
    }
}
#[repr(C, align(16))]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct InplaceFunction_void_____32_ {
    buffer_: [u8; 32],
    invoke_: Option<unsafe fn(*mut ::libc::c_void)>,
    manage_: Option<unsafe fn(*mut ::libc::c_void, *mut ::libc::c_void, i32)>,
}
impl InplaceFunction_void_____32_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const InplaceFunction_void_____32_;
        return !((*this).invoke_).is_none();
    }
}
impl Destructible for InplaceFunction_void_____32_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut InplaceFunction_void_____32_;
        if !((*this).manage_).is_none() {
            {
                let _arg0: *mut ::libc::c_void =
                    (*this).buffer_.as_mut_ptr() as *mut ::libc::c_void;
                ((*this).manage_).unwrap()(_arg0, std::ptr::null_mut(), 1)
            };
        }
    }
}
impl Default for InplaceFunction_void_____32_ {
    fn default() -> Self {
        unsafe {
            InplaceFunction_void_____32_ {
                buffer_: [0_u8; 32],
                invoke_: None,
                manage_: None,
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Hook {
    pub prev: *mut Hook,
    pub next: *mut Hook,
}
impl Hook {
    pub unsafe fn unlink(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Hook;
        (*(*this).prev).next = (*this).next;
        (*(*this).next).prev = (*this).prev;
        (*this).prev = {
            (*this).next = this;
            (*this).next
        };
    }
    pub unsafe fn before(this: LvalueRef<Self>, h: LvalueRef<Hook>) {
        let this = this.as_ptr() as *mut Hook;
        let h = h.as_ptr() as *mut Hook;
        (*this).prev = (*h).prev;
        (*this).next = h;
        (*(*h).prev).next = this;
        (*h).prev = this;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).prev).write(this);
        (&raw mut (*this).next).write(this);
    }
}
impl Destructible for Hook {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut Hook;
        Hook::unlink(LvalueRef::bind(this));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Task {
    pub __base: Hook,
    pub name: Vec<libc::c_char>,
    pub priority: i32,
}
impl Task {
    pub unsafe fn constructor_1(
        this: *mut Self,
        n: ParameterObject<Vec<libc::c_char>>,
        mut p: i32,
    ) {
        let n = n.as_ptr() as *mut Vec<libc::c_char>;
        Hook::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).name).write(std::mem::replace(&mut (*n), vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).name));
            }
        });
        (&raw mut (*this).priority).write(p);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<Task>) {
        let _a0 = _a0.as_ptr() as *mut Task;
        (&raw mut (*this).__base).write(unsafe { (*&mut (*_a0).__base).clone() });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).name).write(std::mem::replace(&mut (*_a0).name, vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).name));
            }
        });
        (&raw mut (*this).priority).write((*_a0).priority);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct TaskList_iterator {
    pub h: *mut Hook,
}
impl TaskList_iterator {
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Task> {
        let this = this.as_ptr() as *const TaskList_iterator;
        return LvalueRef::bind(&mut (*(derived_ptr!((*this).h, Task, __base) as *mut Task)));
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut Task {
        let this = this.as_ptr() as *const TaskList_iterator;
        return derived_ptr!((*this).h, Task, __base) as *mut Task;
    }
    pub unsafe fn operator_inc_3(this: LvalueRef<Self>) -> LvalueRef<TaskList_iterator> {
        let this = this.as_ptr() as *mut TaskList_iterator;
        (*this).h = (*(*this).h).next;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_4(this: LvalueRef<Self>, mut _a0: i32) -> TaskList_iterator {
        let this = this.as_ptr() as *mut TaskList_iterator;
        let mut c: TaskList_iterator = *this;
        TaskList_iterator::operator_inc_3(LvalueRef::bind(&raw mut (*this)));
        return c;
    }
    pub unsafe fn operator_dec(this: LvalueRef<Self>) -> LvalueRef<TaskList_iterator> {
        let this = this.as_ptr() as *mut TaskList_iterator;
        (*this).h = (*(*this).h).prev;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_eq(this: LvalueRef<Const<Self>>, mut o: TaskList_iterator) -> bool {
        let this = this.as_ptr() as *const TaskList_iterator;
        return ((*this).h) == (o.h);
    }
    pub unsafe fn operator_ne(this: LvalueRef<Const<Self>>, mut o: TaskList_iterator) -> bool {
        let this = this.as_ptr() as *const TaskList_iterator;
        return ((*this).h) != (o.h);
    }
}
impl IteratorTraits for TaskList_iterator {
    type DifferenceType = isize;
    type ValueType = Task;
    type Pointer = *mut Task;
    type Reference = LvalueRef<Task>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
pub struct TaskList {
    head_: Hook,
}
impl TaskList {
    pub unsafe fn push(this: LvalueRef<Self>, t: LvalueRef<Task>) {
        let this = this.as_ptr() as *mut TaskList;
        let t = t.as_ptr() as *mut Task;
        let mut it: TaskList_iterator = TaskList::begin(LvalueRef::bind(this));
        'loop_: while (TaskList_iterator::operator_ne(
            LvalueRef::bind(&raw const it),
            TaskList::end(LvalueRef::bind(this)),
        )) && (((*TaskList_iterator::operator_arrow(LvalueRef::bind(&raw const it)))
            .priority)
            >= ((*t).priority))
        {
            TaskList_iterator::operator_inc_3(LvalueRef::bind(&raw mut it));
        }
        Hook::before(
            LvalueRef::bind(&raw mut (*t).__base),
            LvalueRef::bind(&mut (*it.h)),
        );
    }
    pub unsafe fn begin(this: LvalueRef<Self>) -> TaskList_iterator {
        let this = this.as_ptr() as *mut TaskList;
        return TaskList_iterator {
            h: (*this).head_.next,
        };
    }
    pub unsafe fn end(this: LvalueRef<Self>) -> TaskList_iterator {
        let this = this.as_ptr() as *mut TaskList;
        return TaskList_iterator {
            h: (&mut (*this).head_ as *mut Hook),
        };
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Hook::constructor_1(&raw mut (*this).head_);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).head_));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Expr_Vec_ {
    __empty: EmptyObject,
}
impl Expr_Vec_ {
    pub unsafe fn self_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Vec_>> {
        let this = this.as_ptr() as *const Expr_Vec_;
        return LvalueRef::bind(&(*(derived_ptr!(this, Vec_, __base) as *const Vec_)));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Expr_Binary_Vec__Vec__std_multiplies_void___ {
    __empty: EmptyObject,
}
impl Expr_Binary_Vec__Vec__std_multiplies_void___ {
    pub unsafe fn self_(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<Binary_Vec__Vec__std_multiplies_void__>> {
        let this = this.as_ptr() as *const Expr_Binary_Vec__Vec__std_multiplies_void___;
        return LvalueRef::bind(
            &(*(derived_ptr!(this, Binary_Vec__Vec__std_multiplies_void__, __base)
                as *const Binary_Vec__Vec__std_multiplies_void__)),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Expr_Binary_Vec__Binary_Vec__Vec__std_multiplies_void____std_plus_void___ {
    __empty: EmptyObject,
}
impl Expr_Binary_Vec__Binary_Vec__Vec__std_multiplies_void____std_plus_void___ {
    pub unsafe fn self_(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<Binary_Vec__Binary_Vec__Vec__std_multiplies_void____std_plus_void__>> {
        let this = this.as_ptr()
            as *const Expr_Binary_Vec__Binary_Vec__Vec__std_multiplies_void____std_plus_void___;
        return LvalueRef::bind(
            &(*(derived_ptr!(
                this,
                Binary_Vec__Binary_Vec__Vec__std_multiplies_void____std_plus_void__,
                __base
            )
                as *const Binary_Vec__Binary_Vec__Vec__std_multiplies_void____std_plus_void__)),
        );
    }
}
impl Vec_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        e: LvalueRef<
            Const<Expr_Binary_Vec__Binary_Vec__Vec__std_multiplies_void____std_plus_void___>,
        >,
    ) {
        let e = e.as_ptr()
            as *const Expr_Binary_Vec__Binary_Vec__Vec__std_multiplies_void____std_plus_void___;
        Constructor::construct(&raw mut (*this).v, (3_usize,));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).v));
            }
        });
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (3_usize) {
                'for_body: {
                    (*(( * this ) . v ).element( i  )) = Binary_Vec__Binary_Vec__Vec__std_multiplies_void____std_plus_void__ :: operator_index ( LvalueRef::bind(&raw const ( * ((Expr_Binary_Vec__Binary_Vec__Vec__std_multiplies_void____std_plus_void___::self_ ( LvalueRef::bind(&raw const ( * e ) ) , ) ).as_ptr() as *const Binary_Vec__Binary_Vec__Vec__std_multiplies_void____std_plus_void__ ) ) ) , i , ) ;
                }
                i.prefix_inc();
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Vec_ {
    pub __base: EmptyBase<Expr_Vec_>,
    pub v: CxxVector<f64>,
}
impl Vec_ {
    pub unsafe fn constructor_1(this: *mut Self, l: ParameterObject<CxxInitializerList<f64>>) {
        let l = l.as_ptr() as *mut CxxInitializerList<f64>;
        Constructor::construct(
            &raw mut (*this).v,
            ((&mut ((*l).clone())).bind_parameter_object(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).v));
            }
        });
    }
    pub unsafe fn operator_index(this: LvalueRef<Const<Self>>, mut i: usize) -> f64 {
        let this = this.as_ptr() as *const Vec_;
        return *((*this).v).element(i);
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<Vec_>) {
        let _a0 = _a0.as_ptr() as *mut Vec_;
        Constructor::construct(&raw mut (*this).v, ((&mut (*_a0).v).bind_rvalue(),));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).v));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Binary_Vec__Vec__std_multiplies_void__ {
    pub __base: EmptyBase<Expr_Binary_Vec__Vec__std_multiplies_void___>,
    pub l: *const Vec_,
    pub r: *const Vec_,
}
impl Binary_Vec__Vec__std_multiplies_void__ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        l: LvalueRef<Const<Vec_>>,
        r: LvalueRef<Const<Vec_>>,
    ) {
        let l = l.as_ptr() as *const Vec_;
        let r = r.as_ptr() as *const Vec_;
        (&raw mut (*this).l).write(l);
        (&raw mut (*this).r).write(r);
    }
    pub unsafe fn operator_index(this: LvalueRef<Const<Self>>, mut i: usize) -> f64 {
        let this = this.as_ptr() as *const Binary_Vec__Vec__std_multiplies_void__;
        return {
            temporary!(__tmp_5: std_multiplies_void_ = ZeroInitialization::zero_init());
            temporary!(__tmp_6: f64 = ZeroInitialization::zero_init());
            temporary!(__tmp_7: f64 = ZeroInitialization::zero_init());
            {
                let __object = &(*(temporary!(__tmp_5 = <std_multiplies_void_>::default())));
                temporary!(
                    __tmp_6 = Vec_::operator_index(LvalueRef::bind(&raw const (*(*this).l)), i,)
                );
                temporary!(
                    __tmp_7 = Vec_::operator_index(LvalueRef::bind(&raw const (*(*this).r)), i,)
                );
                std_multiplies_void_::operator_call_1_double_double(
                    LvalueRef::bind(__object),
                    RvalueRef::bind(&mut __tmp_6),
                    RvalueRef::bind(&mut __tmp_7),
                )
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Binary_Vec__Binary_Vec__Vec__std_multiplies_void____std_plus_void__ {
    pub __base:
        EmptyBase<Expr_Binary_Vec__Binary_Vec__Vec__std_multiplies_void____std_plus_void___>,
    pub l: *const Vec_,
    pub r: *const Binary_Vec__Vec__std_multiplies_void__,
}
impl Binary_Vec__Binary_Vec__Vec__std_multiplies_void____std_plus_void__ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        l: LvalueRef<Const<Vec_>>,
        r: LvalueRef<Const<Binary_Vec__Vec__std_multiplies_void__>>,
    ) {
        let l = l.as_ptr() as *const Vec_;
        let r = r.as_ptr() as *const Binary_Vec__Vec__std_multiplies_void__;
        (&raw mut (*this).l).write(l);
        (&raw mut (*this).r).write(r);
    }
    pub unsafe fn operator_index(this: LvalueRef<Const<Self>>, mut i: usize) -> f64 {
        let this = this.as_ptr()
            as *const Binary_Vec__Binary_Vec__Vec__std_multiplies_void____std_plus_void__;
        return {
            temporary!(__tmp_8: std_plus_void_ = ZeroInitialization::zero_init());
            temporary!(__tmp_9: f64 = ZeroInitialization::zero_init());
            temporary!(__tmp_10: f64 = ZeroInitialization::zero_init());
            {
                let __object = &(*(temporary!(__tmp_8 = <std_plus_void_>::default())));
                temporary!(
                    __tmp_9 = Vec_::operator_index(LvalueRef::bind(&raw const (*(*this).l)), i,)
                );
                temporary!(
                    __tmp_10 = Binary_Vec__Vec__std_multiplies_void__::operator_index(
                        LvalueRef::bind(&raw const (*(*this).r)),
                        i,
                    )
                );
                std_plus_void_::operator_call_1_double_double(
                    LvalueRef::bind(__object),
                    RvalueRef::bind(&mut __tmp_9),
                    RvalueRef::bind(&mut __tmp_10),
                )
            }
        };
    }
}
pub unsafe fn operator_add_17(
    l: LvalueRef<Const<Expr_Vec_>>,
    r: LvalueRef<Const<Expr_Binary_Vec__Vec__std_multiplies_void___>>,
) -> Binary_Vec__Binary_Vec__Vec__std_multiplies_void____std_plus_void__ {
    let l = l.as_ptr() as *const Expr_Vec_;
    let r = r.as_ptr() as *const Expr_Binary_Vec__Vec__std_multiplies_void___;
    return {
        let mut __v: Binary_Vec__Binary_Vec__Vec__std_multiplies_void____std_plus_void__ =
            ZeroInitialization::zero_init();
        Binary_Vec__Binary_Vec__Vec__std_multiplies_void____std_plus_void__::constructor_1(
            &raw mut __v,
            LvalueRef::bind(
                (Expr_Vec_::self_(LvalueRef::bind(&raw const (*l)))).as_ptr() as *const Vec_,
            ),
            LvalueRef::bind(
                (Expr_Binary_Vec__Vec__std_multiplies_void___::self_(LvalueRef::bind(
                    &raw const (*r),
                )))
                .as_ptr() as *const Binary_Vec__Vec__std_multiplies_void__,
            ),
        );
        __v
    };
}
pub unsafe fn operator_mul_18(
    l: LvalueRef<Const<Expr_Vec_>>,
    r: LvalueRef<Const<Expr_Vec_>>,
) -> Binary_Vec__Vec__std_multiplies_void__ {
    let l = l.as_ptr() as *const Expr_Vec_;
    let r = r.as_ptr() as *const Expr_Vec_;
    return {
        let mut __v: Binary_Vec__Vec__std_multiplies_void__ = ZeroInitialization::zero_init();
        Binary_Vec__Vec__std_multiplies_void__::constructor_1(
            &raw mut __v,
            LvalueRef::bind(
                (Expr_Vec_::self_(LvalueRef::bind(&raw const (*l)))).as_ptr() as *const Vec_,
            ),
            LvalueRef::bind(
                (Expr_Vec_::self_(LvalueRef::bind(&raw const (*r)))).as_ptr() as *const Vec_,
            ),
        );
        __v
    };
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, Memberwise, MoveAssignable)]
#[virtual_delete]
#[memberwise(copy_assign)]
pub struct Registry_Entry {
    pub __vptr: VPtr<Registry_Entry_VTable>,
}
pub struct Registry_Entry_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut Registry_Entry, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut Registry_Entry),
    pub __destroy: unsafe fn(*mut Registry_Entry),
    pub describe: unsafe fn(LvalueRef<Const<Registry_Entry>>, *mut Vec<libc::c_char>),
}
impl Registry_Entry {
    const __VTABLE_0: Registry_Entry_VTable = Registry_Entry_VTable {
        __type: TypeInfo::of::<Registry_Entry>(c"N8Registry5EntryE"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        describe: |__this, __a0| pure_virtual_call(),
    };
    pub unsafe fn describe_virtual(
        this: LvalueRef<Const<Registry_Entry>>,
        __a0: *mut Vec<libc::c_char>,
    ) {
        let __f = (*(this.as_ptr() as *const Registry_Entry))
            .__vptr
            .get()
            .describe;
        __f(this, __a0)
    }
}
impl Registry_Entry {
    unsafe fn delete_virtual(__p: *mut Registry_Entry) {
        let __p = __p as *mut Registry_Entry;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Registry_Entry {
    unsafe fn destroy_virtual(this: LvalueRef<Registry_Entry>) {
        let __p = this.as_ptr() as *mut Registry_Entry;
        let __p = __p as *mut Registry_Entry;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Registry_Entry {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Registry_Entry>>) {
        let _a0 = _a0.as_ptr() as *const Registry_Entry;
        (&raw mut (*this).__vptr).write(VPtr::new(&Registry_Entry::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&Registry_Entry::__VTABLE_0));
    }
}
impl Registry_Typed_std_basic_string_char__ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        a_0: RvalueRef<i32>,
        a_1: RvalueRef<libc::c_char>,
    ) {
        let a_0 = a_0.as_ptr() as *mut i32;
        let a_1 = a_1.as_ptr() as *mut libc::c_char;
        Registry_Entry::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &Registry_Typed_std_basic_string_char__::__VTABLE_0,
        ));
        {
            temporary!(__tmp_11: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_11 = CxxAllocator::zero_init());
                throwing_basic_string_construct_19(
                    &raw mut (*this).value,
                    (*a_0) as usize,
                    *a_1,
                    LvalueRef::bind(&mut __tmp_11),
                )
            }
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
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct Registry_Typed_std_basic_string_char__ {
    pub __base: Registry_Entry,
    pub value: Vec<libc::c_char>,
}
impl Registry_Typed_std_basic_string_char__ {
    const __VTABLE_0: Registry_Entry_VTable = Registry_Entry_VTable {
        __type: TypeInfo::of::<Registry_Typed_std_basic_string_char__>(
            c"N8Registry5TypedINSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEEE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, Registry_Typed_std_basic_string_char__, __base)
                as *mut Registry_Typed_std_basic_string_char__;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Registry_Typed_std_basic_string_char__>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, Registry_Typed_std_basic_string_char__, __base)
                as *mut Registry_Typed_std_basic_string_char__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, Registry_Typed_std_basic_string_char__, __base)
                as *mut Registry_Typed_std_basic_string_char__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        describe: |__this, __a0| unsafe {
            Registry_Typed_std_basic_string_char__::describe(
                LvalueRef::bind(derived_ptr!(
                    __this.as_ptr() as *const Registry_Entry,
                    Registry_Typed_std_basic_string_char__,
                    __base
                )
                    as *const Registry_Typed_std_basic_string_char__),
                __a0,
            )
        },
    };
    pub unsafe fn describe_virtual(
        this: LvalueRef<Const<Registry_Typed_std_basic_string_char__>>,
        __a0: *mut Vec<libc::c_char>,
    ) {
        Registry_Entry::describe_virtual(
            LvalueRef::bind(base_ptr!(
                this.as_ptr() as *const Registry_Typed_std_basic_string_char__,
                __base
            ) as *const Registry_Entry),
            __a0,
        )
    }
}
impl Registry_Typed_std_basic_string_char__ {
    unsafe fn delete_virtual(__p: *mut Registry_Typed_std_basic_string_char__) {
        let __p = base_ptr!(__p, __base) as *mut Registry_Entry;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Registry_Typed_std_basic_string_char__ {
    unsafe fn destroy_virtual(this: LvalueRef<Registry_Typed_std_basic_string_char__>) {
        let __p = this.as_ptr() as *mut Registry_Typed_std_basic_string_char__;
        let __p = base_ptr!(__p, __base) as *mut Registry_Entry;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Registry_Typed_std_basic_string_char__ {
    pub unsafe fn describe(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *const Registry_Typed_std_basic_string_char__;
        let mut os: Stream = Stream::from_bytes(Vec::new(), Stream::OUT);
        let _dtor_os = DestroyGuard::new(&raw mut os);
        {
            {
                {
                    (os).put(
                        ((::std::mem::size_of::<Vec<libc::c_char>>() as usize)
                            .wrapping_rem(1000_usize) as usize)
                            .wrapping_mul(0_usize) as u64,
                    );
                };
                {
                    (os).put(':' as libc::c_char);
                }
            };
            {
                (os).put_str(&string_bytes(&(*this).value));
            }
        };
        __return.write(bytes_to_string((os).contents().to_vec()));
        return;
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<Registry_Typed_std_basic_string_char__>>,
    ) {
        let _a0 = _a0.as_ptr() as *const Registry_Typed_std_basic_string_char__;
        Registry_Entry::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &Registry_Typed_std_basic_string_char__::__VTABLE_0,
        ));
        (&raw mut (*this).value).write(((*_a0).value).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
            }
        });
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<Registry_Typed_std_basic_string_char__>,
    ) {
        let _a0 = _a0.as_ptr() as *mut Registry_Typed_std_basic_string_char__;
        Registry_Entry::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &Registry_Typed_std_basic_string_char__::__VTABLE_0,
        ));
        (&raw mut (*this).value).write(std::mem::replace(&mut (*_a0).value, vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
            }
        });
    }
}
impl Registry_Typed_int_ {
    pub unsafe fn constructor_1_1(this: *mut Self, a: RvalueRef<i32>) {
        let a = a.as_ptr() as *mut i32;
        Registry_Entry::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Registry_Typed_int_::__VTABLE_0));
        (&raw mut (*this).value).write(*a);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct Registry_Typed_int_ {
    pub __base: Registry_Entry,
    pub value: i32,
}
impl Registry_Typed_int_ {
    const __VTABLE_0: Registry_Entry_VTable = Registry_Entry_VTable {
        __type: TypeInfo::of::<Registry_Typed_int_>(c"N8Registry5TypedIiEE"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, Registry_Typed_int_, __base) as *mut Registry_Typed_int_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Registry_Typed_int_>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, Registry_Typed_int_, __base) as *mut Registry_Typed_int_;
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, Registry_Typed_int_, __base) as *mut Registry_Typed_int_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        describe: |__this, __a0| unsafe {
            Registry_Typed_int_::describe(
                LvalueRef::bind(derived_ptr!(
                    __this.as_ptr() as *const Registry_Entry,
                    Registry_Typed_int_,
                    __base
                ) as *const Registry_Typed_int_),
                __a0,
            )
        },
    };
    pub unsafe fn describe_virtual(
        this: LvalueRef<Const<Registry_Typed_int_>>,
        __a0: *mut Vec<libc::c_char>,
    ) {
        Registry_Entry::describe_virtual(
            LvalueRef::bind(
                base_ptr!(this.as_ptr() as *const Registry_Typed_int_, __base)
                    as *const Registry_Entry,
            ),
            __a0,
        )
    }
}
impl Registry_Typed_int_ {
    unsafe fn delete_virtual(__p: *mut Registry_Typed_int_) {
        let __p = base_ptr!(__p, __base) as *mut Registry_Entry;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Registry_Typed_int_ {
    unsafe fn destroy_virtual(this: LvalueRef<Registry_Typed_int_>) {
        let __p = this.as_ptr() as *mut Registry_Typed_int_;
        let __p = base_ptr!(__p, __base) as *mut Registry_Entry;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Registry_Typed_int_ {
    pub unsafe fn describe(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *const Registry_Typed_int_;
        let mut os: Stream = Stream::from_bytes(Vec::new(), Stream::OUT);
        let _dtor_os = DestroyGuard::new(&raw mut os);
        {
            {
                {
                    (os).put(
                        ((::std::mem::size_of::<i32>() as usize).wrapping_rem(1000_usize) as usize)
                            .wrapping_mul(0_usize) as u64,
                    );
                };
                {
                    (os).put(':' as libc::c_char);
                }
            };
            {
                (os).put((*this).value);
            }
        };
        __return.write(bytes_to_string((os).contents().to_vec()));
        return;
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<Registry_Typed_int_>>) {
        let _a0 = _a0.as_ptr() as *const Registry_Typed_int_;
        Registry_Entry::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Registry_Typed_int_::__VTABLE_0));
        (&raw mut (*this).value).write((*_a0).value);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<Registry_Typed_int_>) {
        let _a0 = _a0.as_ptr() as *mut Registry_Typed_int_;
        Registry_Entry::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Registry_Typed_int_::__VTABLE_0));
        (&raw mut (*this).value).write((*_a0).value);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct Registry_Typed_double_ {
    pub __base: Registry_Entry,
    pub value: f64,
}
impl Registry_Typed_double_ {
    const __VTABLE_0: Registry_Entry_VTable = Registry_Entry_VTable {
        __type: TypeInfo::of::<Registry_Typed_double_>(c"N8Registry5TypedIdEE"),
        __cast: |__this, __type| unsafe {
            let __p =
                derived_ptr!(__this, Registry_Typed_double_, __base) as *mut Registry_Typed_double_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Registry_Typed_double_>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p =
                derived_ptr!(__this, Registry_Typed_double_, __base) as *mut Registry_Typed_double_;
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p =
                derived_ptr!(__this, Registry_Typed_double_, __base) as *mut Registry_Typed_double_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        describe: |__this, __a0| unsafe {
            Registry_Typed_double_::describe(
                LvalueRef::bind(derived_ptr!(
                    __this.as_ptr() as *const Registry_Entry,
                    Registry_Typed_double_,
                    __base
                ) as *const Registry_Typed_double_),
                __a0,
            )
        },
    };
    pub unsafe fn describe_virtual(
        this: LvalueRef<Const<Registry_Typed_double_>>,
        __a0: *mut Vec<libc::c_char>,
    ) {
        Registry_Entry::describe_virtual(
            LvalueRef::bind(
                base_ptr!(this.as_ptr() as *const Registry_Typed_double_, __base)
                    as *const Registry_Entry,
            ),
            __a0,
        )
    }
}
impl Registry_Typed_double_ {
    unsafe fn delete_virtual(__p: *mut Registry_Typed_double_) {
        let __p = base_ptr!(__p, __base) as *mut Registry_Entry;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Registry_Typed_double_ {
    unsafe fn destroy_virtual(this: LvalueRef<Registry_Typed_double_>) {
        let __p = this.as_ptr() as *mut Registry_Typed_double_;
        let __p = base_ptr!(__p, __base) as *mut Registry_Entry;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Registry_Typed_double_ {
    pub unsafe fn describe(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *const Registry_Typed_double_;
        let mut os: Stream = Stream::from_bytes(Vec::new(), Stream::OUT);
        let _dtor_os = DestroyGuard::new(&raw mut os);
        {
            {
                {
                    (os).put(
                        ((::std::mem::size_of::<f64>() as usize).wrapping_rem(1000_usize) as usize)
                            .wrapping_mul(0_usize) as u64,
                    );
                };
                {
                    (os).put(':' as libc::c_char);
                }
            };
            {
                (os).put((*this).value);
            }
        };
        __return.write(bytes_to_string((os).contents().to_vec()));
        return;
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<Registry_Typed_double_>>) {
        let _a0 = _a0.as_ptr() as *const Registry_Typed_double_;
        Registry_Entry::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Registry_Typed_double_::__VTABLE_0));
        (&raw mut (*this).value).write((*_a0).value);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<Registry_Typed_double_>) {
        let _a0 = _a0.as_ptr() as *mut Registry_Typed_double_;
        Registry_Entry::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Registry_Typed_double_::__VTABLE_0));
        (&raw mut (*this).value).write((*_a0).value);
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct Registry { entries_ : std_unordered_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____ , }
impl Registry {
    pub unsafe fn constructor_1(this: *mut Self) {
        std_unordered_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____::constructor_1(&raw mut (*this).entries_) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).entries_));
            }
        });
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Registry>) {
        let _a0 = _a0.as_ptr() as *mut Registry;
        std_unordered_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____::constructor_4(&raw mut (*this).entries_, RvalueRef::bind(& mut ( * _a0 ) . entries_ )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).entries_));
            }
        });
    }
    pub unsafe fn emplace_1_class_std_basic_string_char__int_char(
        this: LvalueRef<Self>,
        a_0: RvalueRef<i32>,
        a_1: RvalueRef<libc::c_char>,
    ) -> LvalueRef<Vec<libc::c_char>> {
        let this = this.as_ptr() as *mut Registry;
        let a_0 = a_0.as_ptr() as *mut i32;
        let a_1 = a_1.as_ptr() as *mut libc::c_char;
        object!(e,  std_unique_ptr_Registry_Typed_std_basic_string_char____std_default_delete_Registry_Typed_std_basic_string_char____  , |e| make_unique_15 ( e , RvalueRef ::bind ( a_0 ) , RvalueRef ::bind ( a_1 ) , ) );
        let ref_ : *mut Vec<libc::c_char> = & mut ( * std_unique_ptr_Registry_Typed_std_basic_string_char____std_default_delete_Registry_Typed_std_basic_string_char____ :: operator_arrow ( LvalueRef::bind(&raw const e ) , ) ) . value ;
        {
            temporary!(__tmp_12: std_type_index = ZeroInitialization::zero_init());
            std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__ :: operator_assign_12_struct_Registry_Typed_class_std_basic_string_char____struct_std_default_delete_struct_Registry_Typed_class_std_basic_string_char_____ ( LvalueRef::bind(&raw mut ( * ((  { let __object = &raw mut ( * this ) . entries_ ; temporary!(__tmp_12, std_type_index::constructor_1(&raw mut __tmp_12, LvalueRef::bind( (type_info_of_20 ( c"NSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE" .as_ptr() , ) ).as_ptr() as *const std_type_info   )) ); std_unordered_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____ :: operator_index_4 ( LvalueRef::bind(__object) , RvalueRef ::bind ( & mut __tmp_12 ) , ) }   ).as_ptr() as *mut std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__ ) ) ) , RvalueRef ::bind ( & mut e ) , )
        };
        return LvalueRef::bind(ref_);
    }
    pub unsafe fn emplace_1_int_int(this: LvalueRef<Self>, a: RvalueRef<i32>) -> LvalueRef<i32> {
        let this = this.as_ptr() as *mut Registry;
        let a = a.as_ptr() as *mut i32;
        object!(
            e,
            std_unique_ptr_Registry_Typed_int___std_default_delete_Registry_Typed_int___,
            |e| make_unique_16(e, RvalueRef::bind(a),)
        );
        let ref_ : *mut i32 = & mut ( * std_unique_ptr_Registry_Typed_int___std_default_delete_Registry_Typed_int___ :: operator_arrow ( LvalueRef::bind(&raw const e ) , ) ) . value ;
        {
            temporary!(__tmp_13: std_type_index = ZeroInitialization::zero_init());
            std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__ :: operator_assign_12_struct_Registry_Typed_int__struct_std_default_delete_struct_Registry_Typed_int___ ( LvalueRef::bind(&raw mut ( * ((  { let __object = &raw mut ( * this ) . entries_ ; temporary!(__tmp_13, std_type_index::constructor_1(&raw mut __tmp_13, LvalueRef::bind( (type_info_of_20 ( c"i" .as_ptr() , ) ).as_ptr() as *const std_type_info   )) ); std_unordered_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____ :: operator_index_4 ( LvalueRef::bind(__object) , RvalueRef ::bind ( & mut __tmp_13 ) , ) }   ).as_ptr() as *mut std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__ ) ) ) , RvalueRef ::bind ( & mut e ) , )
        };
        return LvalueRef::bind(ref_);
    }
    pub unsafe fn get_2_class_std_basic_string_char_(
        this: LvalueRef<Self>,
    ) -> LvalueRef<Vec<libc::c_char>> {
        let this = this.as_ptr() as *mut Registry;
        let mut it : std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ = { temporary!(__tmp_14: std_type_index = ZeroInitialization::zero_init());  { let __object = &raw mut ( * this ) . entries_ . __base ; temporary!(__tmp_14, std_type_index::constructor_1(&raw mut __tmp_14, LvalueRef::bind( (type_info_of_20 ( c"NSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE" .as_ptr() , ) ).as_ptr() as *const std_type_info   )) ); std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::find_60 ( LvalueRef::bind(__object) , LvalueRef ::bind ( & mut __tmp_14 ) , ) }   } ;
        if {
            temporary!(__tmp_15: std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ = ZeroInitialization::zero_init());
            {
                let _a: *const std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_  = & it ;
                temporary!(__tmp_15 = std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::end_24 ( LvalueRef::bind(&raw mut ( * this ) . entries_ . __base ) , ) );
                operator_eq_10(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_15))
            }
        } {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_out_of_range =
                        Box::leak(Box::new(<std_out_of_range>::zero_init()));
                    std_out_of_range::constructor_2(__p, c"no such entry".as_ptr());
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
        return LvalueRef ::bind ( & mut ( * ((dynamic_cast_or_throw_21 ( LvalueRef ::bind ( & mut ( * ((std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__ :: operator_deref ( LvalueRef::bind(&raw const (  * std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ :: operator_arrow ( LvalueRef::bind(&raw const it ) , )   ).1 ) , ) ).as_ptr() as *mut Registry_Entry ) ) ) , ) ).as_ptr() as *mut Registry_Typed_std_basic_string_char__ ) ) . value ) ;
    }
    pub unsafe fn get_2_int(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = this.as_ptr() as *mut Registry;
        let mut it : std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ = { temporary!(__tmp_16: std_type_index = ZeroInitialization::zero_init());  { let __object = &raw mut ( * this ) . entries_ . __base ; temporary!(__tmp_16, std_type_index::constructor_1(&raw mut __tmp_16, LvalueRef::bind( (type_info_of_20 ( c"i" .as_ptr() , ) ).as_ptr() as *const std_type_info   )) ); std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::find_60 ( LvalueRef::bind(__object) , LvalueRef ::bind ( & mut __tmp_16 ) , ) }   } ;
        if {
            temporary!(__tmp_17: std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ = ZeroInitialization::zero_init());
            {
                let _a: *const std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_  = & it ;
                temporary!(__tmp_17 = std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::end_24 ( LvalueRef::bind(&raw mut ( * this ) . entries_ . __base ) , ) );
                operator_eq_10(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_17))
            }
        } {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_out_of_range =
                        Box::leak(Box::new(<std_out_of_range>::zero_init()));
                    std_out_of_range::constructor_2(__p, c"no such entry".as_ptr());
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
        return LvalueRef ::bind ( & mut ( * ((dynamic_cast_or_throw_22 ( LvalueRef ::bind ( & mut ( * ((std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__ :: operator_deref ( LvalueRef::bind(&raw const (  * std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ :: operator_arrow ( LvalueRef::bind(&raw const it ) , )   ).1 ) , ) ).as_ptr() as *mut Registry_Entry ) ) ) , ) ).as_ptr() as *mut Registry_Typed_int_ ) ) . value ) ;
    }
    pub unsafe fn get_2_double(this: LvalueRef<Self>) -> LvalueRef<f64> {
        let this = this.as_ptr() as *mut Registry;
        let mut it : std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ = { temporary!(__tmp_18: std_type_index = ZeroInitialization::zero_init());  { let __object = &raw mut ( * this ) . entries_ . __base ; temporary!(__tmp_18, std_type_index::constructor_1(&raw mut __tmp_18, LvalueRef::bind( (type_info_of_20 ( c"d" .as_ptr() , ) ).as_ptr() as *const std_type_info   )) ); std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::find_60 ( LvalueRef::bind(__object) , LvalueRef ::bind ( & mut __tmp_18 ) , ) }   } ;
        if {
            temporary!(__tmp_19: std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ = ZeroInitialization::zero_init());
            {
                let _a: *const std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_  = & it ;
                temporary!(__tmp_19 = std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::end_24 ( LvalueRef::bind(&raw mut ( * this ) . entries_ . __base ) , ) );
                operator_eq_10(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_19))
            }
        } {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_out_of_range =
                        Box::leak(Box::new(<std_out_of_range>::zero_init()));
                    std_out_of_range::constructor_2(__p, c"no such entry".as_ptr());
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
        return LvalueRef ::bind ( & mut ( * ((dynamic_cast_or_throw_23 ( LvalueRef ::bind ( & mut ( * ((std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__ :: operator_deref ( LvalueRef::bind(&raw const (  * std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ :: operator_arrow ( LvalueRef::bind(&raw const it ) , )   ).1 ) , ) ).as_ptr() as *mut Registry_Entry ) ) ) , ) ).as_ptr() as *mut Registry_Typed_double_ ) ) . value ) ;
    }
    pub unsafe fn describe_3_int(this: LvalueRef<Self>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *mut Registry;
        {
            temporary!(__tmp_20: std_type_index = ZeroInitialization::zero_init());
            Registry_Entry::describe_virtual ( LvalueRef::bind(&raw const ( * ( std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__ :: operator_arrow ( LvalueRef::bind(&raw const ( * ((  { let __object = &raw mut ( * this ) . entries_ ; temporary!(__tmp_20, std_type_index::constructor_1(&raw mut __tmp_20, LvalueRef::bind( (type_info_of_20 ( c"i" .as_ptr() , ) ).as_ptr() as *const std_type_info   )) ); std_unordered_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____::at_5 ( LvalueRef::bind(__object) , LvalueRef ::bind ( & mut __tmp_20 ) , ) }   ).as_ptr() as *mut std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__ ) ) ) , ) ) .cast_const() ) ) , __return , )
        };
        return;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct Widget {
    impl__: std_unique_ptr_Widget_Impl__std_default_delete_Widget_Impl__,
}
impl Widget {
    pub unsafe fn constructor_1(this: *mut Self) {
        std_unique_ptr_Widget_Impl__std_default_delete_Widget_Impl__::constructor_3_1(
            &raw mut (*this).impl__,
            Box::leak(Box::<Widget_Impl>::new(<Widget_Impl>::default())) as *mut Widget_Impl,
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).impl__));
            }
        });
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: RvalueRef<Widget>) {
        let _a0 = _a0.as_ptr() as *mut Widget;
        std_unique_ptr_Widget_Impl__std_default_delete_Widget_Impl__::constructor_6(
            &raw mut (*this).impl__,
            RvalueRef::bind(&mut (*_a0).impl__),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).impl__));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Widget_Impl {
    pub count: i32,
}
impl Widget_Impl {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Widget_Impl {
    fn default() -> Self {
        unsafe { Widget_Impl { count: 40 } }
    }
}
impl Destructible for Widget {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Widget;
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).impl__));
    }
}
impl Widget {
    pub unsafe fn poke(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut Widget;
        return *(*std_unique_ptr_Widget_Impl__std_default_delete_Widget_Impl__::operator_arrow(
            LvalueRef::bind(&raw const (*this).impl__),
        ))
        .count
        .prefix_inc();
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut base: i32 = 10;
    let mut tag: Vec<libc::c_char> = std::slice::from_raw_parts(
        c"t".as_ptr(),
        (0..).take_while(|&i| *(c"t".as_ptr()).add(i) != 0).count() + 1,
    )
    .to_vec();
    let _dtor_tag = DestroyGuard::new(&raw mut tag);
    object!(f, InplaceFunction_int__int___48_, |f| {
        temporary!(__tmp_21: FnPtr<fn(i32 ,) -> i32 > = ZeroInitialization::zero_init());
        InplaceFunction_int__int___48_::constructor_2_1(
            f,
            RvalueRef::bind(temporary!(
                __tmp_21 = lambda!(
                    {
                        let base: *mut i32 = &mut base;
                    },
                    |mut x: i32| -> i32 {
                        return {
                            (*base) += x;
                            *base
                        };
                    }
                )
            )),
        )
    });
    object!(g, InplaceFunction_int__int___48_, |g| {
        temporary!(__tmp_22: FnPtr<fn(i32 ,) -> i32 > = ZeroInitialization::zero_init());
        InplaceFunction_int__int___48_::constructor_2_2(
            g,
            RvalueRef::bind(temporary!(
                __tmp_22 = lambda!(
                    {
                        let tag: Vec<libc::c_char> = (tag).clone();
                    },
                    |mut x: i32| -> i32 {
                        return (x) * (((tag).len() - 1) as i32);
                    }
                )
            )),
        )
    });
    object!(
        h,
        InplaceFunction_int__int___48_::constructor_3(LvalueRef::bind(&g))
    );
    libc::printf(
        c"%d %d ".as_ptr() as *const libc::c_char,
        InplaceFunction_int__int___48_::operator_call(LvalueRef::bind(&raw mut f), 1),
        InplaceFunction_int__int___48_::operator_call(LvalueRef::bind(&raw mut h), 7),
    );
    {
        temporary!(__tmp_23: InplaceFunction_int__int___48_ = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_23,
                InplaceFunction_int__int___48_::constructor_3(
                    &raw mut __tmp_23,
                    LvalueRef::bind(&h)
                )
            );
            InplaceFunction_int__int___48_::copy_assign(
                LvalueRef::bind(&raw mut f),
                ParameterObject::bind(&mut __tmp_23),
            )
        }
    };
    {
        temporary!(__tmp_24: InplaceFunction_void_____32_ = ZeroInitialization::zero_init());
        libc::printf(
            c"%d %d\n".as_ptr() as *const libc::c_char,
            InplaceFunction_int__int___48_::operator_call(LvalueRef::bind(&raw mut f), 9),
            InplaceFunction_void_____32_::to_bool(LvalueRef::bind(
                &(*(temporary!(__tmp_24 = <InplaceFunction_void_____32_>::default()))),
            )) as i32,
        )
    };
    object!(a, Task, |a| {
        temporary!(__tmp_25: Vec<libc::c_char> = ZeroInitialization::zero_init());
        Task::constructor_1(
            a,
            ParameterObject::bind(temporary!(
                __tmp_25 = std::slice::from_raw_parts(
                    c"a".as_ptr(),
                    (0..).take_while(|&i| *(c"a".as_ptr()).add(i) != 0).count() + 1
                )
                .to_vec()
            )),
            1,
        )
    });
    object!(c, Task, |c| {
        temporary!(__tmp_26: Vec<libc::c_char> = ZeroInitialization::zero_init());
        Task::constructor_1(
            c,
            ParameterObject::bind(temporary!(
                __tmp_26 = std::slice::from_raw_parts(
                    c"c".as_ptr(),
                    (0..).take_while(|&i| *(c"c".as_ptr()).add(i) != 0).count() + 1
                )
                .to_vec()
            )),
            3,
        )
    });
    {
        object!(list, TaskList::constructor_1());
        TaskList::push(LvalueRef::bind(&raw mut list), LvalueRef::bind(&mut a));
        object!(b, Task, |b| {
            temporary!(__tmp_27: Vec<libc::c_char> = ZeroInitialization::zero_init());
            Task::constructor_1(
                b,
                ParameterObject::bind(temporary!(
                    __tmp_27 = std::slice::from_raw_parts(
                        c"b".as_ptr(),
                        (0..).take_while(|&i| *(c"b".as_ptr()).add(i) != 0).count() + 1
                    )
                    .to_vec()
                )),
                2,
            )
        });
        TaskList::push(LvalueRef::bind(&raw mut list), LvalueRef::bind(&mut b));
        TaskList::push(LvalueRef::bind(&raw mut list), LvalueRef::bind(&mut c));
        {
            let mut __begin1: TaskList_iterator = TaskList::begin(LvalueRef::bind(&raw mut list));
            let mut __end1: TaskList_iterator = TaskList::end(LvalueRef::bind(&raw mut list));
            'loop_: while TaskList_iterator::operator_ne(
                LvalueRef::bind(&raw const __begin1),
                __end1,
            ) {
                'for_body: {
                    let t: *mut Task = &mut (*((TaskList_iterator::operator_deref(LvalueRef::bind(
                        &raw const __begin1,
                    )))
                    .as_ptr() as *mut Task));
                    libc::printf(c"%s".as_ptr() as *const libc::c_char, ((*t).name).as_ptr());
                }
                TaskList_iterator::operator_inc_3(LvalueRef::bind(&raw mut __begin1));
            }
        }
        Hook::unlink(LvalueRef::bind(&raw mut b.__base));
        {
            temporary!(__tmp_28: TaskList_iterator = ZeroInitialization::zero_init());
            libc::printf(
                c" %td %s\n".as_ptr() as *const libc::c_char,
                {
                    let _first: TaskList_iterator = TaskList::begin(LvalueRef::bind(&raw mut list));
                    let _last: TaskList_iterator = TaskList::end(LvalueRef::bind(&raw mut list));
                    distance_24(_first, _last)
                },
                ((*TaskList_iterator::operator_arrow(LvalueRef::bind(
                    &(*(temporary!(
                        __tmp_28 =
                            prev_25(TaskList::end(LvalueRef::bind(&raw mut list),), 1_isize,)
                    ))),
                )))
                .name)
                    .as_ptr(),
            )
        };
        Hook::unlink(LvalueRef::bind(&raw mut a.__base));
        Hook::unlink(LvalueRef::bind(&raw mut c.__base));
    }
    object!(x, Vec_, |x| {
        temporary!(__tmp_30: [ f64 ; 3] = ZeroInitialization::zero_init());
        temporary!(__tmp_29: CxxInitializerList<f64> = ZeroInitialization::zero_init());
        Vec_::constructor_1(
            x,
            ParameterObject::bind(temporary!(
                __tmp_29 = CxxInitializerList::new(
                    temporary!(__tmp_30 = [1_f64, 2_f64, 3_f64,]) as *const f64,
                    3
                )
            )),
        )
    });
    object!(y, Vec_, |y| {
        temporary!(__tmp_32: [ f64 ; 3] = ZeroInitialization::zero_init());
        temporary!(__tmp_31: CxxInitializerList<f64> = ZeroInitialization::zero_init());
        Vec_::constructor_1(
            y,
            ParameterObject::bind(temporary!(
                __tmp_31 = CxxInitializerList::new(
                    temporary!(__tmp_32 = [4_f64, 5_f64, 6_f64,]) as *const f64,
                    3
                )
            )),
        )
    });
    object!(z, Vec_, |z| {
        temporary!(__tmp_34: Binary_Vec__Vec__std_multiplies_void__ = ZeroInitialization::zero_init());
        temporary!(__tmp_33: Binary_Vec__Binary_Vec__Vec__std_multiplies_void____std_plus_void__ = ZeroInitialization::zero_init());
        Vec_::constructor_2_1(z, LvalueRef::bind(& (*(&raw const ( * (temporary!(__tmp_33 =   { let _l: *const Expr_Vec_  = & (*(&raw const x . __base ).cast_mut().cast::<Expr_Vec_ >()) ; let _r: *const Expr_Binary_Vec__Vec__std_multiplies_void___  = & (*(&raw const ( * (temporary!(__tmp_34 =   { let _l: *const Expr_Vec_  = & (*(&raw const y . __base ).cast_mut().cast::<Expr_Vec_ >()) ; operator_mul_18 ( LvalueRef ::bind ( _l ) , LvalueRef ::bind ( & (*(&raw const x . __base ).cast_mut().cast::<Expr_Vec_ >()) ) , ) }   ) ) ) . __base ).cast_mut().cast::<Expr_Binary_Vec__Vec__std_multiplies_void___ >()) ; operator_add_17 ( LvalueRef ::bind ( _l ) , LvalueRef ::bind ( _r ) , ) }   ) ) ) . __base ).cast_mut().cast::<Expr_Binary_Vec__Binary_Vec__Vec__std_multiplies_void____std_plus_void___ >()) ))
    });
    libc::printf(
        c"%.0f %.0f %.0f\n".as_ptr() as *const libc::c_char,
        Vec_::operator_index(LvalueRef::bind(&raw const z), 0_usize),
        Vec_::operator_index(LvalueRef::bind(&raw const z), 1_usize),
        Vec_::operator_index(LvalueRef::bind(&raw const z), 2_usize),
    );
    object!(r, Registry::constructor_1());
    {
        temporary!(__tmp_35: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_36: libc::c_char = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_35 = 3);
            temporary!(__tmp_36 = 'q' as libc::c_char);
            Registry::emplace_1_class_std_basic_string_char__int_char(
                LvalueRef::bind(&raw mut r),
                RvalueRef::bind(&mut __tmp_35),
                RvalueRef::bind(&mut __tmp_36),
            )
        }
    };
    {
        temporary!(__tmp_37: i32 = ZeroInitialization::zero_init());
        (*(({
            temporary!(__tmp_37 = 5);
            Registry::emplace_1_int_int(LvalueRef::bind(&raw mut r), RvalueRef::bind(&mut __tmp_37))
        })
        .as_ptr() as *mut i32)) += 2
    };
    {
        temporary!(__tmp_38: Vec<libc::c_char> = ZeroInitialization::zero_init());
        libc::printf(
            c"%s %d %s\n".as_ptr() as *const libc::c_char,
            (*((Registry::get_2_class_std_basic_string_char_(LvalueRef::bind(&raw mut r))).as_ptr()
                as *mut Vec<libc::c_char>))
                .as_ptr(),
            *((Registry::get_2_int(LvalueRef::bind(&raw mut r))).as_ptr() as *mut i32),
            (*temporary!(
                __tmp_38,
                Registry::describe_3_int(LvalueRef::bind(&raw mut r), &raw mut __tmp_38,)
            ))
            .as_ptr(),
        )
    };
    match ::libcc2rs::catch::<()>(&["St11logic_error"], || unsafe {
        Registry::get_2_double(LvalueRef::bind(&raw mut r));
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_logic_error>("St11logic_error") {
                let e: *const std_logic_error = __thrown;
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
    object!(w, Widget::constructor_1());
    Widget::poke(LvalueRef::bind(&raw mut w));
    object!(w2, Widget::constructor_2(RvalueRef::bind(&mut w)));
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        Widget::poke(LvalueRef::bind(&raw mut w2)),
    );
    0
}
pub unsafe fn advance_by_26(
    it: LvalueRef<TaskList_iterator>,
    mut n: i64,
    mut _a2: BidirectionalIteratorTag,
) {
    let it = it.as_ptr() as *mut TaskList_iterator;
    'loop_: while (n) > (0_i64) {
        'for_body: {
            TaskList_iterator::operator_inc_3(LvalueRef::bind(&raw mut (*it)));
        }
        n.prefix_dec();
    }
    'loop_: while (n) < (0_i64) {
        'for_body: {
            TaskList_iterator::operator_dec(LvalueRef::bind(&raw mut (*it)));
        }
        n.prefix_inc();
    }
}
pub unsafe fn advance_27(it: LvalueRef<TaskList_iterator>, mut n: i64) {
    let it = it.as_ptr() as *mut TaskList_iterator;
    advance_by_26(LvalueRef::bind(it), n, BidirectionalIteratorTag);
}
pub unsafe fn distance_between_28(
    mut first: TaskList_iterator,
    mut last: TaskList_iterator,
    mut _a2: InputIteratorTag,
) -> isize {
    let mut n: isize = 0_isize;
    'loop_: while TaskList_iterator::operator_ne(LvalueRef::bind(&raw const first), last) {
        'for_body: {
            n.prefix_inc();
        }
        TaskList_iterator::operator_inc_3(LvalueRef::bind(&raw mut first));
    }
    return n;
}
pub unsafe fn distance_24(mut first: TaskList_iterator, mut last: TaskList_iterator) -> isize {
    return distance_between_28(first, last, InputIteratorTag);
}
pub unsafe fn prev_25(mut it: TaskList_iterator, mut n: isize) -> TaskList_iterator {
    advance_27(LvalueRef::bind(&mut it), -n as i64);
    return it;
}
pub unsafe fn allocator_max_size_29(_a0: LvalueRef<Const<CxxAllocator<f64>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<f64>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<f64>() as u64) as usize;
}
pub unsafe fn allocator_construct_30(
    _a0: LvalueRef<CxxAllocator<f64>>,
    mut object: *mut f64,
    args: LvalueRef<Const<f64>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<f64>;
    let args = args.as_ptr() as *const f64;
    {
        let __p: *mut f64 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_31(_a0: LvalueRef<CxxAllocator<f64>>, mut object: *mut f64) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<f64>;
    {
        let __p: *mut f64 = (object as *mut ::libc::c_void).cast();
        (__p).write(0_f64);
        __p
    };
}
pub unsafe fn allocator_construct_32(
    _a0: LvalueRef<CxxAllocator<f64>>,
    mut object: *mut f64,
    args: RvalueRef<f64>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<f64>;
    let args = args.as_ptr() as *mut f64;
    {
        let __p: *mut f64 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_destroy_33(_a0: LvalueRef<CxxAllocator<f64>>, mut object: *mut f64) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<f64>;
}
pub unsafe fn throwing_allocator_allocate_34(
    self_: LvalueRef<CxxAllocator<f64>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut f64 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<f64>;
    if (n)
        > ((9223372036854775807_usize as u64).wrapping_div(::std::mem::size_of::<f64>() as u64)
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
        > ((((1_usize) << (47)) as u64).wrapping_div(::std::mem::size_of::<f64>() as u64) as usize)
    {
        throwing___throw_bad_alloc_35();
    }
    return <CxxAllocator<f64> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn type_info_of_20(mut name: *const libc::c_char) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        throwing___throw_bad_typeid_38();
    }
    {
        let mut node: *mut Node_36 = *std::cell::LazyCell::force_mut(&mut *&raw mut first_37);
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
    (*std::cell::LazyCell::force_mut(&mut *&raw mut first_37)) = {
        let __p: *mut Node_36 = Box::leak(Box::new(<Node_36>::zero_init()));
        {
            std_type_info::constructor_1(&raw mut (*__p).info, name);
            (&raw mut (*__p).next).write(*std::cell::LazyCell::force_mut(&mut *&raw mut first_37));
        };
        __p
    };
    return LvalueRef::bind(&(*(*std::cell::LazyCell::force_mut(&mut *&raw mut first_37))).info);
}
pub unsafe fn dynamic_cast_or_throw_21(
    object: LvalueRef<Registry_Entry>,
) -> LvalueRef<Registry_Typed_std_basic_string_char__> {
    let object = object.as_ptr() as *mut Registry_Entry;
    {
        let mut p: *mut Registry_Typed_std_basic_string_char__ = {
            let __p = object;
            if __p.is_null() {
                std::ptr::null_mut()
            } else {
                let __p = __p as *mut Registry_Entry;
                let __f = (*__p).__vptr.get().__cast;
                __f(
                    __p,
                    ::std::any::TypeId::of::<Registry_Typed_std_basic_string_char__>(),
                ) as *mut Registry_Typed_std_basic_string_char__
            }
        };
        if !(p).is_null() {
            return LvalueRef::bind(&mut (*p));
        }
    }
    throwing___throw_bad_cast_39();
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn dynamic_cast_or_throw_22(
    object: LvalueRef<Registry_Entry>,
) -> LvalueRef<Registry_Typed_int_> {
    let object = object.as_ptr() as *mut Registry_Entry;
    {
        let mut p: *mut Registry_Typed_int_ = {
            let __p = object;
            if __p.is_null() {
                std::ptr::null_mut()
            } else {
                let __p = __p as *mut Registry_Entry;
                let __f = (*__p).__vptr.get().__cast;
                __f(__p, ::std::any::TypeId::of::<Registry_Typed_int_>())
                    as *mut Registry_Typed_int_
            }
        };
        if !(p).is_null() {
            return LvalueRef::bind(&mut (*p));
        }
    }
    throwing___throw_bad_cast_39();
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn dynamic_cast_or_throw_23(
    object: LvalueRef<Registry_Entry>,
) -> LvalueRef<Registry_Typed_double_> {
    let object = object.as_ptr() as *mut Registry_Entry;
    {
        let mut p: *mut Registry_Typed_double_ = {
            let __p = object;
            if __p.is_null() {
                std::ptr::null_mut()
            } else {
                let __p = __p as *mut Registry_Entry;
                let __f = (*__p).__vptr.get().__cast;
                __f(__p, ::std::any::TypeId::of::<Registry_Typed_double_>())
                    as *mut Registry_Typed_double_
            }
        };
        if !(p).is_null() {
            return LvalueRef::bind(&mut (*p));
        }
    }
    throwing___throw_bad_cast_39();
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn throwing___throw_length_error_40(mut what: *const libc::c_char) {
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
pub unsafe fn throwing___throw_out_of_range_13(mut what: *const libc::c_char) {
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
pub unsafe fn throwing___throw_bad_alloc_35() {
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
pub unsafe fn throwing___throw_bad_array_new_length_41() {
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
pub unsafe fn checked_array_size_12(mut n: usize) -> usize {
    if (n)
        > (((-1_i32 as usize) as u64)
            .wrapping_div(::std::mem::size_of::<*mut std___cpp2rust_hash_link>() as u64)
            as usize)
    {
        throwing___throw_bad_array_new_length_41();
    }
    if (((n as u64).wrapping_mul(::std::mem::size_of::<*mut std___cpp2rust_hash_link>() as u64))
        >> (47))
        != (0_u64)
    {
        throwing___throw_bad_alloc_35();
    }
    return n;
}
pub unsafe fn throwing___throw_bad_cast_39() {
    ::libcc2rs::throw_unsafe(
        {
            let __p: *mut std_bad_cast = Box::leak(Box::new(<std_bad_cast>::zero_init()));
            std_bad_cast::constructor_1(__p);
            __p
        },
        "std::bad_cast",
        [
            ("St8bad_cast", |__p| Box::new(__p)),
            ("St9exception", |__p| {
                Box::new(base_ptr!(__p, __base) as *mut std_exception)
            }),
        ],
    );
}
pub unsafe fn throwing___throw_bad_typeid_38() {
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
pub unsafe fn allocator_operator_EqualEqual_42(
    _a0: LvalueRef<Const<CxxAllocator<f64>>>,
    _a1: LvalueRef<Const<CxxAllocator<f64>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<f64>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<f64>;
    return true;
}
pub unsafe fn check_memory_of_string_43(mut n: usize) {
    if (n)
        > ((((1_usize) << (47)) as u64).wrapping_div(::std::mem::size_of::<libc::c_char>() as u64)
            as usize)
    {
        throwing___throw_bad_alloc_35();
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
        throwing___throw_length_error_40(c"basic_string::_M_create".as_ptr());
    }
    check_memory_of_string_43(n);
    __return.write(
        vec![c; (n) as usize]
            .iter()
            .cloned()
            .chain(std::iter::once(0))
            .collect::<Vec<_>>(),
    );
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Node_36 {
    pub info: std_type_info,
    pub next: *mut Node_36,
}
static mut first_37: std::cell::LazyCell<*mut Node_36> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
impl Swappable for std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ { unsafe fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t =  t.as_ptr() as *mut Self  ; let u =  u.as_ptr() as *mut Self  ; swap((t ).bind_lvalue(), (u ).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ { type IndirectionResult = LvalueRef<(std_type_index, std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__) >; unsafe fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(std_type_index, std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__) > { let a =  a.as_ptr() as *const Self  ; LvalueRef ::bind ( & mut ( * ((Self :: operator_deref ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *mut (std_type_index, std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__) ) ) ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ { type PrefixIncrementResult = LvalueRef<Self >; unsafe fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a =  a.as_ptr() as *mut Self  ; LvalueRef ::bind ( & mut ( * ((Self :: operator_inc_6 ( LvalueRef::bind(&raw mut ( * a ) ) , ) ).as_ptr() as *mut Self ) ) ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ { type PostfixIncrementResult = Self ; unsafe fn postfix_increment ( __return: *mut Self , a: LvalueRef<Self >, ) { let a =  a.as_ptr() as *mut Self  ; __return .write ( Self :: operator_post_inc_7 ( LvalueRef::bind(&raw mut ( * a ) ) , 0 , ) ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)> for std_type_index {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__::constructor_6(
            __return,
            RvalueRef::bind(args),
        );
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
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args =  args.as_ptr() as *const Self  ; __return .write (   * args   ) ;
} }
impl Constructor<(RvalueRef<Self>,)> for std_type_index {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____false_ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args =  args.as_ptr() as *mut Self  ; __return .write (   * args   ) ;
} }
impl CopyAssignable for std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_ { unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std___cpp2rust_key_of_map_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry_____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry______true_::copy_assign is never defined") } }
impl MoveAssignable for std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_Registry_Entry__std_default_delete_Registry_Entry__::move_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_unique_ptr_Registry_Typed_int___std_default_delete_Registry_Typed_int___
{
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_Registry_Typed_int___std_default_delete_Registry_Typed_int___::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_Registry_Typed_std_basic_string_char____std_default_delete_Registry_Typed_std_basic_string_char____ { unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_unique_ptr_Registry_Typed_std_basic_string_char____std_default_delete_Registry_Typed_std_basic_string_char____::move_assign is never defined") } }
impl MoveAssignable for std_unique_ptr_Widget_Impl__std_default_delete_Widget_Impl__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_Widget_Impl__std_default_delete_Widget_Impl__::move_assign is never defined"
        )
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
