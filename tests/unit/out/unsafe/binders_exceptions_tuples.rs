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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_hash_int_ {
    __empty: EmptyObject,
}
impl std_hash_int_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut value: i32) -> usize {
        let this = this.as_ptr() as *const std_hash_int_;
        return value as usize;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_hash_std_unique_ptr_int__std_default_delete_int___ {
    pub __base: EmptyBase<std___unique_ptr_hash_int__std_default_delete_int___int_ptr__true_>,
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_hash_int_ptr_ {
    __empty: EmptyObject,
}
impl std_hash_int_ptr_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut i32) -> usize {
        let this = this.as_ptr() as *const std_hash_int_ptr_;
        return p as usize;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_hash_std_variant_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub __base : EmptyBase< std___cpp2rust_variant_hash_true__int__std_basic_string_char__std_char_traits_char___std_allocator_char___ > , __empty: EmptyObject, }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct __mbstate_t {
    pub __count: i32,
    pub __value: u32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct __locale_struct {
    pub __locales: [*mut __locale_data; 13],
    pub __ctype_b: *const u16,
    pub __ctype_tolower: *const i32,
    pub __ctype_toupper: *const i32,
    pub __names: [*const libc::c_char; 13],
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_fpos___mbstate_t_ {
    offset_: i64,
    state_: __mbstate_t,
}
impl std_fpos___mbstate_t_ {
    pub unsafe fn constructor_2(this: *mut Self, mut offset: i64) {
        (&raw mut (*this).offset_).write(offset);
        (&raw mut (*this).state_).write(<__mbstate_t>::default());
    }
    pub unsafe fn to_i64(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.as_ptr() as *const std_fpos___mbstate_t_;
        return (*this).offset_;
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std___cpp2rust_lock {
    locked_: *mut bool,
}
impl std___cpp2rust_lock {
    pub unsafe fn constructor_1(this: *mut Self, locked: LvalueRef<bool>) {
        let locked = locked.as_ptr() as *mut bool;
        (&raw mut (*this).locked_).write(locked);
        'loop_: while ::libcc2rs::atomic_exchange_unsafe((*this).locked_, true) {
            libc::sched_yield();
        }
    }
}
impl Destructible for std___cpp2rust_lock {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_lock;
        ::libcc2rs::atomic_store_unsafe((*this).locked_, false);
    }
}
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
pub struct std___with_nested_std_runtime_error_ {
    pub __base: std_runtime_error,
    pub __base_1: std_nested_exception,
}
impl std___with_nested_std_runtime_error_ {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std___with_nested_std_runtime_error_>(
            c"St13__with_nestedISt13runtime_errorE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std___with_nested_std_runtime_error_, __base.__base)
                as *mut std___with_nested_std_runtime_error_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___with_nested_std_runtime_error_>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_runtime_error>() {
                return (base_ptr!(__p, __base) as *mut std_runtime_error).cast();
            }
            if __type == ::std::any::TypeId::of::<std_nested_exception>() {
                return (base_ptr!(__p, __base_1) as *mut std_nested_exception).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std___with_nested_std_runtime_error_, __base.__base)
                as *mut std___with_nested_std_runtime_error_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std___with_nested_std_runtime_error_, __base.__base)
                as *mut std___with_nested_std_runtime_error_;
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
    const __VTABLE_1: std_nested_exception_VTable = std_nested_exception_VTable {
        __type: TypeInfo::of::<std___with_nested_std_runtime_error_>(
            c"St13__with_nestedISt13runtime_errorE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std___with_nested_std_runtime_error_, __base_1)
                as *mut std___with_nested_std_runtime_error_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___with_nested_std_runtime_error_>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_runtime_error>() {
                return (base_ptr!(__p, __base) as *mut std_runtime_error).cast();
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return (base_ptr!(__p, __base.__base) as *mut std_exception).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std___with_nested_std_runtime_error_, __base_1)
                as *mut std___with_nested_std_runtime_error_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std___with_nested_std_runtime_error_, __base_1)
                as *mut std___with_nested_std_runtime_error_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl std___with_nested_std_runtime_error_ {
    unsafe fn delete_virtual(__p: *mut std___with_nested_std_runtime_error_) {
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___with_nested_std_runtime_error_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___with_nested_std_runtime_error_>) {
        let __p = this.as_ptr() as *mut std___with_nested_std_runtime_error_;
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___with_nested_std_runtime_error_ {
    pub unsafe fn constructor_2(this: *mut Self, object: RvalueRef<std_runtime_error>) {
        let object = object.as_ptr() as *mut std_runtime_error;
        std_runtime_error::constructor_4(&raw mut (*this).__base, RvalueRef::bind(object));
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
            .write(VPtr::new(&std___with_nested_std_runtime_error_::__VTABLE_0));
        (&raw mut (*this).__base_1.__vptr)
            .write(VPtr::new(&std___with_nested_std_runtime_error_::__VTABLE_1));
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<Const<std___with_nested_std_runtime_error_>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___with_nested_std_runtime_error_;
        std_runtime_error::constructor_3(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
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
            .write(VPtr::new(&std___with_nested_std_runtime_error_::__VTABLE_0));
        (&raw mut (*this).__base_1.__vptr)
            .write(VPtr::new(&std___with_nested_std_runtime_error_::__VTABLE_1));
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std___with_nested_std_runtime_error_>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std___with_nested_std_runtime_error_;
        std_runtime_error::constructor_4(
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
            .write(VPtr::new(&std___with_nested_std_runtime_error_::__VTABLE_0));
        (&raw mut (*this).__base_1.__vptr)
            .write(VPtr::new(&std___with_nested_std_runtime_error_::__VTABLE_1));
    }
}
pub unsafe fn __throw_nested_1(object: RvalueRef<std_runtime_error>, mut _a1: TrueType) {
    let object = object.as_ptr() as *mut std_runtime_error;
    ::libcc2rs::throw_unsafe(
        {
            let __p: *mut std___with_nested_std_runtime_error_ =
                Box::leak(Box::new(<std___with_nested_std_runtime_error_>::zero_init()));
            std___with_nested_std_runtime_error_::constructor_2(__p, RvalueRef::bind(object));
            __p
        },
        "__with_nested<__decay_t<std::runtime_error>>",
        [
            ("St13__with_nestedISt13runtime_errorE", |__p| Box::new(__p)),
            ("St13runtime_error", |__p| {
                Box::new(base_ptr!(__p, __base) as *mut std_runtime_error)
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
pub unsafe fn throw_with_nested_2(object: RvalueRef<std_runtime_error>) {
    let object = object.as_ptr() as *mut std_runtime_error;
    __throw_nested_1(RvalueRef::bind(object), TrueType);
}
pub unsafe fn __rethrow_nested_3(object: LvalueRef<Const<std_exception>>, mut _a1: TrueType) {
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
pub unsafe fn rethrow_if_nested_4(object: LvalueRef<Const<std_exception>>) {
    let object = object.as_ptr() as *const std_exception;
    __rethrow_nested_3(LvalueRef::bind(object), TrueType);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_const_char_ptr_ {
    base_: *const libc::c_char,
}
impl std_reverse_iterator_const_char_ptr_ {}
impl IteratorTraits for std_reverse_iterator_const_char_ptr_ {
    type DifferenceType = isize;
    type ValueType = libc::c_char;
    type Pointer = *const libc::c_char;
    type Reference = LvalueRef<Const<libc::c_char>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____
{
    base_: RandomAccessIterator<libc::c_char>,
}
impl std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub unsafe fn constructor_2(this: *mut Self, base: ParameterObject<RandomAccessIterator<libc::c_char> >, ) { let base =  base.as_ptr() as *mut RandomAccessIterator<libc::c_char>  ; Constructor::construct( &raw mut (*this).base_ , ((base ).bind_lvalue_const(),)) ;
} pub unsafe fn base ( this: LvalueRef<Const<Self>> , __return: *mut RandomAccessIterator<libc::c_char> , ) { let this =  this.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  ; Constructor::construct( __return , ((& ( * this ) . base_ ).bind_lvalue_const(),)) ;
return ;
;
} pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<libc::c_char > { let this =  this.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  ; object!(position,  RandomAccessIterator<libc::c_char>  , |position| Constructor::construct( position , ((& ( * this ) . base_ ).bind_lvalue_const(),)) ); ;
;
PrefixDecrement::prefix_decrement((& mut position ).bind_lvalue()).as_ptr() ;
return LvalueRef ::bind ( & mut ( * ((Indirection::indirection((& mut position ).bind_lvalue_const())).as_ptr() as *mut libc::c_char ) ) ) ;
} pub unsafe fn operator_inc_8 ( this: LvalueRef<Self> , ) -> LvalueRef<std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ > { let this =  this.as_ptr() as *mut std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  ; PrefixDecrement::prefix_decrement((& mut ( * this ) . base_ ).bind_lvalue()).as_ptr() ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl IteratorTraits for std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { type DifferenceType = i64 ; type ValueType = libc::c_char ; type Pointer = *mut libc::c_char ; type Reference = LvalueRef<libc::c_char >; type IteratorCategory = RandomAccessIteratorTag ; }
pub unsafe fn operator_eq_5(
    a: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
    b: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
) -> bool {
    let a =  a.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  ;
    let b =  b.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  ;
    return {
        temporary!(__tmp_0: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_1: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        Cpp17EqualityComparable::is_equal((temporary!(__tmp_0, std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::base ( LvalueRef::bind(&raw const ( * a ) ) , &raw mut __tmp_0 , ) )).bind_lvalue_const(), (temporary!(__tmp_1, std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::base ( LvalueRef::bind(&raw const ( * b ) ) , &raw mut __tmp_1 , ) )).bind_lvalue_const())
    };
}
pub unsafe fn operator_sub_6(
    a: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
    b: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
) -> isize {
    let a =  a.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  ;
    let b =  b.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  ;
    return {
        temporary!(__tmp_3: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_5: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        match ( temporary!(__tmp_3, std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::base ( LvalueRef::bind(&raw const ( * b ) ) , &raw mut __tmp_3 , ) ) as *const RandomAccessIterator<libc::c_char>  ,  temporary!(__tmp_5, std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::base ( LvalueRef::bind(&raw const ( * a ) ) , &raw mut __tmp_5 , ) ) as *const RandomAccessIterator<libc::c_char>  ,) { (__tmp_2, __tmp_4,) => { {let mut __r: isize = 0; Subtraction::subtraction(&raw mut __r, (__tmp_2 ).bind_lvalue_const(), (__tmp_4 ).bind_lvalue_const()); __r} } }
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_equal_to_std_unique_ptr_int__std_default_delete_int___ {
    __empty: EmptyObject,
}
impl std_equal_to_std_unique_ptr_int__std_default_delete_int___ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
        b: LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
    ) -> bool {
        let this =
            this.as_ptr() as *const std_equal_to_std_unique_ptr_int__std_default_delete_int___;
        let a = a.as_ptr() as *const std_unique_ptr_int__std_default_delete_int__;
        let b = b.as_ptr() as *const std_unique_ptr_int__std_default_delete_int__;
        return {
            let _a: *const std_unique_ptr_int__std_default_delete_int__ = a;
            operator_eq_7(LvalueRef::bind(_a), LvalueRef::bind(b))
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_in_place_index_t_0_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_in_place_index_t_1_ {
    __empty: EmptyObject,
}
pub static mut in_place_index_8: std::cell::LazyCell<std_in_place_index_t_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_0_>::default() });
pub static mut in_place_index_9: std::cell::LazyCell<std_in_place_index_t_1_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_1_>::default() });
pub unsafe fn __cpp2rust_invoke_memfun_ref_10(
    f: LvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<Member>>) -> i32>>>,
    object: RvalueRef<Member>,
) -> i32 {
    let f = f.as_ptr()
        as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<Member>>) -> i32>>;
    let object = object.as_ptr() as *mut Member;
    return (*f).call(LvalueRef::bind(object));
}
pub unsafe fn __invoke_11(
    f: LvalueRef<Option<unsafe fn(i32, i32, i32) -> i64>>,
    args_1: RvalueRef<i32>,
    args_2: LvalueRef<i32>,
    args_3: RvalueRef<i32>,
) -> i64 {
    let f = f.as_ptr() as *mut Option<unsafe fn(i32, i32, i32) -> i64>;
    let args_1 = args_1.as_ptr() as *mut i32;
    let args_2 = args_2.as_ptr() as *mut i32;
    let args_3 = args_3.as_ptr() as *mut i32;
    {
        return {
            let _arg0: i32 = *args_1;
            let _arg2: i32 = *args_3;
            (*f).unwrap()(_arg0, *args_2, _arg2)
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_12(
    f: LvalueRef<Option<unsafe fn(i32, i32, i32) -> i64>>,
    args_1: LvalueRef<i32>,
    args_2: RvalueRef<i32>,
    args_3: LvalueRef<i32>,
) -> i64 {
    let f = f.as_ptr() as *mut Option<unsafe fn(i32, i32, i32) -> i64>;
    let args_1 = args_1.as_ptr() as *mut i32;
    let args_2 = args_2.as_ptr() as *mut i32;
    let args_3 = args_3.as_ptr() as *mut i32;
    {
        return {
            let _arg0: i32 = *args_1;
            let _arg2: i32 = *args_3;
            (*f).unwrap()(_arg0, *args_2, _arg2)
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_13(f: LvalueRef<Adder>, args: RvalueRef<i32>) -> i32 {
    let f = f.as_ptr() as *mut Adder;
    let args = args.as_ptr() as *mut i32;
    {
        return Adder::operator_call_1(LvalueRef::bind(&raw mut (*f)), *args);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_14(f: LvalueRef<Const<Adder>>, args: RvalueRef<i32>) -> i32 {
    let f = f.as_ptr() as *const Adder;
    let args = args.as_ptr() as *mut i32;
    {
        return Adder::operator_call_2(LvalueRef::bind(&raw const (*f)), *args);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_15(
    f: LvalueRef<Option<unsafe fn(i32, i32, i32) -> i64>>,
    args_1: LvalueRef<i32>,
    args_2: LvalueRef<i32>,
    args_3: LvalueRef<i32>,
) -> i64 {
    let f = f.as_ptr() as *mut Option<unsafe fn(i32, i32, i32) -> i64>;
    let args_1 = args_1.as_ptr() as *mut i32;
    let args_2 = args_2.as_ptr() as *mut i32;
    let args_3 = args_3.as_ptr() as *mut i32;
    {
        return {
            let _arg0: i32 = *args_1;
            let _arg1: i32 = *args_2;
            let _arg2: i32 = *args_3;
            (*f).unwrap()(_arg0, _arg1, _arg2)
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_16(
    f: LvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<Member>>) -> i32>>>,
    args: RvalueRef<Member>,
) -> i32 {
    let f = f.as_ptr()
        as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<Member>>) -> i32>>;
    let args = args.as_ptr() as *mut Member;
    {
        {
            return __cpp2rust_invoke_memfun_ref_10(LvalueRef::bind(f), RvalueRef::bind(args));
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_17(
    f: LvalueRef<Option<unsafe fn(i32, i32, i32) -> i64>>,
    args_1: RvalueRef<i32>,
    args_2: RvalueRef<i32>,
    args_3: RvalueRef<i32>,
) -> i64 {
    let f = f.as_ptr() as *mut Option<unsafe fn(i32, i32, i32) -> i64>;
    let args_1 = args_1.as_ptr() as *mut i32;
    let args_2 = args_2.as_ptr() as *mut i32;
    let args_3 = args_3.as_ptr() as *mut i32;
    {
        return {
            let _arg0: i32 = *args_1;
            let _arg1: i32 = *args_2;
            let _arg2: i32 = *args_3;
            (*f).unwrap()(_arg0, _arg1, _arg2)
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_18(
    f: LvalueRef<FnPtr<fn(i32, i32) -> bool>>,
    args_1: RvalueRef<i32>,
    args_2: RvalueRef<i32>,
) -> bool {
    let f = f.as_ptr() as *mut FnPtr<fn(i32, i32) -> bool>;
    let args_1 = args_1.as_ptr() as *mut i32;
    let args_2 = args_2.as_ptr() as *mut i32;
    {
        return {
            let _a: i32 = *args_1;
            let _b: i32 = *args_2;
            (*f).call(_a, _b)
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_19(
    f: LvalueRef<Const<FnPtr<fn(i32, i32) -> bool>>>,
    args_1: RvalueRef<i32>,
    args_2: RvalueRef<i32>,
) -> bool {
    let f = f.as_ptr() as *const FnPtr<fn(i32, i32) -> bool>;
    let args_1 = args_1.as_ptr() as *mut i32;
    let args_2 = args_2.as_ptr() as *mut i32;
    {
        return {
            let _a: i32 = *args_1;
            let _b: i32 = *args_2;
            (*f).call(_a, _b)
        };
    }
    panic!("ub: non-void function does not return a value")
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_allocator_arg_t {
    __empty: EmptyObject,
}
impl std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___int__std___cpp2rust_placeholder_1__ { pub unsafe fn constructor_2_1(this: *mut Self, mut tag: std___cpp2rust_elements_tag , first: LvalueRef<Const<std___cpp2rust_placeholder_2_ >>, rest_2: RvalueRef<i32 >, rest_3: LvalueRef<Const<std___cpp2rust_placeholder_1_ >>, ) { let first =  first.as_ptr() as *const std___cpp2rust_placeholder_2_  ; let rest_2 =  rest_2.as_ptr() as *mut i32  ; let rest_3 =  rest_3.as_ptr() as *const std___cpp2rust_placeholder_1_  ; std___cpp2rust_tuple_elements_1__int__std___cpp2rust_placeholder_1__::constructor_2_1(&raw mut (*this).__base, tag , RvalueRef::bind(rest_2 ), LvalueRef::bind(rest_3 )) ;
(&raw mut (*this).element).write(  * first   ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___int__std___cpp2rust_placeholder_1__
{
    pub __base: std___cpp2rust_tuple_elements_1__int__std___cpp2rust_placeholder_1__,
    pub element: std___cpp2rust_placeholder_2_,
}
impl std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___int__std___cpp2rust_placeholder_1__ { }
impl std___cpp2rust_tuple_elements_1__int__std___cpp2rust_placeholder_1__ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
        rest: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
    ) {
        let first = first.as_ptr() as *mut i32;
        let rest = rest.as_ptr() as *const std___cpp2rust_placeholder_1_;
        std___cpp2rust_tuple_elements_2__std___cpp2rust_placeholder_1__::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            LvalueRef::bind(rest),
        );
        (&raw mut (*this).element).write(*first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_1__int__std___cpp2rust_placeholder_1__ {
    pub __base: std___cpp2rust_tuple_elements_2__std___cpp2rust_placeholder_1__,
    pub element: i32,
}
impl std___cpp2rust_tuple_elements_1__int__std___cpp2rust_placeholder_1__ {}
impl std___cpp2rust_tuple_elements_2__std___cpp2rust_placeholder_1__ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
    ) {
        let first = first.as_ptr() as *const std___cpp2rust_placeholder_1_;
        _ = <std___cpp2rust_tuple_elements_3_>::default();
        (&raw mut (*this).element).write(*first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_2__std___cpp2rust_placeholder_1__ {
    pub __base: EmptyBase<std___cpp2rust_tuple_elements_3_>,
    pub element: std___cpp2rust_placeholder_1_,
}
impl std___cpp2rust_tuple_elements_2__std___cpp2rust_placeholder_1__ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_3_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_tuple_elements_3_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        _ = <Self as Default>::default();
    }
}
impl Default for std___cpp2rust_tuple_elements_3_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tuple_elements_3_ {
                __empty: EmptyObject::new(),
            }
        }
    }
}
impl std___cpp2rust_tuple_elements_0__int__std___cpp2rust_placeholder_1___int_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
        rest_2: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
        rest_3: RvalueRef<i32>,
    ) {
        let first = first.as_ptr() as *mut i32;
        let rest_2 = rest_2.as_ptr() as *const std___cpp2rust_placeholder_1_;
        let rest_3 = rest_3.as_ptr() as *mut i32;
        std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1___int_::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            LvalueRef::bind(rest_2),
            RvalueRef::bind(rest_3),
        );
        (&raw mut (*this).element).write(*first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_0__int__std___cpp2rust_placeholder_1___int_ {
    pub __base: std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1___int_,
    pub element: i32,
}
impl std___cpp2rust_tuple_elements_0__int__std___cpp2rust_placeholder_1___int_ {}
impl std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1___int_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
        rest: RvalueRef<i32>,
    ) {
        let first = first.as_ptr() as *const std___cpp2rust_placeholder_1_;
        let rest = rest.as_ptr() as *mut i32;
        std___cpp2rust_tuple_elements_2__int_::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            RvalueRef::bind(rest),
        );
        (&raw mut (*this).element).write(*first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1___int_ {
    pub __base: std___cpp2rust_tuple_elements_2__int_,
    pub element: std___cpp2rust_placeholder_1_,
}
impl std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1___int_ {}
impl std___cpp2rust_tuple_elements_2__int_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
    ) {
        let first = first.as_ptr() as *mut i32;
        _ = <std___cpp2rust_tuple_elements_3_>::default();
        (&raw mut (*this).element).write(*first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_2__int_ {
    pub __base: EmptyBase<std___cpp2rust_tuple_elements_3_>,
    pub element: i32,
}
impl std___cpp2rust_tuple_elements_2__int_ {}
impl std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1__ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
    ) {
        let first = first.as_ptr() as *const std___cpp2rust_placeholder_1_;
        _ = <std___cpp2rust_tuple_elements_1_>::default();
        (&raw mut (*this).element).write(*first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1__ {
    pub __base: EmptyBase<std___cpp2rust_tuple_elements_1_>,
    pub element: std___cpp2rust_placeholder_1_,
}
impl std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1__ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_1_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_tuple_elements_1_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        _ = <Self as Default>::default();
    }
}
impl Default for std___cpp2rust_tuple_elements_1_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tuple_elements_1_ {
                __empty: EmptyObject::new(),
            }
        }
    }
}
impl std___cpp2rust_tuple_elements_0__int__int__int_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
        rest_2: RvalueRef<i32>,
        rest_3: RvalueRef<i32>,
    ) {
        let first = first.as_ptr() as *mut i32;
        let rest_2 = rest_2.as_ptr() as *mut i32;
        let rest_3 = rest_3.as_ptr() as *mut i32;
        std___cpp2rust_tuple_elements_1__int__int_::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            RvalueRef::bind(rest_2),
            RvalueRef::bind(rest_3),
        );
        (&raw mut (*this).element).write(*first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_0__int__int__int_ {
    pub __base: std___cpp2rust_tuple_elements_1__int__int_,
    pub element: i32,
}
impl std___cpp2rust_tuple_elements_0__int__int__int_ {}
impl std___cpp2rust_tuple_elements_1__int__int_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
        rest: RvalueRef<i32>,
    ) {
        let first = first.as_ptr() as *mut i32;
        let rest = rest.as_ptr() as *mut i32;
        std___cpp2rust_tuple_elements_2__int_::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            RvalueRef::bind(rest),
        );
        (&raw mut (*this).element).write(*first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_1__int__int_ {
    pub __base: std___cpp2rust_tuple_elements_2__int_,
    pub element: i32,
}
impl std___cpp2rust_tuple_elements_1__int__int_ {}
impl std___cpp2rust_tuple_elements_0__std___cpp2rust_bind_std___cpp2rust_deduced__int__Member_ptr____const__std___cpp2rust_placeholder_1____std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_2__ { pub unsafe fn constructor_2_1(this: *mut Self, mut tag: std___cpp2rust_elements_tag , first: RvalueRef<std___cpp2rust_bind_std___cpp2rust_deduced__int__Member_ptr____const__std___cpp2rust_placeholder_1__ >, rest_2: LvalueRef<Const<std___cpp2rust_placeholder_2_ >>, rest_3: LvalueRef<Const<std___cpp2rust_placeholder_2_ >>, ) { let first =  first.as_ptr() as *mut std___cpp2rust_bind_std___cpp2rust_deduced__int__Member_ptr____const__std___cpp2rust_placeholder_1__  ; let rest_2 =  rest_2.as_ptr() as *const std___cpp2rust_placeholder_2_  ; let rest_3 =  rest_3.as_ptr() as *const std___cpp2rust_placeholder_2_  ; std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_2__::constructor_2_1(&raw mut (*this).__base, tag , LvalueRef::bind(rest_2 ), LvalueRef::bind(rest_3 )) ;
(&raw mut (*this).element).write(  * first   ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Copy,
    Clone,
    VaArg,
    CppRecord,
    Destructible,
    TriviallyDestructible,
    CopyAssignable,
    MoveAssignable,
)]
pub struct std___cpp2rust_tuple_elements_0__std___cpp2rust_bind_std___cpp2rust_deduced__int__Member_ptr____const__std___cpp2rust_placeholder_1____std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_2__ { pub __base : std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_2__ , pub element : std___cpp2rust_bind_std___cpp2rust_deduced__int__Member_ptr____const__std___cpp2rust_placeholder_1__ , }
impl std___cpp2rust_tuple_elements_0__std___cpp2rust_bind_std___cpp2rust_deduced__int__Member_ptr____const__std___cpp2rust_placeholder_1____std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_2__ { }
impl
    std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_2__
{
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: LvalueRef<Const<std___cpp2rust_placeholder_2_>>,
        rest: LvalueRef<Const<std___cpp2rust_placeholder_2_>>,
    ) {
        let first = first.as_ptr() as *const std___cpp2rust_placeholder_2_;
        let rest = rest.as_ptr() as *const std___cpp2rust_placeholder_2_;
        std___cpp2rust_tuple_elements_2__std___cpp2rust_placeholder_2__::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            LvalueRef::bind(rest),
        );
        (&raw mut (*this).element).write(*first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_2__
{
    pub __base: std___cpp2rust_tuple_elements_2__std___cpp2rust_placeholder_2__,
    pub element: std___cpp2rust_placeholder_2_,
}
impl
    std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_2__
{
}
impl std___cpp2rust_tuple_elements_2__std___cpp2rust_placeholder_2__ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: LvalueRef<Const<std___cpp2rust_placeholder_2_>>,
    ) {
        let first = first.as_ptr() as *const std___cpp2rust_placeholder_2_;
        _ = <std___cpp2rust_tuple_elements_3_>::default();
        (&raw mut (*this).element).write(*first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_2__std___cpp2rust_placeholder_2__ {
    pub __base: EmptyBase<std___cpp2rust_tuple_elements_3_>,
    pub element: std___cpp2rust_placeholder_2_,
}
impl std___cpp2rust_tuple_elements_2__std___cpp2rust_placeholder_2__ {}
impl std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub unsafe fn constructor_2_1(this: *mut Self, mut tag: std___cpp2rust_elements_tag , first: RvalueRef<i16 >, rest: RvalueRef<*const libc::c_char >, ) { let first =  first.as_ptr() as *mut i16  ; let rest =  rest.as_ptr() as *mut *const libc::c_char  ; std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_2_1(&raw mut (*this).__base, tag , RvalueRef::bind(rest )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).element).write(  (   * first   ) as i32   ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub __base : std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___ , pub element : i32 , }
impl std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub unsafe fn constructor_7(this: *mut Self, _a0: RvalueRef<std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_allocator_char___ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_allocator_char___  ; std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_7(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).element).write(( * _a0 ) . element ); } }
impl std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub unsafe fn constructor_2_1(this: *mut Self, mut _a0: std___cpp2rust_elements_tag , first: RvalueRef<*const libc::c_char >, ) { let first =  first.as_ptr() as *mut *const libc::c_char  ; _ = <std___cpp2rust_tuple_elements_2_ >::default() ; (&raw mut (*this).element).write({ let mut __tmp_6 = {   * first    }; std::slice::from_raw_parts( __tmp_6  , (0..).take_while(|&i| *(__tmp_6 ).add(i) != 0).count() + 1).to_vec() } ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).element));
 } }); } }
impl std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub unsafe fn constructor_2_2(this: *mut Self, mut _a0: std___cpp2rust_elements_tag , first: LvalueRef<Const<Vec<libc::c_char> >>, ) { let first =  first.as_ptr() as *const Vec<libc::c_char>  ; _ = <std___cpp2rust_tuple_elements_2_ >::default() ; (&raw mut (*this).element).write((  * first   ).clone() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).element));
 } }); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    pub __base: EmptyBase<std___cpp2rust_tuple_elements_2_>,
    pub element: Vec<libc::c_char>,
}
impl std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub unsafe fn constructor_7(this: *mut Self, _a0: RvalueRef<std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___  ; (&raw mut (*this).element).write(std::mem::replace( &mut ( * _a0 ) . element  , vec![0]) ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).element));
 } }); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_2_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_tuple_elements_2_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        _ = <Self as Default>::default();
    }
}
impl Default for std___cpp2rust_tuple_elements_2_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tuple_elements_2_ {
                __empty: EmptyObject::new(),
            }
        }
    }
}
impl std___cpp2rust_tuple_elements_0__long__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub unsafe fn constructor_2_1(this: *mut Self, mut tag: std___cpp2rust_elements_tag , first: LvalueRef<Const<i32 >>, rest: LvalueRef<Const<Vec<libc::c_char> >>, ) { let first =  first.as_ptr() as *const i32  ; let rest =  rest.as_ptr() as *const Vec<libc::c_char>  ; std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_2_2(&raw mut (*this).__base, tag , LvalueRef::bind(rest )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).element).write(  (   * first   ) as i64   ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_tuple_elements_0__long__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub __base : std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___ , pub element : i64 , }
impl std___cpp2rust_tuple_elements_0__long__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub unsafe fn constructor_7(this: *mut Self, _a0: RvalueRef<std___cpp2rust_tuple_elements_0__long__std_basic_string_char__std_char_traits_char___std_allocator_char___ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_tuple_elements_0__long__std_basic_string_char__std_char_traits_char___std_allocator_char___  ; std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_7(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).element).write(( * _a0 ) . element ); } }
impl std___cpp2rust_tuple_elements_0__int_ref__int_ref_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: LvalueRef<i32>,
        rest: LvalueRef<i32>,
    ) {
        let first = first.as_ptr() as *mut i32;
        let rest = rest.as_ptr() as *mut i32;
        std___cpp2rust_tuple_elements_1__int_ref_::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            LvalueRef::bind(rest),
        );
        (&raw mut (*this).element).write(first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_0__int_ref__int_ref_ {
    pub __base: std___cpp2rust_tuple_elements_1__int_ref_,
    pub element: *mut i32,
}
impl std___cpp2rust_tuple_elements_0__int_ref__int_ref_ {}
impl std___cpp2rust_tuple_elements_1__int_ref_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: LvalueRef<i32>,
    ) {
        let first = first.as_ptr() as *mut i32;
        _ = <std___cpp2rust_tuple_elements_2_>::default();
        (&raw mut (*this).element).write(first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_1__int_ref_ {
    pub __base: EmptyBase<std___cpp2rust_tuple_elements_2_>,
    pub element: *mut i32,
}
impl std___cpp2rust_tuple_elements_1__int_ref_ {}
impl std___cpp2rust_tuple_elements_0__int__int_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: LvalueRef<i32>,
        rest: LvalueRef<i32>,
    ) {
        let first = first.as_ptr() as *mut i32;
        let rest = rest.as_ptr() as *mut i32;
        std___cpp2rust_tuple_elements_1__int_::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            LvalueRef::bind(rest),
        );
        (&raw mut (*this).element).write(*first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_0__int__int_ {
    pub __base: std___cpp2rust_tuple_elements_1__int_,
    pub element: i32,
}
impl std___cpp2rust_tuple_elements_0__int__int_ {}
impl std___cpp2rust_tuple_elements_1__int_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: LvalueRef<i32>,
    ) {
        let first = first.as_ptr() as *mut i32;
        _ = <std___cpp2rust_tuple_elements_2_>::default();
        (&raw mut (*this).element).write(*first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_1__int_ {
    pub __base: EmptyBase<std___cpp2rust_tuple_elements_2_>,
    pub element: i32,
}
impl std___cpp2rust_tuple_elements_1__int_ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_allocator_char____long__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub __base : std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char____long__std_basic_string_char__std_char_traits_char___std_allocator_char___ , pub element : i32 , }
impl std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_allocator_char____long__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub unsafe fn constructor_7(this: *mut Self, _a0: RvalueRef<std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_allocator_char____long__std_basic_string_char__std_char_traits_char___std_allocator_char___ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_allocator_char____long__std_basic_string_char__std_char_traits_char___std_allocator_char___  ; std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char____long__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_7(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).element).write(( * _a0 ) . element ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char____long__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub __base : std___cpp2rust_tuple_elements_2__long__std_basic_string_char__std_char_traits_char___std_allocator_char___ , pub element : Vec<libc::c_char> , }
impl std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char____long__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub unsafe fn constructor_7(this: *mut Self, _a0: RvalueRef<std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char____long__std_basic_string_char__std_char_traits_char___std_allocator_char___ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char____long__std_basic_string_char__std_char_traits_char___std_allocator_char___  ; std___cpp2rust_tuple_elements_2__long__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_7(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).element).write(std::mem::replace( &mut ( * _a0 ) . element  , vec![0]) ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).element));
 } }); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_tuple_elements_2__long__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub __base : std___cpp2rust_tuple_elements_3__std_basic_string_char__std_char_traits_char___std_allocator_char___ , pub element : i64 , }
impl std___cpp2rust_tuple_elements_2__long__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub unsafe fn constructor_7(this: *mut Self, _a0: RvalueRef<std___cpp2rust_tuple_elements_2__long__std_basic_string_char__std_char_traits_char___std_allocator_char___ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_tuple_elements_2__long__std_basic_string_char__std_char_traits_char___std_allocator_char___  ; std___cpp2rust_tuple_elements_3__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_7(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).element).write(( * _a0 ) . element ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_tuple_elements_3__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    pub __base: EmptyBase<std___cpp2rust_tuple_elements_4_>,
    pub element: Vec<libc::c_char>,
}
impl std___cpp2rust_tuple_elements_3__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub unsafe fn constructor_7(this: *mut Self, _a0: RvalueRef<std___cpp2rust_tuple_elements_3__std_basic_string_char__std_char_traits_char___std_allocator_char___ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_tuple_elements_3__std_basic_string_char__std_char_traits_char___std_allocator_char___  ; (&raw mut (*this).element).write(std::mem::replace( &mut ( * _a0 ) . element  , vec![0]) ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).element));
 } }); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_4_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_tuple_elements_4_ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_elements_tag {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_indices_0__1__2_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_indices_0_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_indices_0__1_ {
    __empty: EmptyObject,
}
pub static mut value_20: std::cell::LazyCell<usize> = std::cell::LazyCell::new(|| unsafe { 2 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple_size_std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char____
{
    __empty: EmptyObject,
}
pub unsafe fn __cpp2rust_element_21(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___int__std___cpp2rust_placeholder_1__ >,
) -> LvalueRef<std___cpp2rust_placeholder_2_> {
    let elements =  elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___int__std___cpp2rust_placeholder_1__  ;
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_22(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__int__std___cpp2rust_placeholder_1__>,
) -> LvalueRef<i32> {
    let elements = elements.as_ptr()
        as *mut std___cpp2rust_tuple_elements_1__int__std___cpp2rust_placeholder_1__;
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_23(
    elements: LvalueRef<std___cpp2rust_tuple_elements_2__std___cpp2rust_placeholder_1__>,
) -> LvalueRef<std___cpp2rust_placeholder_1_> {
    let elements =
        elements.as_ptr() as *mut std___cpp2rust_tuple_elements_2__std___cpp2rust_placeholder_1__;
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_24(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int__std___cpp2rust_placeholder_1___int_>,
) -> LvalueRef<i32> {
    let elements = elements.as_ptr()
        as *mut std___cpp2rust_tuple_elements_0__int__std___cpp2rust_placeholder_1___int_;
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_25(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1___int_>,
) -> LvalueRef<std___cpp2rust_placeholder_1_> {
    let elements = elements.as_ptr()
        as *mut std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1___int_;
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_26(
    elements: LvalueRef<std___cpp2rust_tuple_elements_2__int_>,
) -> LvalueRef<i32> {
    let elements = elements.as_ptr() as *mut std___cpp2rust_tuple_elements_2__int_;
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_27(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1__>,
) -> LvalueRef<std___cpp2rust_placeholder_1_> {
    let elements =
        elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1__;
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_28(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int__int__int_>,
) -> LvalueRef<i32> {
    let elements = elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__int__int__int_;
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_29(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__int__int_>,
) -> LvalueRef<i32> {
    let elements = elements.as_ptr() as *mut std___cpp2rust_tuple_elements_1__int__int_;
    return LvalueRef::bind(&mut (*elements).element);
}pub unsafe fn __cpp2rust_element_30 ( elements: LvalueRef<std___cpp2rust_tuple_elements_0__std___cpp2rust_bind_std___cpp2rust_deduced__int__Member_ptr____const__std___cpp2rust_placeholder_1____std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_2__ >, ) -> LvalueRef<std___cpp2rust_bind_std___cpp2rust_deduced__int__Member_ptr____const__std___cpp2rust_placeholder_1__ >{
    let elements =  elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__std___cpp2rust_bind_std___cpp2rust_deduced__int__Member_ptr____const__std___cpp2rust_placeholder_1____std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_2__  ;
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_31(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_2__ >,
) -> LvalueRef<std___cpp2rust_placeholder_2_> {
    let elements =  elements.as_ptr() as *mut std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_2__  ;
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_32(
    elements: LvalueRef<std___cpp2rust_tuple_elements_2__std___cpp2rust_placeholder_2__>,
) -> LvalueRef<std___cpp2rust_placeholder_2_> {
    let elements =
        elements.as_ptr() as *mut std___cpp2rust_tuple_elements_2__std___cpp2rust_placeholder_2__;
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_33(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
) -> LvalueRef<i32> {
    let elements =  elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_34(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
) -> LvalueRef<Vec<libc::c_char>> {
    let elements =  elements.as_ptr() as *mut std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_35(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__int_ref_>,
) -> LvalueRef<i32> {
    let elements = elements.as_ptr() as *mut std___cpp2rust_tuple_elements_1__int_ref_;
    return LvalueRef::bind((*elements).element);
}
pub unsafe fn __cpp2rust_element_36(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__int_>,
) -> LvalueRef<i32> {
    let elements = elements.as_ptr() as *mut std___cpp2rust_tuple_elements_1__int_;
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_37(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int_ref__int_ref_>,
) -> LvalueRef<i32> {
    let elements = elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__int_ref__int_ref_;
    return LvalueRef::bind((*elements).element);
}
pub unsafe fn __cpp2rust_element_38(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int__int_>,
) -> LvalueRef<i32> {
    let elements = elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__int__int_;
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_39(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_allocator_char___ >>,
) -> LvalueRef<Const<i32>> {
    let elements =  elements.as_ptr() as *const std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
    return LvalueRef::bind(&(*elements).element);
}
pub unsafe fn __cpp2rust_element_40(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___ >>,
) -> LvalueRef<Const<Vec<libc::c_char>>> {
    let elements =  elements.as_ptr() as *const std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
    return LvalueRef::bind(&(*elements).element);
}
pub unsafe fn __cpp2rust_element_41(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_0__long__std_basic_string_char__std_char_traits_char___std_allocator_char___ >>,
) -> LvalueRef<Const<i64>> {
    let elements =  elements.as_ptr() as *const std___cpp2rust_tuple_elements_0__long__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
    return LvalueRef::bind(&(*elements).element);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_convert_tag {
    __empty: EmptyObject,
}
impl std_tuple_std___cpp2rust_placeholder_2___int__std___cpp2rust_placeholder_1__ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        values_0: LvalueRef<Const<std___cpp2rust_placeholder_2_>>,
        values_1: RvalueRef<i32>,
        values_2: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
    ) {
        let values_0 = values_0.as_ptr() as *const std___cpp2rust_placeholder_2_;
        let values_1 = values_1.as_ptr() as *mut i32;
        let values_2 = values_2.as_ptr() as *const std___cpp2rust_placeholder_1_;
        std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___int__std___cpp2rust_placeholder_1__::constructor_2_1(&raw mut (*this).__elements, <std___cpp2rust_elements_tag >::default() , LvalueRef::bind(values_0 ), RvalueRef::bind(values_1 ), LvalueRef::bind(values_2 )) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple_std___cpp2rust_placeholder_2___int__std___cpp2rust_placeholder_1___unusable {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_std___cpp2rust_placeholder_2___int__std___cpp2rust_placeholder_1__ { pub __elements : std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___int__std___cpp2rust_placeholder_1__ , }
impl std_tuple_int__int_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        values_0: LvalueRef<i32>,
        values_1: LvalueRef<i32>,
    ) {
        let values_0 = values_0.as_ptr() as *mut i32;
        let values_1 = values_1.as_ptr() as *mut i32;
        std___cpp2rust_tuple_elements_0__int__int_::constructor_2_1(
            &raw mut (*this).__elements,
            <std___cpp2rust_elements_tag>::default(),
            LvalueRef::bind(values_0),
            LvalueRef::bind(values_1),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple_int__int__unusable {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_int__int_ {
    pub __elements: std___cpp2rust_tuple_elements_0__int__int_,
}
impl std_tuple_std___cpp2rust_placeholder_1__ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        values: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
    ) {
        let values = values.as_ptr() as *const std___cpp2rust_placeholder_1_;
        std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1__::constructor_2_1(
            &raw mut (*this).__elements,
            <std___cpp2rust_elements_tag>::default(),
            LvalueRef::bind(values),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple_std___cpp2rust_placeholder_1___unusable {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_std___cpp2rust_placeholder_1__ {
    pub __elements: std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1__,
}
impl std_tuple_int__std___cpp2rust_placeholder_1___int_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        values_0: RvalueRef<i32>,
        values_1: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
        values_2: RvalueRef<i32>,
    ) {
        let values_0 = values_0.as_ptr() as *mut i32;
        let values_1 = values_1.as_ptr() as *const std___cpp2rust_placeholder_1_;
        let values_2 = values_2.as_ptr() as *mut i32;
        std___cpp2rust_tuple_elements_0__int__std___cpp2rust_placeholder_1___int_::constructor_2_1(
            &raw mut (*this).__elements,
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind(values_0),
            LvalueRef::bind(values_1),
            RvalueRef::bind(values_2),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple_int__std___cpp2rust_placeholder_1___int__unusable {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_int__std___cpp2rust_placeholder_1___int_ {
    pub __elements: std___cpp2rust_tuple_elements_0__int__std___cpp2rust_placeholder_1___int_,
}
impl std_tuple_int__int__int_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        values_0: RvalueRef<i32>,
        values_1: RvalueRef<i32>,
        values_2: RvalueRef<i32>,
    ) {
        let values_0 = values_0.as_ptr() as *mut i32;
        let values_1 = values_1.as_ptr() as *mut i32;
        let values_2 = values_2.as_ptr() as *mut i32;
        std___cpp2rust_tuple_elements_0__int__int__int_::constructor_2_1(
            &raw mut (*this).__elements,
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind(values_0),
            RvalueRef::bind(values_1),
            RvalueRef::bind(values_2),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple_int__int__int__unusable {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_int__int__int_ {
    pub __elements: std___cpp2rust_tuple_elements_0__int__int__int_,
}
impl std_tuple_std___cpp2rust_bind_std___cpp2rust_deduced__int__Member_ptr____const__std___cpp2rust_placeholder_1____std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_2__ { pub unsafe fn constructor_3_1(this: *mut Self, values_0: RvalueRef<std___cpp2rust_bind_std___cpp2rust_deduced__int__Member_ptr____const__std___cpp2rust_placeholder_1__ >, values_1: LvalueRef<Const<std___cpp2rust_placeholder_2_ >>, values_2: LvalueRef<Const<std___cpp2rust_placeholder_2_ >>, ) { let values_0 =  values_0.as_ptr() as *mut std___cpp2rust_bind_std___cpp2rust_deduced__int__Member_ptr____const__std___cpp2rust_placeholder_1__  ; let values_1 =  values_1.as_ptr() as *const std___cpp2rust_placeholder_2_  ; let values_2 =  values_2.as_ptr() as *const std___cpp2rust_placeholder_2_  ; std___cpp2rust_tuple_elements_0__std___cpp2rust_bind_std___cpp2rust_deduced__int__Member_ptr____const__std___cpp2rust_placeholder_1____std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_2__::constructor_2_1(&raw mut (*this).__elements, <std___cpp2rust_elements_tag >::default() , RvalueRef::bind(values_0 ), LvalueRef::bind(values_1 ), LvalueRef::bind(values_2 )) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple_std___cpp2rust_bind_std___cpp2rust_deduced__int__Member_ptr____const__std___cpp2rust_placeholder_1____std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_2___unusable
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_std___cpp2rust_bind_std___cpp2rust_deduced__int__Member_ptr____const__std___cpp2rust_placeholder_1____std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_2__ { pub __elements : std___cpp2rust_tuple_elements_0__std___cpp2rust_bind_std___cpp2rust_deduced__int__Member_ptr____const__std___cpp2rust_placeholder_1____std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_2__ , }
impl std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_9_1(this: *mut Self, other: RvalueRef<(i16, *const libc::c_char)>) {
        let other = other.as_ptr() as *mut (i16, *const libc::c_char);
        std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_2_1(&raw mut (*this).__elements, <std___cpp2rust_elements_tag >::default() , RvalueRef::bind(& mut (  * other   ).0 ), RvalueRef::bind(& mut (  * other   ).1 )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__elements));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple_int__std_basic_string_char___unusable {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, VaArg, CppRecord, Destructible)]
pub struct std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub __elements : std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_allocator_char___ , }
impl std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<
            std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
    ) {
        let _a0 =  _a0.as_ptr() as *mut std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_7(&raw mut (*this).__elements, RvalueRef::bind(& mut ( * _a0 ) . __elements )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__elements));
            }
        });
    }
    pub unsafe fn operator_assign_24_int_class_std_basic_string_char__0(
        this: LvalueRef<Self>,
        other: RvalueRef<(i32, Vec<libc::c_char>)>,
    ) -> LvalueRef<std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___>
    {
        let this =  this.as_ptr() as *mut std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        let other = other.as_ptr() as *mut (i32, Vec<libc::c_char>);
        (*((__cpp2rust_element_33(LvalueRef::bind(&mut (*this).__elements))).as_ptr()
            as *mut i32)) = (*other).0;
        match (
            &mut (*other).1 as *mut Vec<libc::c_char>,
            ((__cpp2rust_element_34(LvalueRef::bind(&mut (*this).__elements.__base))).as_ptr()
                as *mut Vec<libc::c_char>) as *mut Vec<libc::c_char>,
        ) {
            (__tmp_7, __tmp_8) => {
                (*__tmp_8) = std::mem::replace(&mut (*__tmp_7), vec![0]);
            }
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_tuple_long__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_6_1(
        this: *mut Self,
        other: LvalueRef<
            Const<
                std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___,
            >,
        >,
    ) {
        let other =  other.as_ptr() as *const std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        std_tuple_long__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_20_2(this, <std___cpp2rust_convert_tag >::default() , LvalueRef::bind(other ), <std___cpp2rust_indices_0__1_ >::default() ) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
    }
}
impl std_tuple_long__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    unsafe fn constructor_20_2(
        this: *mut Self,
        mut _a0: std___cpp2rust_convert_tag,
        other: LvalueRef<
            Const<
                std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___,
            >,
        >,
        mut _a2: std___cpp2rust_indices_0__1_,
    ) {
        let other =  other.as_ptr() as *const std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        std___cpp2rust_tuple_elements_0__long__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_2_1(&raw mut (*this).__elements, <std___cpp2rust_elements_tag >::default() , LvalueRef::bind( (get_42 ( LvalueRef ::bind ( other ) , ) ).as_ptr() as *const i32   ), LvalueRef::bind( (get_43 ( LvalueRef ::bind ( other ) , ) ).as_ptr() as *const Vec<libc::c_char>   )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__elements));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple_long__std_basic_string_char___unusable {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, VaArg, CppRecord, Destructible)]
pub struct std_tuple_long__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub __elements : std___cpp2rust_tuple_elements_0__long__std_basic_string_char__std_char_traits_char___std_allocator_char___ , }
impl std_tuple_long__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<
            std_tuple_long__std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
    ) {
        let _a0 =  _a0.as_ptr() as *mut std_tuple_long__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        std___cpp2rust_tuple_elements_0__long__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_7(&raw mut (*this).__elements, RvalueRef::bind(& mut ( * _a0 ) . __elements )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__elements));
            }
        });
    }
}
impl std_tuple_int_ref__int_ref_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        values_0: LvalueRef<i32>,
        values_1: LvalueRef<i32>,
    ) {
        let values_0 = values_0.as_ptr() as *mut i32;
        let values_1 = values_1.as_ptr() as *mut i32;
        std___cpp2rust_tuple_elements_0__int_ref__int_ref_::constructor_2_1(
            &raw mut (*this).__elements,
            <std___cpp2rust_elements_tag>::default(),
            LvalueRef::bind(values_0),
            LvalueRef::bind(values_1),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple_int_ref__int_ref__unusable {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_int_ref__int_ref_ {
    pub __elements: std___cpp2rust_tuple_elements_0__int_ref__int_ref_,
}
impl std_tuple_int_ref__int_ref_ {
    pub unsafe fn operator_assign_22_int_int_0(
        this: LvalueRef<Self>,
        other: RvalueRef<std_tuple_int__int_>,
    ) -> LvalueRef<std_tuple_int_ref__int_ref_> {
        let this = this.as_ptr() as *mut std_tuple_int_ref__int_ref_;
        let other = other.as_ptr() as *mut std_tuple_int__int_;
        std_tuple_int_ref__int_ref_::__assign_moved_30_int_int_0_1(
            LvalueRef::bind(this),
            LvalueRef::bind(other),
            <std___cpp2rust_indices_0__1_>::default(),
        );
        return LvalueRef::bind(&mut (*this));
    }
    unsafe fn __assign_moved_30_int_int_0_1(
        this: LvalueRef<Self>,
        other: LvalueRef<std_tuple_int__int_>,
        mut _a1: std___cpp2rust_indices_0__1_,
    ) {
        let this = this.as_ptr() as *mut std_tuple_int_ref__int_ref_;
        let other = other.as_ptr() as *mut std_tuple_int__int_;
        {
            (*((__cpp2rust_element_37(LvalueRef::bind(&mut (*this).__elements))).as_ptr()
                as *mut i32)) = *((__cpp2rust_element_38(LvalueRef::bind(&mut (*other).__elements)))
                .as_ptr() as *mut i32);
            (*((__cpp2rust_element_35(LvalueRef::bind(&mut (*this).__elements.__base))).as_ptr()
                as *mut i32)) =
                *((__cpp2rust_element_36(LvalueRef::bind(&mut (*other).__elements.__base))).as_ptr()
                    as *mut i32)
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple_int__std_basic_string_char___long__std_basic_string_char___unusable {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, VaArg, CppRecord, Destructible)]
pub struct std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char____long__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub __elements : std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_allocator_char____long__std_basic_string_char__std_char_traits_char___std_allocator_char___ , }
impl std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char____long__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char____long__std_basic_string_char__std_char_traits_char___std_allocator_char___ >, ) { let _a0 =  _a0.as_ptr() as *mut std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char____long__std_basic_string_char__std_char_traits_char___std_allocator_char___  ; std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_allocator_char____long__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_7(&raw mut (*this).__elements, RvalueRef::bind(& mut ( * _a0 ) . __elements )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__elements));
 } }); } }
pub unsafe fn get_44(
    t: LvalueRef<std_tuple_std___cpp2rust_placeholder_2___int__std___cpp2rust_placeholder_1__>,
) -> LvalueRef<std___cpp2rust_placeholder_2_> {
    let t = t.as_ptr()
        as *mut std_tuple_std___cpp2rust_placeholder_2___int__std___cpp2rust_placeholder_1__;
    return LvalueRef::bind(
        (__cpp2rust_element_21(LvalueRef::bind(&mut (*t).__elements))).as_ptr()
            as *mut std___cpp2rust_placeholder_2_,
    );
}
pub unsafe fn get_45(
    t: LvalueRef<std_tuple_std___cpp2rust_placeholder_2___int__std___cpp2rust_placeholder_1__>,
) -> LvalueRef<i32> {
    let t = t.as_ptr()
        as *mut std_tuple_std___cpp2rust_placeholder_2___int__std___cpp2rust_placeholder_1__;
    return LvalueRef::bind(
        (__cpp2rust_element_22(LvalueRef::bind(&mut (*t).__elements.__base))).as_ptr() as *mut i32,
    );
}
pub unsafe fn get_46(
    t: LvalueRef<std_tuple_std___cpp2rust_placeholder_2___int__std___cpp2rust_placeholder_1__>,
) -> LvalueRef<std___cpp2rust_placeholder_1_> {
    let t = t.as_ptr()
        as *mut std_tuple_std___cpp2rust_placeholder_2___int__std___cpp2rust_placeholder_1__;
    return LvalueRef::bind(
        (__cpp2rust_element_23(LvalueRef::bind(&mut (*t).__elements.__base.__base))).as_ptr()
            as *mut std___cpp2rust_placeholder_1_,
    );
}
pub unsafe fn get_47(
    t: LvalueRef<std_tuple_int__std___cpp2rust_placeholder_1___int_>,
) -> LvalueRef<i32> {
    let t = t.as_ptr() as *mut std_tuple_int__std___cpp2rust_placeholder_1___int_;
    return LvalueRef::bind(
        (__cpp2rust_element_24(LvalueRef::bind(&mut (*t).__elements))).as_ptr() as *mut i32,
    );
}
pub unsafe fn get_48(
    t: LvalueRef<std_tuple_int__std___cpp2rust_placeholder_1___int_>,
) -> LvalueRef<std___cpp2rust_placeholder_1_> {
    let t = t.as_ptr() as *mut std_tuple_int__std___cpp2rust_placeholder_1___int_;
    return LvalueRef::bind(
        (__cpp2rust_element_25(LvalueRef::bind(&mut (*t).__elements.__base))).as_ptr()
            as *mut std___cpp2rust_placeholder_1_,
    );
}
pub unsafe fn get_49(
    t: LvalueRef<std_tuple_int__std___cpp2rust_placeholder_1___int_>,
) -> LvalueRef<i32> {
    let t = t.as_ptr() as *mut std_tuple_int__std___cpp2rust_placeholder_1___int_;
    return LvalueRef::bind(
        (__cpp2rust_element_26(LvalueRef::bind(&mut (*t).__elements.__base.__base))).as_ptr()
            as *mut i32,
    );
}
pub unsafe fn get_50(
    t: LvalueRef<std_tuple_std___cpp2rust_placeholder_1__>,
) -> LvalueRef<std___cpp2rust_placeholder_1_> {
    let t = t.as_ptr() as *mut std_tuple_std___cpp2rust_placeholder_1__;
    return LvalueRef::bind(
        (__cpp2rust_element_27(LvalueRef::bind(&mut (*t).__elements))).as_ptr()
            as *mut std___cpp2rust_placeholder_1_,
    );
}
pub unsafe fn get_51(t: LvalueRef<std_tuple_int__int__int_>) -> LvalueRef<i32> {
    let t = t.as_ptr() as *mut std_tuple_int__int__int_;
    return LvalueRef::bind(
        (__cpp2rust_element_28(LvalueRef::bind(&mut (*t).__elements))).as_ptr() as *mut i32,
    );
}
pub unsafe fn get_52(t: LvalueRef<std_tuple_int__int__int_>) -> LvalueRef<i32> {
    let t = t.as_ptr() as *mut std_tuple_int__int__int_;
    return LvalueRef::bind(
        (__cpp2rust_element_29(LvalueRef::bind(&mut (*t).__elements.__base))).as_ptr() as *mut i32,
    );
}
pub unsafe fn get_53(t: LvalueRef<std_tuple_int__int__int_>) -> LvalueRef<i32> {
    let t = t.as_ptr() as *mut std_tuple_int__int__int_;
    return LvalueRef::bind(
        (__cpp2rust_element_26(LvalueRef::bind(&mut (*t).__elements.__base.__base))).as_ptr()
            as *mut i32,
    );
}pub unsafe fn get_54 ( t: LvalueRef<std_tuple_std___cpp2rust_bind_std___cpp2rust_deduced__int__Member_ptr____const__std___cpp2rust_placeholder_1____std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_2__ >, ) -> LvalueRef<std___cpp2rust_bind_std___cpp2rust_deduced__int__Member_ptr____const__std___cpp2rust_placeholder_1__ >{
    let t =  t.as_ptr() as *mut std_tuple_std___cpp2rust_bind_std___cpp2rust_deduced__int__Member_ptr____const__std___cpp2rust_placeholder_1____std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_2__  ;
    return LvalueRef ::bind (  (__cpp2rust_element_30 ( LvalueRef ::bind ( & mut ( * t ) . __elements ) , ) ).as_ptr() as *mut std___cpp2rust_bind_std___cpp2rust_deduced__int__Member_ptr____const__std___cpp2rust_placeholder_1__   ) ;
}
pub unsafe fn get_55(
    t: LvalueRef<std_tuple_std___cpp2rust_bind_std___cpp2rust_deduced__int__Member_ptr____const__std___cpp2rust_placeholder_1____std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_2__ >,
) -> LvalueRef<std___cpp2rust_placeholder_2_> {
    let t =  t.as_ptr() as *mut std_tuple_std___cpp2rust_bind_std___cpp2rust_deduced__int__Member_ptr____const__std___cpp2rust_placeholder_1____std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_2__  ;
    return LvalueRef::bind(
        (__cpp2rust_element_31(LvalueRef::bind(&mut (*t).__elements.__base))).as_ptr()
            as *mut std___cpp2rust_placeholder_2_,
    );
}
pub unsafe fn get_56(
    t: LvalueRef<std_tuple_std___cpp2rust_bind_std___cpp2rust_deduced__int__Member_ptr____const__std___cpp2rust_placeholder_1____std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_2__ >,
) -> LvalueRef<std___cpp2rust_placeholder_2_> {
    let t =  t.as_ptr() as *mut std_tuple_std___cpp2rust_bind_std___cpp2rust_deduced__int__Member_ptr____const__std___cpp2rust_placeholder_1____std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_2__  ;
    return LvalueRef::bind(
        (__cpp2rust_element_32(LvalueRef::bind(&mut (*t).__elements.__base.__base))).as_ptr()
            as *mut std___cpp2rust_placeholder_2_,
    );
}
pub unsafe fn get_57(
    t: LvalueRef<
        std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___,
    >,
) -> LvalueRef<i32> {
    let t = t.as_ptr()
        as *mut std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___;
    return LvalueRef::bind(
        (__cpp2rust_element_33(LvalueRef::bind(&mut (*t).__elements))).as_ptr() as *mut i32,
    );
}
pub unsafe fn get_58(
    t: LvalueRef<
        std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___,
    >,
) -> LvalueRef<Vec<libc::c_char>> {
    let t = t.as_ptr()
        as *mut std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___;
    return LvalueRef::bind(
        (__cpp2rust_element_34(LvalueRef::bind(&mut (*t).__elements.__base))).as_ptr()
            as *mut Vec<libc::c_char>,
    );
}
pub unsafe fn get_42(
    t: LvalueRef<
        Const<std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    >,
) -> LvalueRef<Const<i32>> {
    let t =  t.as_ptr() as *const std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
    return LvalueRef::bind(
        (__cpp2rust_element_39(LvalueRef::bind(&(*t).__elements))).as_ptr() as *const i32,
    );
}
pub unsafe fn get_43(
    t: LvalueRef<
        Const<std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    >,
) -> LvalueRef<Const<Vec<libc::c_char>>> {
    let t =  t.as_ptr() as *const std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
    return LvalueRef::bind(
        (__cpp2rust_element_40(LvalueRef::bind(&(*t).__elements.__base))).as_ptr()
            as *const Vec<libc::c_char>,
    );
}
pub unsafe fn get_59(
    t: LvalueRef<
        Const<std_tuple_long__std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    >,
) -> LvalueRef<Const<i64>> {
    let t =  t.as_ptr() as *const std_tuple_long__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
    return LvalueRef::bind(
        (__cpp2rust_element_41(LvalueRef::bind(&(*t).__elements))).as_ptr() as *const i64,
    );
}
pub unsafe fn get_60(
    t: LvalueRef<
        Const<std_tuple_long__std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    >,
) -> LvalueRef<Const<Vec<libc::c_char>>> {
    let t =  t.as_ptr() as *const std_tuple_long__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
    return LvalueRef::bind(
        (__cpp2rust_element_40(LvalueRef::bind(&(*t).__elements.__base))).as_ptr()
            as *const Vec<libc::c_char>,
    );
}
pub unsafe fn make_tuple_61(
    values_0: LvalueRef<i32>,
    values_1: LvalueRef<i32>,
) -> std_tuple_int__int_ {
    let values_0 = values_0.as_ptr() as *mut i32;
    let values_1 = values_1.as_ptr() as *mut i32;
    return {
        let mut __v: std_tuple_int__int_ = ZeroInitialization::zero_init();
        std_tuple_int__int_::constructor_3_1(
            &raw mut __v,
            LvalueRef::bind(values_0),
            LvalueRef::bind(values_1),
        );
        __v
    };
}
pub unsafe fn tie_62(
    values_0: LvalueRef<i32>,
    values_1: LvalueRef<i32>,
) -> std_tuple_int_ref__int_ref_ {
    let values_0 = values_0.as_ptr() as *mut i32;
    let values_1 = values_1.as_ptr() as *mut i32;
    return {
        let mut __v: std_tuple_int_ref__int_ref_ = ZeroInitialization::zero_init();
        std_tuple_int_ref__int_ref_::constructor_2_1(
            &raw mut __v,
            LvalueRef::bind(values_0),
            LvalueRef::bind(values_1),
        );
        __v
    };
}
pub unsafe fn __cpp2rust_tuple_equal_63(
    a: LvalueRef<
        Const<std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    >,
    b: LvalueRef<
        Const<std_tuple_long__std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    >,
) -> bool {
    let a =  a.as_ptr() as *const std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
    let b =  b.as_ptr() as *const std_tuple_long__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
    {
        return (((*((get_42(LvalueRef::bind(a))).as_ptr() as *const i32)) as i64)
            == (*((get_59(LvalueRef::bind(b))).as_ptr() as *const i64)))
            && (__cpp2rust_tuple_equal_64(LvalueRef::bind(a), LvalueRef::bind(b)));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_tuple_equal_64(
    a: LvalueRef<
        Const<std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    >,
    b: LvalueRef<
        Const<std_tuple_long__std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    >,
) -> bool {
    let a =  a.as_ptr() as *const std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
    let b =  b.as_ptr() as *const std_tuple_long__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
    {
        return ((&(*((get_43(LvalueRef::bind(a))).as_ptr() as *const Vec<libc::c_char>)))
            == (&(*((get_60(LvalueRef::bind(b))).as_ptr() as *const Vec<libc::c_char>))))
            && (__cpp2rust_tuple_equal_65(LvalueRef::bind(a), LvalueRef::bind(b)));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_tuple_equal_65(
    a: LvalueRef<
        Const<std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    >,
    b: LvalueRef<
        Const<std_tuple_long__std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    >,
) -> bool {
    let a =  a.as_ptr() as *const std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
    let b =  b.as_ptr() as *const std_tuple_long__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn operator_eq_66(
    a: LvalueRef<
        Const<std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    >,
    b: LvalueRef<
        Const<std_tuple_long__std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    >,
) -> bool {
    let a =  a.as_ptr() as *const std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
    let b =  b.as_ptr() as *const std_tuple_long__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
    return __cpp2rust_tuple_equal_63(LvalueRef::bind(a), LvalueRef::bind(b));
}
pub unsafe fn __cpp2rust_element_order_67(
    a: LvalueRef<Const<i32>>,
    b: LvalueRef<Const<i64>>,
) -> libcc2rs::StrongOrdering {
    let a = a.as_ptr() as *const i32;
    let b = b.as_ptr() as *const i64;
    {
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&((*a) as i64), &(*b)));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_element_order_68(
    a: LvalueRef<Const<Vec<libc::c_char>>>,
    b: LvalueRef<Const<Vec<libc::c_char>>>,
) -> libcc2rs::StrongOrdering {
    let a = a.as_ptr() as *const Vec<libc::c_char>;
    let b = b.as_ptr() as *const Vec<libc::c_char>;
    {
        return StrongOrdering::from((*a).compare_chars((*b).chars()));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_tuple_order_69(
    a: LvalueRef<
        Const<std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    >,
    b: LvalueRef<
        Const<std_tuple_long__std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    >,
) -> libcc2rs::StrongOrdering {
    let a =  a.as_ptr() as *const std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
    let b =  b.as_ptr() as *const std_tuple_long__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
    {
        let mut order: libcc2rs::StrongOrdering = __cpp2rust_element_order_67(
            LvalueRef::bind((get_42(LvalueRef::bind(a))).as_ptr() as *const i32),
            LvalueRef::bind((get_59(LvalueRef::bind(b))).as_ptr() as *const i64),
        );
        if !(libcc2rs::is_eq(order)) {
            return order;
        }
        return __cpp2rust_tuple_order_70(LvalueRef::bind(a), LvalueRef::bind(b));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_tuple_order_70(
    a: LvalueRef<
        Const<std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    >,
    b: LvalueRef<
        Const<std_tuple_long__std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    >,
) -> libcc2rs::StrongOrdering {
    let a =  a.as_ptr() as *const std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
    let b =  b.as_ptr() as *const std_tuple_long__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
    {
        let mut order: libcc2rs::StrongOrdering = __cpp2rust_element_order_68(
            LvalueRef::bind((get_43(LvalueRef::bind(a))).as_ptr() as *const Vec<libc::c_char>),
            LvalueRef::bind((get_60(LvalueRef::bind(b))).as_ptr() as *const Vec<libc::c_char>),
        );
        if !(libcc2rs::is_eq(order)) {
            return order;
        }
        return __cpp2rust_tuple_order_71(LvalueRef::bind(a), LvalueRef::bind(b));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_tuple_order_71(
    a: LvalueRef<
        Const<std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    >,
    b: LvalueRef<
        Const<std_tuple_long__std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    >,
) -> libcc2rs::StrongOrdering {
    let a =  a.as_ptr() as *const std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
    let b =  b.as_ptr() as *const std_tuple_long__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
    {
        return libcc2rs::STRONG_ORDERING_EQUAL;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn operator_cmp_72(
    a: LvalueRef<
        Const<std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    >,
    b: LvalueRef<
        Const<std_tuple_long__std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    >,
) -> libcc2rs::StrongOrdering {
    let a =  a.as_ptr() as *const std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
    let b =  b.as_ptr() as *const std_tuple_long__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
    return __cpp2rust_tuple_order_69(LvalueRef::bind(a), LvalueRef::bind(b));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_mapped {
    __empty: EmptyObject,
}
pub unsafe fn __cpp2rust_new_node_73(
    allocator: LvalueRef<Const<CxxAllocator<std_unique_ptr_int__std_default_delete_int__>>>,
    args: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
) -> *mut std___cpp2rust_hash_node_std_unique_ptr_int__std_default_delete_int___ {
    let allocator =
        allocator.as_ptr() as *const CxxAllocator<std_unique_ptr_int__std_default_delete_int__>;
    let args = args.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_unique_ptr_int__std_default_delete_int___  = Box::leak(Box::new(<std___cpp2rust_hash_node_std_unique_ptr_int__std_default_delete_int___ >::zero_init()));
            std___cpp2rust_hash_node_std_unique_ptr_int__std_default_delete_int___::constructor_1_1(
                __p,
                RvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_74(
    allocator: LvalueRef<Const<CxxAllocator<std_unique_ptr_int__std_default_delete_int__>>>,
    mut object: *mut std___cpp2rust_hash_node_std_unique_ptr_int__std_default_delete_int___,
) {
    let allocator =
        allocator.as_ptr() as *const CxxAllocator<std_unique_ptr_int__std_default_delete_int__>;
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
pub unsafe fn __cpp2rust_copied_75(
    __return: *mut CxxAllocator<std_unique_ptr_int__std_default_delete_int__>,
    allocator: LvalueRef<Const<CxxAllocator<std_unique_ptr_int__std_default_delete_int__>>>,
) {
    let allocator =
        allocator.as_ptr() as *const CxxAllocator<std_unique_ptr_int__std_default_delete_int__>;
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_76(
    a: LvalueRef<Const<CxxAllocator<std_unique_ptr_int__std_default_delete_int__>>>,
    b: LvalueRef<Const<CxxAllocator<std_unique_ptr_int__std_default_delete_int__>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<std_unique_ptr_int__std_default_delete_int__>;
    let b = b.as_ptr() as *const CxxAllocator<std_unique_ptr_int__std_default_delete_int__>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_77(
    a: LvalueRef<Const<CxxAllocator<std_unique_ptr_int__std_default_delete_int__>>>,
    b: LvalueRef<Const<CxxAllocator<std_unique_ptr_int__std_default_delete_int__>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<std_unique_ptr_int__std_default_delete_int__>;
    let b = b.as_ptr() as *const CxxAllocator<std_unique_ptr_int__std_default_delete_int__>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_move_allocator_78(
    allocator: LvalueRef<CxxAllocator<std_unique_ptr_int__std_default_delete_int__>>,
    other: LvalueRef<CxxAllocator<std_unique_ptr_int__std_default_delete_int__>>,
) {
    let allocator =
        allocator.as_ptr() as *mut CxxAllocator<std_unique_ptr_int__std_default_delete_int__>;
    let other = other.as_ptr() as *mut CxxAllocator<std_unique_ptr_int__std_default_delete_int__>;
    {}
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_string_view_char__std_char_traits_char__ {
    data_: *const libc::c_char,
    size_: usize,
}
impl std_basic_string_view_char__std_char_traits_char__ {
    pub unsafe fn constructor_3(this: *mut Self, mut chars: *const libc::c_char, mut n: usize) {
        (&raw mut (*this).data_).write(chars);
        (&raw mut (*this).size_).write(n);
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        return (*this).size_;
    }
    pub unsafe fn data(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        return (*this).data_;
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
pub struct std_invalid_argument {
    pub __base: std_logic_error,
}
impl std_invalid_argument {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_invalid_argument>(c"St16invalid_argument"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_invalid_argument, __base.__base)
                as *mut std_invalid_argument;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_invalid_argument>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_logic_error>() {
                return (base_ptr!(__p, __base) as *mut std_logic_error).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_invalid_argument, __base.__base)
                as *mut std_invalid_argument;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_invalid_argument, __base.__base)
                as *mut std_invalid_argument;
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
impl std_invalid_argument {
    unsafe fn delete_virtual(__p: *mut std_invalid_argument) {
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_invalid_argument {
    unsafe fn destroy_virtual(this: LvalueRef<std_invalid_argument>) {
        let __p = this.as_ptr() as *mut std_invalid_argument;
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_invalid_argument {
    pub unsafe fn constructor_1(this: *mut Self, what: LvalueRef<Const<Vec<libc::c_char>>>) {
        let what = what.as_ptr() as *const Vec<libc::c_char>;
        std_logic_error::constructor_1(&raw mut (*this).__base, LvalueRef::bind(what));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_invalid_argument::__VTABLE_0));
    }
    pub unsafe fn constructor_2(this: *mut Self, mut what: *const libc::c_char) {
        std_logic_error::constructor_2(&raw mut (*this).__base, what);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_invalid_argument::__VTABLE_0));
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std_invalid_argument>>) {
        let _a0 = _a0.as_ptr() as *const std_invalid_argument;
        std_logic_error::constructor_3(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_invalid_argument::__VTABLE_0));
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_invalid_argument>) {
        let _a0 = _a0.as_ptr() as *mut std_invalid_argument;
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
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_invalid_argument::__VTABLE_0));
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
pub unsafe fn __cpp2rust_locale_lock_80() -> LvalueRef<bool> {
    return LvalueRef::bind(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut locked_81)));
}
pub static mut none_82: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut ctype_83: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 1 });
pub static mut numeric_84: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (1) << (1) });
pub static mut collate_85: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (1) << (2) });
pub static mut time_86: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (1) << (3) });
pub static mut monetary_87: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (1) << (4) });
pub static mut messages_88: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (1) << (5) });
pub static mut all_89: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (6)) - (1) });
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_locale_facet {
    pub __vptr: VPtr<std_locale_facet_VTable>,
    references_: usize,
}
pub struct std_locale_facet_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std_locale_facet, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std_locale_facet),
    pub __destroy: unsafe fn(*mut std_locale_facet),
}
impl std_locale_facet {
    const __VTABLE_0: std_locale_facet_VTable = std_locale_facet_VTable {
        __type: TypeInfo::of::<std_locale_facet>(c"NSt6locale5facetE"),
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
impl std_locale_facet {
    unsafe fn delete_virtual(__p: *mut std_locale_facet) {
        let __p = __p as *mut std_locale_facet;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_locale_facet {
    unsafe fn destroy_virtual(this: LvalueRef<std_locale_facet>) {
        let __p = this.as_ptr() as *mut std_locale_facet;
        let __p = __p as *mut std_locale_facet;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_locale_facet {
    unsafe fn constructor_2(this: *mut Self, mut references: usize) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std_locale_facet::__VTABLE_0));
        (&raw mut (*this).references_)
            .write(if (references) != (0_usize) { 1 } else { 0 } as usize);
    }
}
impl Destructible for std_locale_facet {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_locale_facet;
        (&raw mut (*this).__vptr).write(VPtr::new(&std_locale_facet::__VTABLE_0));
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
pub struct std_locale___category {
    pub value: i32,
}
#[repr(C)]
#[derive(TypeTraits, Copy, Clone, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_locale_id {
    index_: usize,
    category_: i32,
}
impl std_locale_id {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut category: std_locale___category) {
        (&raw mut (*this).index_).write(0_usize);
        (&raw mut (*this).category_).write(category.value);
    }
    pub unsafe fn __index(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_locale_id;
        object!(
            lock,
            std___cpp2rust_lock::constructor_1(LvalueRef::bind(
                (__cpp2rust_locale_lock_80()).as_ptr() as *mut bool
            ))
        );
        if ((*this).index_) == (0_usize) {
            (*(&raw const (*this).index_).cast_mut()) =
                *(*std::cell::LazyCell::force_mut(&mut *&raw mut last_90)).prefix_inc();
        }
        return (*this).index_;
    }
    pub unsafe fn __get_category(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const std_locale_id;
        return (*this).category_;
    }
}
impl Default for std_locale_id {
    fn default() -> Self {
        unsafe {
            std_locale_id {
                index_: 0_usize,
                category_: (0 as i32),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_locale {
    impl__: *mut std___cpp2rust_locale_impl,
}
impl std_locale {
    pub unsafe fn constructor_1(this: *mut Self) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        (&raw mut (*this).impl__).write(std::ptr::null_mut());
        let global: *const std_locale = (__cpp2rust_global_locale_91()).as_ptr() as *mut std_locale;
        object!(
            lock,
            std___cpp2rust_lock::constructor_1(LvalueRef::bind(
                (__cpp2rust_locale_lock_80()).as_ptr() as *mut bool
            ))
        );
        (*this).impl__ = (*global).impl__;
        {
            let __p = &mut (*(*this).impl__).references as *mut usize;
            let __a = 1_usize;
            ::libcc2rs::atomic_update_unsafe(__p, |__v: usize| __v.wrapping_add(__a));
        };
    }
    pub unsafe fn constructor_2(this: *mut Self, other: LvalueRef<Const<std_locale>>) {
        let other = other.as_ptr() as *const std_locale;
        (&raw mut (*this).impl__).write((*other).impl__);
        {
            let __p = &mut (*(*this).impl__).references as *mut usize;
            let __a = 1_usize;
            ::libcc2rs::atomic_update_unsafe(__p, |__v: usize| __v.wrapping_add(__a));
        };
    }
    pub unsafe fn constructor_3(this: *mut Self, mut name: *const libc::c_char) {
        (&raw mut (*this).impl__).write(std___cpp2rust_locale_impl::make(name));
    }
    pub unsafe fn constructor_4(this: *mut Self, name: LvalueRef<Const<Vec<libc::c_char>>>) {
        let name = name.as_ptr() as *const Vec<libc::c_char>;
        std_locale::constructor_3(this, (*name).as_ptr());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        other: LvalueRef<Const<std_locale>>,
        mut name: *const libc::c_char,
        mut categories: i32,
    ) {
        let other = other.as_ptr() as *const std_locale;
        {
            temporary!(__tmp_9: std_locale = ZeroInitialization::zero_init());
            std_locale::constructor_7(
                this,
                LvalueRef::bind(other),
                LvalueRef::bind(temporary!(
                    __tmp_9,
                    std_locale::constructor_3(&raw mut __tmp_9, name)
                )),
                categories,
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
    }
    pub unsafe fn constructor_6(
        this: *mut Self,
        other: LvalueRef<Const<std_locale>>,
        name: LvalueRef<Const<Vec<libc::c_char>>>,
        mut categories: i32,
    ) {
        let other = other.as_ptr() as *const std_locale;
        let name = name.as_ptr() as *const Vec<libc::c_char>;
        std_locale::constructor_5(this, LvalueRef::bind(other), (*name).as_ptr(), categories);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
    }
    pub unsafe fn constructor_7(
        this: *mut Self,
        other: LvalueRef<Const<std_locale>>,
        one: LvalueRef<Const<std_locale>>,
        mut categories: i32,
    ) {
        let other = other.as_ptr() as *const std_locale;
        let one = one.as_ptr() as *const std_locale;
        (&raw mut (*this).impl__).write({
            let __p: *mut std___cpp2rust_locale_impl =
                Box::leak(Box::new(<std___cpp2rust_locale_impl>::zero_init()));
            std___cpp2rust_locale_impl::constructor_2(__p, LvalueRef::bind(&(*(*other).impl__)));
            __p
        });
        {
            let _other: *const std___cpp2rust_locale_impl = &(*(*one).impl__);
            std___cpp2rust_locale_impl::replace(
                LvalueRef::bind(&raw mut (*(*this).impl__)),
                LvalueRef::bind(_other),
                categories,
            )
        };
    }
}
impl CopyAssignable for std_locale {
    unsafe fn copy_assign(this: LvalueRef<Self>, src: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        std_locale::copy_assign(this, LvalueRef::bind(src.as_ptr() as *const std_locale));
        this
    }
}
impl MoveAssignable for std_locale {
    unsafe fn move_assign(this: LvalueRef<Self>, src: RvalueRef<Self>) -> LvalueRef<Self> {
        std_locale::copy_assign(this, LvalueRef::bind(src.as_ptr() as *mut std_locale));
        this
    }
}
pub unsafe fn __cpp2rust_is_classic_92(name: LvalueRef<Const<Vec<libc::c_char>>>) -> bool {
    let name = name.as_ptr() as *const Vec<libc::c_char>;
    return ((*name) == {
        std::slice::from_raw_parts(
            c"C".as_ptr(),
            (0..).take_while(|&i| *(c"C".as_ptr()).add(i) != 0).count() + 1,
        )
        .to_vec()
    }) || ((*name) == {
        std::slice::from_raw_parts(
            c"POSIX".as_ptr(),
            (0..)
                .take_while(|&i| *(c"POSIX".as_ptr()).add(i) != 0)
                .count()
                + 1,
        )
        .to_vec()
    });
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std___cpp2rust_c_locale {
    locale_: *mut __locale_struct,
    old_: *mut __locale_struct,
    is_valid_: bool,
}
impl std___cpp2rust_c_locale {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut category: i32,
        name: LvalueRef<Const<Vec<libc::c_char>>>,
    ) {
        let name = name.as_ptr() as *const Vec<libc::c_char>;
        (&raw mut (*this).locale_).write(std::ptr::null_mut());
        (&raw mut (*this).old_).write(uselocale_foreign(std::ptr::null_mut()));
        (&raw mut (*this).is_valid_).write(true);
        if (((*this).old_) == (-1_i64 as *mut __locale_struct))
            && ({
                let mut __tmp_10 = { (libc::setlocale(category, std::ptr::null())).cast_const() };
                (*name) == {
                    std::slice::from_raw_parts(
                        __tmp_10,
                        (0..).take_while(|&i| *(__tmp_10).add(i) != 0).count() + 1,
                    )
                    .to_vec()
                }
            })
        {
            return;
        }
        (*this).locale_ = duplocale_foreign((*this).old_);
        let mut changed: *mut __locale_struct = newlocale_foreign(
            if (category) == (6) {
                ((((((((((((1) << (0)) | ((1) << (1))) | ((1) << (2))) | ((1) << (3)))
                    | ((1) << (4)))
                    | ((1) << (5)))
                    | ((1) << (7)))
                    | ((1) << (8)))
                    | ((1) << (9)))
                    | ((1) << (10)))
                    | ((1) << (11)))
                    | ((1) << (12))
            } else {
                (1) << (category)
            },
            (*name).as_ptr(),
            (*this).locale_,
        );
        (*this).is_valid_ = !((changed).is_null());
        if (*this).is_valid_ {
            (*this).locale_ = changed;
        }
        uselocale_foreign((*this).locale_);
    }
    pub unsafe fn is_valid(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std___cpp2rust_c_locale;
        return (*this).is_valid_;
    }
}
impl Destructible for std___cpp2rust_c_locale {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_c_locale;
        if !(((*this).locale_).is_null()) {
            uselocale_foreign((*this).old_);
            freelocale_foreign((*this).locale_);
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_locale_facet {
    pub facet: *const std_locale_facet,
    pub category: i32,
    pub is_made: bool,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std___cpp2rust_locale_impl {
    pub references: usize,
    pub is_named: bool,
    pub facets: CxxVector<std___cpp2rust_locale_facet>,
    pub names: CxxVector<Vec<libc::c_char>>,
}
impl std___cpp2rust_locale_impl {
    pub unsafe fn constructor_1(this: *mut Self, name: LvalueRef<Const<Vec<libc::c_char>>>) {
        let name = name.as_ptr() as *const Vec<libc::c_char>;
        (&raw mut (*this).references).write(1_usize);
        (&raw mut (*this).is_named).write(true);
        Constructor::construct(&raw mut (*this).facets, (64_usize,));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).facets));
            }
        });
        Constructor::construct(
            &raw mut (*this).names,
            (7_usize, (name).bind_lvalue_const()),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).names));
            }
        });
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        other: LvalueRef<Const<std___cpp2rust_locale_impl>>,
    ) {
        let other = other.as_ptr() as *const std___cpp2rust_locale_impl;
        (&raw mut (*this).references).write(1_usize);
        (&raw mut (*this).is_named).write((*other).is_named);
        Constructor::construct(&raw mut (*this).facets, ());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).facets));
            }
        });
        Constructor::construct(
            &raw mut (*this).names,
            ((&(*other).names).bind_lvalue_const(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).names));
            }
        });
        object!(
            lock,
            std___cpp2rust_lock::constructor_1(LvalueRef::bind(
                (__cpp2rust_locale_lock_80()).as_ptr() as *mut bool
            ))
        );
        CopyAssignable::copy_assign(
            (&mut (*this).facets).bind_lvalue(),
            (&(*other).facets).bind_lvalue_const(),
        )
        .as_ptr();
        {
            let mut __begin2: RandomAccessIterator<std___cpp2rust_locale_facet> =
                ((*this).facets).begin();
            let mut __end2: RandomAccessIterator<std___cpp2rust_locale_facet> =
                ((*this).facets).end();
            'loop_: for _ in Iterator::new(
                (&mut __begin2).bind_lvalue(),
                (&mut __end2).bind_lvalue_const(),
            ) {
                let it: *mut std___cpp2rust_locale_facet = &mut (*((Indirection::indirection(
                    (&mut __begin2).bind_lvalue_const(),
                ))
                .as_ptr()
                    as *mut std___cpp2rust_locale_facet));
                std___cpp2rust_locale_impl::acquire((*it).facet);
            }
        }
    }
    pub unsafe fn acquire(mut facet: *const std_locale_facet) {
        if !((facet).is_null()) {
            {
                let __p = &mut (*(&raw const (*facet).references_).cast_mut()) as *mut usize;
                let __a = 1_usize;
                ::libcc2rs::atomic_update_unsafe(__p, |__v: usize| __v.wrapping_add(__a));
            };
        }
    }
    pub unsafe fn release(mut facet: *const std_locale_facet) {
        if (!((facet).is_null()))
            && (({
                let __p = &mut (*(&raw const (*facet).references_).cast_mut()) as *mut usize;
                let __a = 1_usize;
                ::libcc2rs::atomic_update_unsafe(__p, |__v: usize| __v.wrapping_sub(__a)).1
            }) == (0_usize))
        {
            {
                let __p = facet;
                if !__p.is_null() {
                    let __p = __p as *mut std_locale_facet;
                    let __f = (*__p).__vptr.get().__delete;
                    __f(__p);
                }
            };
        }
    }
    pub unsafe fn set(
        this: LvalueRef<Self>,
        mut index: usize,
        mut facet: *const std_locale_facet,
        mut category: i32,
        mut is_made: bool,
    ) {
        let this = this.as_ptr() as *mut std___cpp2rust_locale_impl;
        if (index) >= (((*this).facets).size()) {
            throwing_vector_resize_93(
                LvalueRef::bind(&mut (*this).facets),
                (index).wrapping_add(1_usize),
            );
        }
        std___cpp2rust_locale_impl::acquire(facet);
        let mut old: *const std_locale_facet = (*((*this).facets).element(index)).facet;
        (*((*this).facets).element(index)).facet = facet;
        (*((*this).facets).element(index)).category = category;
        (*((*this).facets).element(index)).is_made = is_made;
        std___cpp2rust_locale_impl::release(old);
    }
    pub unsafe fn add(
        this: LvalueRef<Self>,
        mut index: usize,
        mut facet: *const std_locale_facet,
        mut category: i32,
    ) -> *const std_locale_facet {
        let this = this.as_ptr() as *mut std___cpp2rust_locale_impl;
        std___cpp2rust_locale_impl::acquire(facet);
        {
            object!(
                lock,
                std___cpp2rust_lock::constructor_1(LvalueRef::bind(
                    (__cpp2rust_locale_lock_80()).as_ptr() as *mut bool
                ))
            );
            if (index) >= (((*this).facets).size()) {
                throwing_vector_resize_93(
                    LvalueRef::bind(&mut (*this).facets),
                    (index).wrapping_add(1_usize),
                );
            }
            if ((*((*this).facets).element(index)).facet).is_null() {
                (*((*this).facets).element(index)).facet = facet;
                (*((*this).facets).element(index)).category = category;
                (*((*this).facets).element(index)).is_made = true;
                return facet;
            }
        }
        std___cpp2rust_locale_impl::release(facet);
        return std___cpp2rust_locale_impl::find(LvalueRef::bind((this).cast_const()), index);
    }
    pub unsafe fn find(this: LvalueRef<Const<Self>>, mut index: usize) -> *const std_locale_facet {
        let this = this.as_ptr() as *const std___cpp2rust_locale_impl;
        object!(
            lock,
            std___cpp2rust_lock::constructor_1(LvalueRef::bind(
                (__cpp2rust_locale_lock_80()).as_ptr() as *mut bool
            ))
        );
        return if (index) < (((*this).facets).size()) {
            (*((*this).facets).element(index)).facet
        } else {
            std::ptr::null()
        };
    }
    pub unsafe fn replace(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std___cpp2rust_locale_impl>>,
        mut categories: i32,
    ) {
        let this = this.as_ptr() as *mut std___cpp2rust_locale_impl;
        let other = other.as_ptr() as *const std___cpp2rust_locale_impl;
        object!(
            copy,
            std___cpp2rust_locale_impl::constructor_2(LvalueRef::bind(other))
        );
        {
            let mut i: usize = 1_usize;
            'loop_: while (i) < (((*this).facets).size()) {
                'for_body: {
                    if (((*((*this).facets).element(i)).category) & (categories)) != (0) {
                        std___cpp2rust_locale_impl::set(
                            LvalueRef::bind(this),
                            i,
                            std::ptr::null(),
                            0 as i32,
                            false,
                        );
                    }
                }
                i.prefix_inc();
            }
        }
        {
            let mut i: usize = 1_usize;
            'loop_: while (i) < ((copy.facets).size()) {
                'for_body: {
                    if (((*(copy.facets).element(i)).category) & (categories)) != (0) {
                        {
                            let _index: usize = i;
                            let _facet: *const std_locale_facet = (*(copy.facets).element(i)).facet;
                            let _category: i32 = (*(copy.facets).element(i)).category;
                            let _is_made: bool = (*(copy.facets).element(i)).is_made;
                            std___cpp2rust_locale_impl::set(
                                LvalueRef::bind(this),
                                _index,
                                _facet,
                                _category,
                                _is_made,
                            )
                        };
                    }
                }
                i.prefix_inc();
            }
        }
        (*this).is_named = ((*this).is_named) && ((*other).is_named);
        {
            let mut i: i32 = 0;
            'loop_: while (i) < (6) {
                'for_body: {
                    if ((categories) & ((1) << (i))) != (0) {
                        match (
                            &*((*other).names).element(i as usize) as *const Vec<libc::c_char>,
                            &mut *((*this).names).element(i as usize) as *mut Vec<libc::c_char>,
                        ) {
                            (__tmp_11, __tmp_12) => {
                                (*__tmp_12) = (*__tmp_11).clone();
                            }
                        };
                    }
                }
                i.prefix_inc();
            }
        }
    }
    pub unsafe fn name(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *const std___cpp2rust_locale_impl;
        let mut same: bool = true;
        {
            let mut __begin2: RandomAccessIterator<Vec<libc::c_char>> = ((*this).names).begin();
            let mut __end2: RandomAccessIterator<Vec<libc::c_char>> = ((*this).names).end();
            'loop_: for _ in Iterator::new(
                (&mut __begin2).bind_lvalue(),
                (&mut __end2).bind_lvalue_const(),
            ) {
                let it: *const Vec<libc::c_char> =
                    &(*((Indirection::indirection((&mut __begin2).bind_lvalue_const())).as_ptr()
                        as *const Vec<libc::c_char>));
                same = (same) && ((&(*it)) == (&(*((*this).names).element(0_usize))));
            }
        }
        if (!((*this).is_named)) || (same) {
            __return.write(if (*this).is_named {
                (*((*this).names).element(0_usize)).clone()
            } else {
                std::slice::from_raw_parts(
                    c"*".as_ptr(),
                    (0..).take_while(|&i| *(c"*".as_ptr()).add(i) != 0).count() + 1,
                )
                .to_vec()
            });
            return;
        }
        let mut result: Vec<libc::c_char> = vec![0];
        let _dtor_result = DestroyGuard::new(&raw mut result);
        {
            let mut i: i32 = 0;
            'loop_: while (i) < (12) {
                'for_body: {
                    if (i) != (0) {
                        {
                            (result).append_chars(&[';' as libc::c_char]);
                        };
                    }
                    {
                        let mut __tmp_13 = {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut kinds_94))[(i) as usize]
                        };
                        let __s =
                            ::std::slice::from_raw_parts(__tmp_13, libc::strlen(__tmp_13)).to_vec();
                        (result).append_chars(&__s);
                    };
                    {
                        (result).append_chars(&['=' as libc::c_char]);
                    };
                    {
                        (result).append_chars(
                            (*((*this).names).element(if (i) < (6) {
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut order_95))
                                    [(i) as usize]
                            } else {
                                6
                            } as usize))
                            .chars(),
                        );
                    };
                }
                i.prefix_inc();
            }
        }
        __return.write(std::mem::replace(&mut result, vec![0]));
        return;
    }
    pub unsafe fn make(mut name: *const libc::c_char) -> *mut std___cpp2rust_locale_impl {
        if (name).is_null() {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_runtime_error =
                        Box::leak(Box::new(<std_runtime_error>::zero_init()));
                    std_runtime_error::constructor_2(
                        __p,
                        c"locale::locale null not valid".as_ptr(),
                    );
                    __p
                },
                "runtime_error",
                [
                    ("St13runtime_error", |__p| Box::new(__p)),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_exception)
                    }),
                ],
            );
        }
        let mut text: Vec<libc::c_char> = std::slice::from_raw_parts(
            name,
            (0..).take_while(|&i| *(name).add(i) != 0).count() + 1,
        )
        .to_vec();
        let _dtor_text = DestroyGuard::new(&raw mut text);
        let mut impl_: *mut std___cpp2rust_locale_impl = {
            let __p: *mut std___cpp2rust_locale_impl =
                Box::leak(Box::new(<std___cpp2rust_locale_impl>::zero_init()));
            std___cpp2rust_locale_impl::constructor_1(__p, LvalueRef::bind(&text));
            __p
        };
        if (text).len() <= 1 {
            object!(other, Vec<libc::c_char>, |other| {
                temporary!(__tmp_14: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_14 = std::slice::from_raw_parts(
                            c"C".as_ptr(),
                            (0..).take_while(|&i| *(c"C".as_ptr()).add(i) != 0).count() + 1
                        )
                        .to_vec()
                    );
                    std___cpp2rust_locale_impl::environment(
                        other,
                        c"LANG".as_ptr(),
                        LvalueRef::bind(&mut __tmp_14),
                    )
                }
            });
            object!(any, Vec<libc::c_char>, |any| {
                temporary!(__tmp_15: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_15 = std::slice::from_raw_parts(
                            c"".as_ptr(),
                            (0..).take_while(|&i| *(c"".as_ptr()).add(i) != 0).count() + 1
                        )
                        .to_vec()
                    );
                    std___cpp2rust_locale_impl::environment(
                        any,
                        c"LC_ALL".as_ptr(),
                        LvalueRef::bind(&mut __tmp_15),
                    )
                }
            });
            {
                let mut i: i32 = 0;
                'loop_: while (i) < (7) {
                    'for_body: {
                        {
                            temporary!(__tmp_17: Vec<libc::c_char> = ZeroInitialization::zero_init());
                            match (
                                temporary!(
                                    __tmp_17,
                                    if !((any).len() <= 1) {
                                        (&raw mut __tmp_17).write((any).clone());
                                    } else {
                                        if (i) < (6) {
                                            std___cpp2rust_locale_impl::environment(
                                                &raw mut __tmp_17,
                                                (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut kinds_96,
                                                ))
                                                    [(i) as usize],
                                                LvalueRef::bind(&other),
                                            );
                                        } else {
                                            (&raw mut __tmp_17).write((other).clone());
                                        };
                                    }
                                ) as *mut Vec<libc::c_char>,
                                &mut *((*impl_).names).element(i as usize)
                                    as *mut Vec<libc::c_char>,
                            ) {
                                (__tmp_16, __tmp_18) => {
                                    (*__tmp_18) = std::mem::replace(&mut (*__tmp_16), vec![0]);
                                }
                            }
                        };
                    }
                    i.prefix_inc();
                }
            }
        } else if ((text).find_chars(&['=' as libc::c_char], 0_usize)) != (usize::MAX) {
            {
                let mut i: i32 = 0;
                'loop_: while (i) < (6) {
                    'for_body: {
                        let mut begin: usize = {
                            temporary!(__tmp_19: Vec<libc::c_char> = ZeroInitialization::zero_init());
                            (text).find_chars(
                                (*temporary!(
                                    __tmp_19 = {
                                        let mut __tmp2 = {
                                            let mut __tmp_20 = {
                                                (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut kinds_96,
                                                ))
                                                    [(i) as usize]
                                            };
                                            std::slice::from_raw_parts(
                                                __tmp_20,
                                                (0..)
                                                    .take_while(|&i| *(__tmp_20).add(i) != 0)
                                                    .count()
                                                    + 1,
                                            )
                                            .to_vec()
                                        };
                                        __tmp2.pop();
                                        __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                                            c"=".as_ptr(),
                                            (0..)
                                                .position(|i| *(c"=".as_ptr()).add(i) == 0)
                                                .unwrap(),
                                        ));
                                        __tmp2.push(0);
                                        __tmp2
                                    }
                                ))
                                .chars(),
                                0_usize,
                            )
                        };
                        if (begin) != (usize::MAX) {
                            begin = ((text).find_chars(&['=' as libc::c_char], begin))
                                .wrapping_add(1_usize);
                            let mut end: usize = (text).find_chars(&[';' as libc::c_char], begin);
                            {
                                temporary!(__tmp_22: Vec<libc::c_char> = ZeroInitialization::zero_init());
                                match (
                                    temporary!(__tmp_22, {
                                        let _pos: usize = begin;
                                        let _n: usize = if (end) == (usize::MAX) {
                                            usize::MAX
                                        } else {
                                            (end).wrapping_sub(begin)
                                        };
                                        throwing_basic_string_substr_97(
                                            &raw mut __tmp_22,
                                            LvalueRef::bind(&text),
                                            _pos,
                                            _n,
                                        )
                                    })
                                        as *mut Vec<libc::c_char>,
                                    &mut *((*impl_).names).element(i as usize)
                                        as *mut Vec<libc::c_char>,
                                ) {
                                    (__tmp_21, __tmp_23) => {
                                        (*__tmp_23) = std::mem::replace(&mut (*__tmp_21), vec![0]);
                                    }
                                }
                            };
                        }
                    }
                    i.prefix_inc();
                }
            }
            match (
                &mut *((*impl_).names).element(0_usize) as *const Vec<libc::c_char>,
                &mut *((*impl_).names).element(6_usize) as *mut Vec<libc::c_char>,
            ) {
                (__tmp_24, __tmp_25) => {
                    (*__tmp_25) = (*__tmp_24).clone();
                }
            };
        }
        {
            let mut __begin2: RandomAccessIterator<Vec<libc::c_char>> = ((*impl_).names).begin();
            let mut __end2: RandomAccessIterator<Vec<libc::c_char>> = ((*impl_).names).end();
            'loop_: for _ in Iterator::new(
                (&mut __begin2).bind_lvalue(),
                (&mut __end2).bind_lvalue_const(),
            ) {
                let it: *mut Vec<libc::c_char> = &mut (*((Indirection::indirection(
                    (&mut __begin2).bind_lvalue_const(),
                ))
                .as_ptr()
                    as *mut Vec<libc::c_char>));
                if __cpp2rust_is_classic_92(LvalueRef::bind(it)) {
                    {
                        let mut __s = ::std::slice::from_raw_parts(
                            c"C".as_ptr(),
                            libc::strlen(c"C".as_ptr()),
                        )
                        .to_vec();
                        __s.push(0);
                        (*it) = __s;
                    };
                } else if {
                    temporary!(__tmp_26: std___cpp2rust_c_locale = ZeroInitialization::zero_init());
                    !(std___cpp2rust_c_locale::is_valid(LvalueRef::bind(
                        &(*(temporary!(
                            __tmp_26,
                            std___cpp2rust_c_locale::constructor_1(
                                &raw mut __tmp_26,
                                6,
                                LvalueRef::bind(it)
                            )
                        ))),
                    )))
                } {
                    {
                        let __p = impl_;
                        if !__p.is_null() {
                            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                            ::std::mem::drop(Box::from_raw(__p))
                        }
                    };
                    ::libcc2rs::throw_unsafe(
                        {
                            let __p: *mut std_runtime_error =
                                Box::leak(Box::new(<std_runtime_error>::zero_init()));
                            std_runtime_error::constructor_2(
                                __p,
                                c"locale::facet::_S_create_c_locale name not valid".as_ptr(),
                            );
                            __p
                        },
                        "runtime_error",
                        [
                            ("St13runtime_error", |__p| Box::new(__p)),
                            ("St9exception", |__p| {
                                Box::new(base_ptr!(__p, __base) as *mut std_exception)
                            }),
                        ],
                    );
                }
            }
        }
        return impl_;
    }
    unsafe fn environment(
        __return: *mut Vec<libc::c_char>,
        mut variable: *const libc::c_char,
        other: LvalueRef<Const<Vec<libc::c_char>>>,
    ) {
        let other = other.as_ptr() as *const Vec<libc::c_char>;
        let mut value: *const libc::c_char = (libc::getenv(variable)).cast_const();
        __return.write(
            if (!((value).is_null())) && (((*value) as i32) != (('\0' as libc::c_char) as i32)) {
                std::slice::from_raw_parts(
                    value,
                    (0..).take_while(|&i| *(value).add(i) != 0).count() + 1,
                )
                .to_vec()
            } else {
                (*other).clone()
            },
        );
        return;
    }
}
impl Destructible for std___cpp2rust_locale_impl {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std___cpp2rust_locale_impl;
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (((*this).facets).size()) {
                'for_body: {
                    std___cpp2rust_locale_impl::set(
                        LvalueRef::bind(this),
                        i,
                        std::ptr::null(),
                        0 as i32,
                        false,
                    );
                }
                i.prefix_inc();
            }
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).names));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).facets));
    }
}
impl std_locale {
    pub unsafe fn classic() -> LvalueRef<Const<std_locale>> {
        classic_98_guard.init_unsafe(|| unsafe {
            let __static: Box<std_locale> = {
                let mut __v: Box<std_locale> = Box::new(ZeroInitialization::zero_init());
                std_locale::constructor_3(&raw mut *__v, c"C".as_ptr());
                __v
            };
            libcc2rs::put_static_value(__static);
            std::cell::LazyCell::force(&*&raw const classic_98);
        });
        return LvalueRef::bind(
            &(*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut classic_98)),
        );
    }
}
pub unsafe fn __cpp2rust_global_locale_91() -> LvalueRef<std_locale> {
    global_99_guard.init_unsafe(|| unsafe {
        let __static: Box<std_locale> = {
            let mut __v: Box<std_locale> = Box::new(ZeroInitialization::zero_init());
            std_locale::constructor_2(
                &raw mut *__v,
                LvalueRef::bind((std_locale::classic()).as_ptr() as *const std_locale),
            );
            __v
        };
        libcc2rs::put_static_value(__static);
        std::cell::LazyCell::force(&*&raw const global_99);
    });
    return LvalueRef::bind(
        &mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut global_99)),
    );
}
impl Destructible for std_locale {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_locale;
        if ({
            let __p = &mut (*(*this).impl__).references as *mut usize;
            let __a = 1_usize;
            ::libcc2rs::atomic_update_unsafe(__p, |__v: usize| __v.wrapping_sub(__a)).1
        }) == (0_usize)
        {
            {
                let __p = (*this).impl__;
                if !__p.is_null() {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
        }
    }
}
impl std_locale {
    pub unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_locale>>,
    ) -> LvalueRef<Const<std_locale>> {
        let this = this.as_ptr() as *mut std_locale;
        let other = other.as_ptr() as *const std_locale;
        {
            let __p = &mut (*(*other).impl__).references as *mut usize;
            let __a = 1_usize;
            ::libcc2rs::atomic_update_unsafe(__p, |__v: usize| __v.wrapping_add(__a));
        };
        if ({
            let __p = &mut (*(*this).impl__).references as *mut usize;
            let __a = 1_usize;
            ::libcc2rs::atomic_update_unsafe(__p, |__v: usize| __v.wrapping_sub(__a)).1
        }) == (0_usize)
        {
            {
                let __p = (*this).impl__;
                if !__p.is_null() {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
        }
        (*this).impl__ = (*other).impl__;
        return LvalueRef::bind(&(*this));
    }
}
impl std_locale {
    pub unsafe fn name(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *const std_locale;
        std___cpp2rust_locale_impl::name(
            LvalueRef::bind(&raw const (*((*this).impl__).cast_const())),
            __return,
        );
        return;
    }
}
impl std_locale {
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_locale>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_locale;
        let other = other.as_ptr() as *const std_locale;
        return (((*this).impl__) == ((*other).impl__))
            || (((*(*this).impl__).is_named)
                && ((*(*other).impl__).is_named)
                && (Cpp17EqualityComparable::is_equal(
                    (&mut (*(*this).impl__).names).bind_lvalue_const(),
                    (&mut (*(*other).impl__).names).bind_lvalue_const(),
                )));
    }
}
impl std_locale {
    pub unsafe fn global(__return: *mut std_locale, loc: LvalueRef<Const<std_locale>>) {
        let loc = loc.as_ptr() as *const std_locale;
        let global: *mut std_locale = (__cpp2rust_global_locale_91()).as_ptr() as *mut std_locale;
        let old: *mut std_locale = __return as *mut std_locale;
        std_locale::constructor_2(__return, LvalueRef::bind(loc));
        let _returned_old = ::libcc2rs::ReturnGuard::new({
            let __object = __return;
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
            }
        });
        {
            object!(
                lock,
                std___cpp2rust_lock::constructor_1(LvalueRef::bind(
                    (__cpp2rust_locale_lock_80()).as_ptr() as *mut bool
                ))
            );
            swap(
                (&mut (*global).impl__).bind_lvalue(),
                (&mut (*old).impl__).bind_lvalue(),
            );
        }
        if {
            temporary!(__tmp_27: Vec<libc::c_char> = ZeroInitialization::zero_init());
            !((*temporary!(
                __tmp_27,
                std_locale::name(LvalueRef::bind(&raw const (*loc)), &raw mut __tmp_27,)
            )) == {
                std::slice::from_raw_parts(
                    c"*".as_ptr(),
                    (0..).take_while(|&i| *(c"*".as_ptr()).add(i) != 0).count() + 1,
                )
                .to_vec()
            })
        } {
            {
                temporary!(__tmp_28: Vec<libc::c_char> = ZeroInitialization::zero_init());
                libc::setlocale(
                    6,
                    (*temporary!(
                        __tmp_28,
                        std_locale::name(LvalueRef::bind(&raw const (*loc)), &raw mut __tmp_28,)
                    ))
                    .as_ptr(),
                )
            };
        }
        _returned_old.release();
        return;
    }
}
impl std_locale {
    pub unsafe fn __find(
        this: LvalueRef<Const<Self>>,
        which: LvalueRef<Const<std_locale_id>>,
    ) -> *const std_locale_facet {
        let this = this.as_ptr() as *const std_locale;
        let which = which.as_ptr() as *const std_locale_id;
        return std___cpp2rust_locale_impl::find(
            LvalueRef::bind(&raw const (*((*this).impl__).cast_const())),
            std_locale_id::__index(LvalueRef::bind(&raw const (*which))),
        );
    }
}
impl std_locale {
    pub unsafe fn __install(
        this: LvalueRef<Const<Self>>,
        which: LvalueRef<Const<std_locale_id>>,
        mut added: *const std_locale_facet,
    ) {
        let this = this.as_ptr() as *const std_locale;
        let which = which.as_ptr() as *const std_locale_id;
        {
            let __object = &raw mut (*(*this).impl__);
            let _index: usize = std_locale_id::__index(LvalueRef::bind(&raw const (*which)));
            let _category: i32 =
                std_locale_id::__get_category(LvalueRef::bind(&raw const (*which)));
            std___cpp2rust_locale_impl::set(
                LvalueRef::bind(__object),
                _index,
                added,
                _category,
                false,
            )
        };
    }
}
impl std_locale {
    pub unsafe fn __add(
        this: LvalueRef<Const<Self>>,
        which: LvalueRef<Const<std_locale_id>>,
        mut made: *const std_locale_facet,
    ) -> *const std_locale_facet {
        let this = this.as_ptr() as *const std_locale;
        let which = which.as_ptr() as *const std_locale_id;
        return {
            let __object = &raw mut (*(*this).impl__);
            let _index: usize = std_locale_id::__index(LvalueRef::bind(&raw const (*which)));
            let _category: i32 =
                std_locale_id::__get_category(LvalueRef::bind(&raw const (*which)));
            std___cpp2rust_locale_impl::add(LvalueRef::bind(__object), _index, made, _category)
        };
    }
}
impl std_locale {
    pub unsafe fn __name_of(
        this: LvalueRef<Const<Self>>,
        mut category: i32,
    ) -> LvalueRef<Const<Vec<libc::c_char>>> {
        let this = this.as_ptr() as *const std_locale;
        let mut index: i32 = 0;
        'loop_: while ((category) >> (index)) != (1) {
            index.prefix_inc();
        }
        return LvalueRef::bind(&(*((*(*this).impl__).names).element(index as usize)));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_standard_facet_std_ctype_char__ {
    __empty: EmptyObject,
}
impl std___cpp2rust_standard_facet_std_ctype_char__ {
    pub unsafe fn make(loc: LvalueRef<Const<std_locale>>) -> *const std_ctype_char_ {
        let loc = loc.as_ptr() as *const std_locale;
        let name: *const Vec<libc::c_char> =
            (std_locale::__name_of(LvalueRef::bind(&raw const (*loc)), 1 as i32)).as_ptr()
                as *const Vec<libc::c_char>;
        if __cpp2rust_is_classic_92(LvalueRef::bind(name)) {
            return ({
                let __p: *mut std_ctype_char_ = Box::leak(Box::new(<std_ctype_char_>::zero_init()));
                std_ctype_char_::constructor_1(__p, std::ptr::null(), false, 0_usize);
                __p
            })
            .cast_const();
        }
        return base_ptr!(
            {
                let __p: *mut std_ctype_byname_char_ =
                    Box::leak(Box::new(<std_ctype_byname_char_>::zero_init()));
                std_ctype_byname_char_::constructor_2(__p, LvalueRef::bind(name), 0_usize);
                __p
            },
            __base
        ) as *const std_ctype_char_;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_standard_facet_std_numpunct_char__ {
    __empty: EmptyObject,
}
impl std___cpp2rust_standard_facet_std_numpunct_char__ {
    pub unsafe fn make(loc: LvalueRef<Const<std_locale>>) -> *const std_numpunct_char_ {
        let loc = loc.as_ptr() as *const std_locale;
        let name: *const Vec<libc::c_char> =
            (std_locale::__name_of(LvalueRef::bind(&raw const (*loc)), 2 as i32)).as_ptr()
                as *const Vec<libc::c_char>;
        if __cpp2rust_is_classic_92(LvalueRef::bind(name)) {
            return ({
                let __p: *mut std_numpunct_char_ =
                    Box::leak(Box::new(<std_numpunct_char_>::zero_init()));
                std_numpunct_char_::constructor_1(__p, 0_usize);
                __p
            })
            .cast_const();
        }
        return base_ptr!(
            {
                let __p: *mut std_numpunct_byname_char_ =
                    Box::leak(Box::new(<std_numpunct_byname_char_>::zero_init()));
                std_numpunct_byname_char_::constructor_2(__p, LvalueRef::bind(name), 0_usize);
                __p
            },
            __base
        ) as *const std_numpunct_char_;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_standard_facet_std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char____
{
    __empty: EmptyObject,
}
impl std___cpp2rust_standard_facet_std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char____ { pub unsafe fn make ( _a0: LvalueRef<Const<std_locale >>, ) -> *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___ { let _a0 =  _a0.as_ptr() as *const std_locale  ; return ( { let __p: *mut std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___  = Box::leak(Box::new(<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___ >::zero_init())); std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::constructor_1(__p, 0_usize ) ;
__p } ) .cast_const() ;
} }
pub unsafe fn __cpp2rust_find_facet_100(
    loc: LvalueRef<Const<std_locale>>,
) -> *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___ {
    let loc = loc.as_ptr() as *const std_locale;
    let mut found: *const std_locale_facet = std_locale::__find(
        LvalueRef::bind(&raw const (*loc)),
        LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut id_101))),
    );
    if (found).is_null() {
        found =  base_ptr!(std___cpp2rust_standard_facet_std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char____::make ( LvalueRef ::bind ( loc ) , ) , __base) as *const std_locale_facet   ;
        if (found).is_null() {
            return std::ptr::null();
        }
        found = std_locale::__add(
            LvalueRef::bind(&raw const (*loc)),
            LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut id_101))),
            found,
        );
    }
    return {
        let __p = found;
        if __p.is_null() {
            std::ptr::null()
        } else {
            let __p = __p as *mut std_locale_facet;
            let __f = (*__p).__vptr.get().__cast;
            __f(
                __p,
                ::std::any::TypeId::of::<
                    std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___,
                >(),
            )
                as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___
        }
    };
}
pub unsafe fn __cpp2rust_find_facet_102(
    loc: LvalueRef<Const<std_locale>>,
) -> *const std_numpunct_char_ {
    let loc = loc.as_ptr() as *const std_locale;
    let mut found: *const std_locale_facet = std_locale::__find(
        LvalueRef::bind(&raw const (*loc)),
        LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut id_103))),
    );
    if (found).is_null() {
        found = base_ptr!(
            std___cpp2rust_standard_facet_std_numpunct_char__::make(LvalueRef::bind(loc),),
            __base
        ) as *const std_locale_facet;
        if (found).is_null() {
            return std::ptr::null();
        }
        found = std_locale::__add(
            LvalueRef::bind(&raw const (*loc)),
            LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut id_103))),
            found,
        );
    }
    return {
        let __p = found;
        if __p.is_null() {
            std::ptr::null()
        } else {
            let __p = __p as *mut std_locale_facet;
            let __f = (*__p).__vptr.get().__cast;
            __f(__p, ::std::any::TypeId::of::<std_numpunct_char_>()) as *const std_numpunct_char_
        }
    };
}
pub unsafe fn __cpp2rust_find_facet_104(
    loc: LvalueRef<Const<std_locale>>,
) -> *const std_ctype_char_ {
    let loc = loc.as_ptr() as *const std_locale;
    let mut found: *const std_locale_facet = std_locale::__find(
        LvalueRef::bind(&raw const (*loc)),
        LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut id_105))),
    );
    if (found).is_null() {
        found = base_ptr!(
            std___cpp2rust_standard_facet_std_ctype_char__::make(LvalueRef::bind(loc),),
            __base
        ) as *const std_locale_facet;
        if (found).is_null() {
            return std::ptr::null();
        }
        found = std_locale::__add(
            LvalueRef::bind(&raw const (*loc)),
            LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut id_105))),
            found,
        );
    }
    return {
        let __p = found;
        if __p.is_null() {
            std::ptr::null()
        } else {
            let __p = __p as *mut std_locale_facet;
            let __f = (*__p).__vptr.get().__cast;
            __f(__p, ::std::any::TypeId::of::<std_ctype_char_>()) as *const std_ctype_char_
        }
    };
}
pub unsafe fn use_facet_106(
    loc: LvalueRef<Const<std_locale>>,
) -> LvalueRef<Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>> {
    let loc = loc.as_ptr() as *const std_locale;
    let mut found: *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___ =
        __cpp2rust_find_facet_100(LvalueRef::bind(loc));
    if (found).is_null() {
        ::libcc2rs::throw_unsafe(
            {
                let __p: *mut std_bad_cast = Box::leak(Box::new(<std_bad_cast>::zero_init()));
                std_bad_cast::constructor_1(__p);
                __p
            },
            "bad_cast",
            [
                ("St8bad_cast", |__p| Box::new(__p)),
                ("St9exception", |__p| {
                    Box::new(base_ptr!(__p, __base) as *mut std_exception)
                }),
            ],
        );
    }
    return LvalueRef::bind(&(*found));
}
pub unsafe fn use_facet_107(
    loc: LvalueRef<Const<std_locale>>,
) -> LvalueRef<Const<std_numpunct_char_>> {
    let loc = loc.as_ptr() as *const std_locale;
    let mut found: *const std_numpunct_char_ = __cpp2rust_find_facet_102(LvalueRef::bind(loc));
    if (found).is_null() {
        ::libcc2rs::throw_unsafe(
            {
                let __p: *mut std_bad_cast = Box::leak(Box::new(<std_bad_cast>::zero_init()));
                std_bad_cast::constructor_1(__p);
                __p
            },
            "bad_cast",
            [
                ("St8bad_cast", |__p| Box::new(__p)),
                ("St9exception", |__p| {
                    Box::new(base_ptr!(__p, __base) as *mut std_exception)
                }),
            ],
        );
    }
    return LvalueRef::bind(&(*found));
}
pub unsafe fn use_facet_108(
    loc: LvalueRef<Const<std_locale>>,
) -> LvalueRef<Const<std_ctype_char_>> {
    let loc = loc.as_ptr() as *const std_locale;
    let mut found: *const std_ctype_char_ = __cpp2rust_find_facet_104(LvalueRef::bind(loc));
    if (found).is_null() {
        ::libcc2rs::throw_unsafe(
            {
                let __p: *mut std_bad_cast = Box::leak(Box::new(<std_bad_cast>::zero_init()));
                std_bad_cast::constructor_1(__p);
                __p
            },
            "bad_cast",
            [
                ("St8bad_cast", |__p| Box::new(__p)),
                ("St9exception", |__p| {
                    Box::new(base_ptr!(__p, __base) as *mut std_exception)
                }),
            ],
        );
    }
    return LvalueRef::bind(&(*found));
}
static mut locked_81: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { false });
static mut last_90: std::cell::LazyCell<usize> = std::cell::LazyCell::new(|| unsafe { 0_usize });
static mut kinds_94: std::cell::LazyCell<[*const libc::c_char; 12]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            c"LC_CTYPE".as_ptr(),
            c"LC_NUMERIC".as_ptr(),
            c"LC_TIME".as_ptr(),
            c"LC_COLLATE".as_ptr(),
            c"LC_MONETARY".as_ptr(),
            c"LC_MESSAGES".as_ptr(),
            c"LC_PAPER".as_ptr(),
            c"LC_NAME".as_ptr(),
            c"LC_ADDRESS".as_ptr(),
            c"LC_TELEPHONE".as_ptr(),
            c"LC_MEASUREMENT".as_ptr(),
            c"LC_IDENTIFICATION".as_ptr(),
        ]
    });
static mut order_95: std::cell::LazyCell<[i32; 6]> =
    std::cell::LazyCell::new(|| unsafe { [0, 1, 3, 2, 4, 5] });
static mut kinds_96: std::cell::LazyCell<[*const libc::c_char; 6]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            c"LC_CTYPE".as_ptr(),
            c"LC_NUMERIC".as_ptr(),
            c"LC_COLLATE".as_ptr(),
            c"LC_TIME".as_ptr(),
            c"LC_MONETARY".as_ptr(),
            c"LC_MESSAGES".as_ptr(),
        ]
    });
static mut classic_98: std::cell::LazyCell<Box<std_locale>> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: Box<std_locale> = libcc2rs::take_static_value();
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                &mut **std::cell::LazyCell::force_mut(&mut *&raw mut classic_98),
            ))
        });
        __static
    }
});
static classic_98_guard: libcc2rs::StaticGuard = libcc2rs::StaticGuard::new();
static mut global_99: std::cell::LazyCell<Box<std_locale>> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: Box<std_locale> = libcc2rs::take_static_value();
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                &mut **std::cell::LazyCell::force_mut(&mut *&raw mut global_99),
            ))
        });
        __static
    }
});
static global_99_guard: libcc2rs::StaticGuard = libcc2rs::StaticGuard::new();
#[repr(C)]
#[derive(TypeTraits)]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
pub struct std_error_category {
    pub __vptr: VPtr<std_error_category_VTable>,
}
pub struct std_error_category_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std_error_category, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std_error_category),
    pub __destroy: unsafe fn(*mut std_error_category),
    pub name: unsafe fn(LvalueRef<Const<std_error_category>>) -> *const libc::c_char,
    pub message: unsafe fn(LvalueRef<Const<std_error_category>>, *mut Vec<libc::c_char>, i32),
    pub default_error_condition:
        unsafe fn(LvalueRef<Const<std_error_category>>, i32) -> std_error_condition,
    pub equivalent_8: unsafe fn(
        LvalueRef<Const<std_error_category>>,
        i32,
        LvalueRef<Const<std_error_condition>>,
    ) -> bool,
    pub equivalent_9: unsafe fn(
        LvalueRef<Const<std_error_category>>,
        LvalueRef<Const<std_error_code>>,
        i32,
    ) -> bool,
}
impl std_error_category {
    const __VTABLE_0: std_error_category_VTable = std_error_category_VTable {
        __type: TypeInfo::of::<std_error_category>(c"St14error_category"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        name: |__this| pure_virtual_call(),
        message: |__this, __a0, __a1| pure_virtual_call(),
        default_error_condition: |__this, __a0| unsafe {
            std_error_category::default_error_condition(
                LvalueRef::bind(__this.as_ptr() as *const std_error_category),
                __a0,
            )
        },
        equivalent_8: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_8(
                LvalueRef::bind(__this.as_ptr() as *const std_error_category),
                __a0,
                __a1,
            )
        },
        equivalent_9: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_9(
                LvalueRef::bind(__this.as_ptr() as *const std_error_category),
                __a0,
                __a1,
            )
        },
    };
    pub unsafe fn name_virtual(this: LvalueRef<Const<std_error_category>>) -> *const libc::c_char {
        let __f = (*(this.as_ptr() as *const std_error_category))
            .__vptr
            .get()
            .name;
        __f(this)
    }
    pub unsafe fn message_virtual(
        this: LvalueRef<Const<std_error_category>>,
        __a0: *mut Vec<libc::c_char>,
        __a1: i32,
    ) {
        let __f = (*(this.as_ptr() as *const std_error_category))
            .__vptr
            .get()
            .message;
        __f(this, __a0, __a1)
    }
    pub unsafe fn default_error_condition_virtual(
        this: LvalueRef<Const<std_error_category>>,
        __a0: i32,
    ) -> std_error_condition {
        let __f = (*(this.as_ptr() as *const std_error_category))
            .__vptr
            .get()
            .default_error_condition;
        __f(this, __a0)
    }
    pub unsafe fn equivalent_8_virtual(
        this: LvalueRef<Const<std_error_category>>,
        __a0: i32,
        __a1: LvalueRef<Const<std_error_condition>>,
    ) -> bool {
        let __f = (*(this.as_ptr() as *const std_error_category))
            .__vptr
            .get()
            .equivalent_8;
        __f(this, __a0, __a1)
    }
    pub unsafe fn equivalent_9_virtual(
        this: LvalueRef<Const<std_error_category>>,
        __a0: LvalueRef<Const<std_error_code>>,
        __a1: i32,
    ) -> bool {
        let __f = (*(this.as_ptr() as *const std_error_category))
            .__vptr
            .get()
            .equivalent_9;
        __f(this, __a0, __a1)
    }
}
impl std_error_category {
    unsafe fn delete_virtual(__p: *mut std_error_category) {
        let __p = __p as *mut std_error_category;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_error_category {
    unsafe fn destroy_virtual(this: LvalueRef<std_error_category>) {
        let __p = this.as_ptr() as *mut std_error_category;
        let __p = __p as *mut std_error_category;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_error_category {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std_error_category::__VTABLE_0));
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_error_category>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_error_category;
        let other = other.as_ptr() as *const std_error_category;
        return (this) == (other);
    }
    pub unsafe fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_error_category>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.as_ptr() as *const std_error_category;
        let other = other.as_ptr() as *const std_error_category;
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&(this), &(other)));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_error_condition {
    value_: i32,
    category_: *const std_error_category,
}
impl std_error_condition {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let category = category.as_ptr() as *const std_error_category;
        (&raw mut (*this).value_).write(value);
        (&raw mut (*this).category_).write(category);
    }
    pub unsafe fn assign(
        this: LvalueRef<Self>,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let this = this.as_ptr() as *mut std_error_condition;
        let category = category.as_ptr() as *const std_error_category;
        (*this).value_ = value;
        (*this).category_ = category;
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_error_condition;
        std_error_condition::assign(
            LvalueRef::bind(this),
            0,
            LvalueRef::bind((generic_category_109()).as_ptr() as *const std_error_category),
        );
    }
    pub unsafe fn value(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const std_error_condition;
        return (*this).value_;
    }
    pub unsafe fn category(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_error_category>> {
        let this = this.as_ptr() as *const std_error_condition;
        return LvalueRef::bind(&(*(*this).category_));
    }
    pub unsafe fn message(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *const std_error_condition;
        {
            let _arg0: i32 = (*this).value_;
            std_error_category::message_virtual(
                LvalueRef::bind(&raw const (*(*this).category_)),
                __return,
                _arg0,
            )
        };
        return;
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_error_condition;
        return ((*this).value_) != (0);
    }
}
impl Default for std_error_condition {
    fn default() -> Self {
        unsafe {
            std_error_condition {
                value_: 0,
                category_: ((generic_category_109()).as_ptr() as *const std_error_category),
            }
        }
    }
}
impl std_error_code {
    pub unsafe fn constructor_3_1(this: *mut Self, mut e: std_io_errc) {
        this.write({
            temporary!(__tmp_29: std_error_code = ZeroInitialization::zero_init());
            *(temporary!(__tmp_29 = make_error_code_110(e,)))
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_error_code {
    value_: i32,
    category_: *const std_error_category,
}
impl std_error_code {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let category = category.as_ptr() as *const std_error_category;
        (&raw mut (*this).value_).write(value);
        (&raw mut (*this).category_).write(category);
    }
    pub unsafe fn assign(
        this: LvalueRef<Self>,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let this = this.as_ptr() as *mut std_error_code;
        let category = category.as_ptr() as *const std_error_category;
        (*this).value_ = value;
        (*this).category_ = category;
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_error_code;
        std_error_code::assign(
            LvalueRef::bind(this),
            0,
            LvalueRef::bind((system_category_111()).as_ptr() as *const std_error_category),
        );
    }
    pub unsafe fn value(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const std_error_code;
        return (*this).value_;
    }
    pub unsafe fn category(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_error_category>> {
        let this = this.as_ptr() as *const std_error_code;
        return LvalueRef::bind(&(*(*this).category_));
    }
    pub unsafe fn default_error_condition(this: LvalueRef<Const<Self>>) -> std_error_condition {
        let this = this.as_ptr() as *const std_error_code;
        return {
            let _code: i32 = (*this).value_;
            std_error_category::default_error_condition_virtual(
                LvalueRef::bind(&raw const (*(*this).category_)),
                _code,
            )
        };
    }
    pub unsafe fn message(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *const std_error_code;
        {
            let _arg0: i32 = (*this).value_;
            std_error_category::message_virtual(
                LvalueRef::bind(&raw const (*(*this).category_)),
                __return,
                _arg0,
            )
        };
        return;
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_error_code;
        return ((*this).value_) != (0);
    }
}
impl Default for std_error_code {
    fn default() -> Self {
        unsafe {
            std_error_code {
                value_: 0,
                category_: ((system_category_111()).as_ptr() as *const std_error_category),
            }
        }
    }
}
pub unsafe fn operator_eq_112(
    a: LvalueRef<Const<std_error_condition>>,
    b: LvalueRef<Const<std_error_condition>>,
) -> bool {
    let a = a.as_ptr() as *const std_error_condition;
    let b = b.as_ptr() as *const std_error_condition;
    return ({
        let __object = &raw const (*((std_error_condition::category(LvalueRef::bind(
            &raw const (*a),
        )))
        .as_ptr() as *const std_error_category));
        let _other: *const std_error_category =
            (std_error_condition::category(LvalueRef::bind(&raw const (*b)))).as_ptr()
                as *const std_error_category;
        std_error_category::operator_eq(LvalueRef::bind(__object), LvalueRef::bind(_other))
    }) && ((std_error_condition::value(LvalueRef::bind(&raw const (*a))))
        == (std_error_condition::value(LvalueRef::bind(&raw const (*b)))));
}
impl std_error_category {
    pub unsafe fn default_error_condition(
        this: LvalueRef<Const<Self>>,
        mut code: i32,
    ) -> std_error_condition {
        let this = this.as_ptr() as *const std_error_category;
        return {
            let mut __v: std_error_condition = ZeroInitialization::zero_init();
            std_error_condition::constructor_2(&raw mut __v, code, LvalueRef::bind(&(*this)));
            __v
        };
    }
}
impl std_error_category {
    pub unsafe fn equivalent_8(
        this: LvalueRef<Const<Self>>,
        mut code: i32,
        condition: LvalueRef<Const<std_error_condition>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_error_category;
        let condition = condition.as_ptr() as *const std_error_condition;
        return {
            temporary!(__tmp_30: std_error_condition = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_30 = std_error_category::default_error_condition_virtual(
                        LvalueRef::bind(this),
                        code,
                    )
                );
                operator_eq_112(LvalueRef::bind(&mut __tmp_30), LvalueRef::bind(condition))
            }
        };
    }
}
impl std_error_category {
    pub unsafe fn equivalent_9(
        this: LvalueRef<Const<Self>>,
        code: LvalueRef<Const<std_error_code>>,
        mut condition: i32,
    ) -> bool {
        let this = this.as_ptr() as *const std_error_category;
        let code = code.as_ptr() as *const std_error_code;
        return (std_error_category::operator_eq(
            LvalueRef::bind(&raw const (*this)),
            LvalueRef::bind(
                (std_error_code::category(LvalueRef::bind(&raw const (*code)))).as_ptr()
                    as *const std_error_category,
            ),
        )) && ((std_error_code::value(LvalueRef::bind(&raw const (*code)))) == (condition));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_generic_category {
    pub __base: std_error_category,
}
impl std___cpp2rust_generic_category {
    const __VTABLE_0: std_error_category_VTable = std_error_category_VTable {
        __type: TypeInfo::of::<std___cpp2rust_generic_category>(c"St27__cpp2rust_generic_category"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_generic_category, __base)
                as *mut std___cpp2rust_generic_category;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_generic_category>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_generic_category, __base)
                as *mut std___cpp2rust_generic_category;
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_generic_category, __base)
                as *mut std___cpp2rust_generic_category;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        name: |__this| unsafe {
            std___cpp2rust_generic_category::name(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_error_category,
                std___cpp2rust_generic_category,
                __base
            )
                as *const std___cpp2rust_generic_category))
        },
        message: |__this, __a0, __a1| unsafe {
            std___cpp2rust_generic_category::message(
                LvalueRef::bind(derived_ptr!(
                    __this.as_ptr() as *const std_error_category,
                    std___cpp2rust_generic_category,
                    __base
                ) as *const std___cpp2rust_generic_category),
                __a0,
                __a1,
            )
        },
        default_error_condition: |__this, __a0| unsafe {
            std_error_category::default_error_condition(
                LvalueRef::bind(__this.as_ptr() as *const std_error_category),
                __a0,
            )
        },
        equivalent_8: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_8(
                LvalueRef::bind(__this.as_ptr() as *const std_error_category),
                __a0,
                __a1,
            )
        },
        equivalent_9: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_9(
                LvalueRef::bind(__this.as_ptr() as *const std_error_category),
                __a0,
                __a1,
            )
        },
    };
    pub unsafe fn name_virtual(
        this: LvalueRef<Const<std___cpp2rust_generic_category>>,
    ) -> *const libc::c_char {
        std_error_category::name_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std___cpp2rust_generic_category,
            __base
        ) as *const std_error_category))
    }
    pub unsafe fn message_virtual(
        this: LvalueRef<Const<std___cpp2rust_generic_category>>,
        __a0: *mut Vec<libc::c_char>,
        __a1: i32,
    ) {
        std_error_category::message_virtual(
            LvalueRef::bind(base_ptr!(
                this.as_ptr() as *const std___cpp2rust_generic_category,
                __base
            ) as *const std_error_category),
            __a0,
            __a1,
        )
    }
}
impl std___cpp2rust_generic_category {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_generic_category) {
        let __p = base_ptr!(__p, __base) as *mut std_error_category;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_generic_category {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_generic_category>) {
        let __p = this.as_ptr() as *mut std___cpp2rust_generic_category;
        let __p = base_ptr!(__p, __base) as *mut std_error_category;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_generic_category {
    pub unsafe fn name(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std___cpp2rust_generic_category;
        return c"generic".as_ptr();
    }
    pub unsafe fn message(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
        mut code: i32,
    ) {
        let this = this.as_ptr() as *const std___cpp2rust_generic_category;
        __return.write({
            let mut __tmp_31 = { (libc::strerror(code)).cast_const() };
            std::slice::from_raw_parts(
                __tmp_31,
                (0..).take_while(|&i| *(__tmp_31).add(i) != 0).count() + 1,
            )
            .to_vec()
        });
        return;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_error_category::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std___cpp2rust_generic_category::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_system_category {
    pub __base: std_error_category,
}
impl std___cpp2rust_system_category {
    const __VTABLE_0: std_error_category_VTable = std_error_category_VTable {
        __type: TypeInfo::of::<std___cpp2rust_system_category>(c"St26__cpp2rust_system_category"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_system_category, __base)
                as *mut std___cpp2rust_system_category;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_system_category>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_system_category, __base)
                as *mut std___cpp2rust_system_category;
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_system_category, __base)
                as *mut std___cpp2rust_system_category;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        name: |__this| unsafe {
            std___cpp2rust_system_category::name(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_error_category,
                std___cpp2rust_system_category,
                __base
            )
                as *const std___cpp2rust_system_category))
        },
        message: |__this, __a0, __a1| unsafe {
            std___cpp2rust_system_category::message(
                LvalueRef::bind(derived_ptr!(
                    __this.as_ptr() as *const std_error_category,
                    std___cpp2rust_system_category,
                    __base
                ) as *const std___cpp2rust_system_category),
                __a0,
                __a1,
            )
        },
        default_error_condition: |__this, __a0| unsafe {
            std___cpp2rust_system_category::default_error_condition(
                LvalueRef::bind(derived_ptr!(
                    __this.as_ptr() as *const std_error_category,
                    std___cpp2rust_system_category,
                    __base
                ) as *const std___cpp2rust_system_category),
                __a0,
            )
        },
        equivalent_8: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_8(
                LvalueRef::bind(__this.as_ptr() as *const std_error_category),
                __a0,
                __a1,
            )
        },
        equivalent_9: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_9(
                LvalueRef::bind(__this.as_ptr() as *const std_error_category),
                __a0,
                __a1,
            )
        },
    };
    pub unsafe fn name_virtual(
        this: LvalueRef<Const<std___cpp2rust_system_category>>,
    ) -> *const libc::c_char {
        std_error_category::name_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std___cpp2rust_system_category,
            __base
        ) as *const std_error_category))
    }
    pub unsafe fn message_virtual(
        this: LvalueRef<Const<std___cpp2rust_system_category>>,
        __a0: *mut Vec<libc::c_char>,
        __a1: i32,
    ) {
        std_error_category::message_virtual(
            LvalueRef::bind(base_ptr!(
                this.as_ptr() as *const std___cpp2rust_system_category,
                __base
            ) as *const std_error_category),
            __a0,
            __a1,
        )
    }
    pub unsafe fn default_error_condition_virtual(
        this: LvalueRef<Const<std___cpp2rust_system_category>>,
        __a0: i32,
    ) -> std_error_condition {
        std_error_category::default_error_condition_virtual(
            LvalueRef::bind(base_ptr!(
                this.as_ptr() as *const std___cpp2rust_system_category,
                __base
            ) as *const std_error_category),
            __a0,
        )
    }
}
impl std___cpp2rust_system_category {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_system_category) {
        let __p = base_ptr!(__p, __base) as *mut std_error_category;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_system_category {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_system_category>) {
        let __p = this.as_ptr() as *mut std___cpp2rust_system_category;
        let __p = base_ptr!(__p, __base) as *mut std_error_category;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_system_category {
    pub unsafe fn name(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std___cpp2rust_system_category;
        return c"system".as_ptr();
    }
    pub unsafe fn message(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
        mut code: i32,
    ) {
        let this = this.as_ptr() as *const std___cpp2rust_system_category;
        __return.write({
            let mut __tmp_32 = { (libc::strerror(code)).cast_const() };
            std::slice::from_raw_parts(
                __tmp_32,
                (0..).take_while(|&i| *(__tmp_32).add(i) != 0).count() + 1,
            )
            .to_vec()
        });
        return;
    }
    pub unsafe fn default_error_condition(
        this: LvalueRef<Const<Self>>,
        mut code: i32,
    ) -> std_error_condition {
        let this = this.as_ptr() as *const std___cpp2rust_system_category;
        let mut known: bool = ((code) >= (0))
            && ((code) <= (libc::EHWPOISON))
            && ((code) != (41))
            && ((code) != (58));
        if known {
            return {
                let mut __v: std_error_condition = ZeroInitialization::zero_init();
                std_error_condition::constructor_2(
                    &raw mut __v,
                    code,
                    LvalueRef::bind((generic_category_109()).as_ptr() as *const std_error_category),
                );
                __v
            };
        }
        return {
            let mut __v: std_error_condition = ZeroInitialization::zero_init();
            std_error_condition::constructor_2(
                &raw mut __v,
                code,
                LvalueRef::bind(&(*this).__base),
            );
            __v
        };
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_error_category::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std___cpp2rust_system_category::__VTABLE_0));
    }
}
pub unsafe fn generic_category_109() -> LvalueRef<Const<std_error_category>> {
    std::cell::LazyCell::force(&*&raw const category_113);
    return LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut category_113)).__base);
}
pub unsafe fn system_category_111() -> LvalueRef<Const<std_error_category>> {
    std::cell::LazyCell::force(&*&raw const category_114);
    return LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut category_114)).__base);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_system_error {
    pub __base: std_runtime_error,
    code_: std_error_code,
}
impl std_system_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_system_error>(c"St12system_error"),
        __cast: |__this, __type| unsafe {
            let __p =
                derived_ptr!(__this, std_system_error, __base.__base) as *mut std_system_error;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_system_error>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_runtime_error>() {
                return (base_ptr!(__p, __base) as *mut std_runtime_error).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p =
                derived_ptr!(__this, std_system_error, __base.__base) as *mut std_system_error;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p =
                derived_ptr!(__this, std_system_error, __base.__base) as *mut std_system_error;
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
}
impl std_system_error {
    unsafe fn delete_virtual(__p: *mut std_system_error) {
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_system_error {
    unsafe fn destroy_virtual(this: LvalueRef<std_system_error>) {
        let __p = this.as_ptr() as *mut std_system_error;
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_system_error {
    pub unsafe fn constructor_1(this: *mut Self, mut code: std_error_code) {
        {
            temporary!(__tmp_33: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_runtime_error::constructor_1(
                &raw mut (*this).__base,
                LvalueRef::bind(temporary!(
                    __tmp_33,
                    std_error_code::message(LvalueRef::bind(&raw const code), &raw mut __tmp_33,)
                )),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_system_error::__VTABLE_0));
        (&raw mut (*this).code_).write(code);
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut code: std_error_code,
        what: LvalueRef<Const<Vec<libc::c_char>>>,
    ) {
        let what = what.as_ptr() as *const Vec<libc::c_char>;
        {
            temporary!(__tmp_35: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_34: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_runtime_error::constructor_1(
                &raw mut (*this).__base,
                LvalueRef::bind(temporary!(
                    __tmp_34 = {
                        let mut __s = {
                            let mut __tmp2 = (*what).clone();
                            __tmp2.pop();
                            __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                                c": ".as_ptr(),
                                (0..).position(|i| *(c": ".as_ptr()).add(i) == 0).unwrap(),
                            ));
                            __tmp2.push(0);
                            __tmp2
                        };
                        __s.append_chars(
                            (*temporary!(
                                __tmp_35,
                                std_error_code::message(
                                    LvalueRef::bind(&raw const code),
                                    &raw mut __tmp_35,
                                )
                            ))
                            .chars(),
                        );
                        __s
                    }
                )),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_system_error::__VTABLE_0));
        (&raw mut (*this).code_).write(code);
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        mut code: std_error_code,
        mut what: *const libc::c_char,
    ) {
        {
            temporary!(__tmp_36: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_system_error::constructor_2(
                this,
                code,
                LvalueRef::bind(temporary!(
                    __tmp_36 = std::slice::from_raw_parts(
                        what,
                        (0..).take_while(|&i| *(what).add(i) != 0).count() + 1
                    )
                    .to_vec()
                )),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let category = category.as_ptr() as *const std_error_category;
        std_system_error::constructor_1(this, {
            let mut __v: std_error_code = ZeroInitialization::zero_init();
            std_error_code::constructor_2(&raw mut __v, value, LvalueRef::bind(category));
            __v
        });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
        what: LvalueRef<Const<Vec<libc::c_char>>>,
    ) {
        let category = category.as_ptr() as *const std_error_category;
        let what = what.as_ptr() as *const Vec<libc::c_char>;
        std_system_error::constructor_2(
            this,
            {
                let mut __v: std_error_code = ZeroInitialization::zero_init();
                std_error_code::constructor_2(&raw mut __v, value, LvalueRef::bind(category));
                __v
            },
            LvalueRef::bind(what),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
    }
    pub unsafe fn constructor_6(
        this: *mut Self,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
        mut what: *const libc::c_char,
    ) {
        let category = category.as_ptr() as *const std_error_category;
        {
            temporary!(__tmp_37: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_system_error::constructor_2(
                this,
                {
                    let mut __v: std_error_code = ZeroInitialization::zero_init();
                    std_error_code::constructor_2(&raw mut __v, value, LvalueRef::bind(category));
                    __v
                },
                LvalueRef::bind(temporary!(
                    __tmp_37 = std::slice::from_raw_parts(
                        what,
                        (0..).take_while(|&i| *(what).add(i) != 0).count() + 1
                    )
                    .to_vec()
                )),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
    }
    pub unsafe fn code(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_error_code>> {
        let this = this.as_ptr() as *const std_system_error;
        return LvalueRef::bind(&(*this).code_);
    }
    pub unsafe fn constructor_8(this: *mut Self, _a0: LvalueRef<Const<std_system_error>>) {
        let _a0 = _a0.as_ptr() as *const std_system_error;
        std_runtime_error::constructor_3(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_system_error::__VTABLE_0));
        (&raw mut (*this).code_).write((*_a0).code_);
    }
    pub unsafe fn constructor_9(this: *mut Self, _a0: RvalueRef<std_system_error>) {
        let _a0 = _a0.as_ptr() as *mut std_system_error;
        std_runtime_error::constructor_4(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_system_error::__VTABLE_0));
        (&raw mut (*this).code_).write((*_a0).code_);
    }
}
static mut category_113: std::cell::LazyCell<std___cpp2rust_generic_category> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: std___cpp2rust_generic_category = {
                let mut __v: std___cpp2rust_generic_category = ZeroInitialization::zero_init();
                std___cpp2rust_generic_category::constructor_1(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    std::cell::LazyCell::force_mut(&mut *&raw mut category_113),
                ))
            });
            __static
        }
    });
static mut category_114: std::cell::LazyCell<std___cpp2rust_system_category> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: std___cpp2rust_system_category = {
                let mut __v: std___cpp2rust_system_category = ZeroInitialization::zero_init();
                std___cpp2rust_system_category::constructor_1(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    std::cell::LazyCell::force_mut(&mut *&raw mut category_114),
                ))
            });
            __static
        }
    });
pub type std__Ios_Fmtflags = i32;
pub const std__Ios_Fmtflags__S_boolalpha: std__Ios_Fmtflags = 1;
pub const std__Ios_Fmtflags__S_dec: std__Ios_Fmtflags = 2;
pub const std__Ios_Fmtflags__S_fixed: std__Ios_Fmtflags = 4;
pub const std__Ios_Fmtflags__S_hex: std__Ios_Fmtflags = 8;
pub const std__Ios_Fmtflags__S_internal: std__Ios_Fmtflags = 16;
pub const std__Ios_Fmtflags__S_left: std__Ios_Fmtflags = 32;
pub const std__Ios_Fmtflags__S_oct: std__Ios_Fmtflags = 64;
pub const std__Ios_Fmtflags__S_right: std__Ios_Fmtflags = 128;
pub const std__Ios_Fmtflags__S_scientific: std__Ios_Fmtflags = 256;
pub const std__Ios_Fmtflags__S_showbase: std__Ios_Fmtflags = 512;
pub const std__Ios_Fmtflags__S_showpoint: std__Ios_Fmtflags = 1024;
pub const std__Ios_Fmtflags__S_showpos: std__Ios_Fmtflags = 2048;
pub const std__Ios_Fmtflags__S_skipws: std__Ios_Fmtflags = 4096;
pub const std__Ios_Fmtflags__S_unitbuf: std__Ios_Fmtflags = 8192;
pub const std__Ios_Fmtflags__S_uppercase: std__Ios_Fmtflags = 16384;
pub unsafe fn operator_bitand_115(
    mut a: std__Ios_Fmtflags,
    mut b: std__Ios_Fmtflags,
) -> std__Ios_Fmtflags {
    return ((a as i32) & (b as i32)) as std__Ios_Fmtflags;
}
pub unsafe fn operator_bitor_116(
    mut a: std__Ios_Fmtflags,
    mut b: std__Ios_Fmtflags,
) -> std__Ios_Fmtflags {
    return ((a as i32) | (b as i32)) as std__Ios_Fmtflags;
}
pub unsafe fn operator_bitnot_117(mut a: std__Ios_Fmtflags) -> std__Ios_Fmtflags {
    return (!(a as i32)) as std__Ios_Fmtflags;
}
pub unsafe fn operator_bitor_assign_118(
    a: LvalueRef<std__Ios_Fmtflags>,
    mut b: std__Ios_Fmtflags,
) -> LvalueRef<Const<std__Ios_Fmtflags>> {
    let a = a.as_ptr() as *mut std__Ios_Fmtflags;
    return LvalueRef::bind(
        match (
            {
                {
                    let _a: std__Ios_Fmtflags = *a;
                    operator_bitor_116(_a, b)
                }
            },
            a as *mut std__Ios_Fmtflags,
        ) {
            (__tmp_39, __tmp_38) => {
                __tmp_38.write(__tmp_39);
                __tmp_38
            }
        },
    );
}
pub unsafe fn operator_bitand_assign_119(
    a: LvalueRef<std__Ios_Fmtflags>,
    mut b: std__Ios_Fmtflags,
) -> LvalueRef<Const<std__Ios_Fmtflags>> {
    let a = a.as_ptr() as *mut std__Ios_Fmtflags;
    return LvalueRef::bind(
        match (
            {
                {
                    let _a: std__Ios_Fmtflags = *a;
                    operator_bitand_115(_a, b)
                }
            },
            a as *mut std__Ios_Fmtflags,
        ) {
            (__tmp_41, __tmp_40) => {
                __tmp_40.write(__tmp_41);
                __tmp_40
            }
        },
    );
}
pub type std__Ios_Openmode = i32;
pub const std__Ios_Openmode__S_app: std__Ios_Openmode = 1;
pub const std__Ios_Openmode__S_ate: std__Ios_Openmode = 2;
pub const std__Ios_Openmode__S_bin: std__Ios_Openmode = 4;
pub const std__Ios_Openmode__S_in: std__Ios_Openmode = 8;
pub const std__Ios_Openmode__S_out: std__Ios_Openmode = 16;
pub const std__Ios_Openmode__S_trunc: std__Ios_Openmode = 32;
pub const std__Ios_Openmode__S_noreplace: std__Ios_Openmode = 64;
pub unsafe fn operator_bitand_120(
    mut a: std__Ios_Openmode,
    mut b: std__Ios_Openmode,
) -> std__Ios_Openmode {
    return ((a as i32) & (b as i32)) as std__Ios_Openmode;
}
pub unsafe fn operator_bitor_121(
    mut a: std__Ios_Openmode,
    mut b: std__Ios_Openmode,
) -> std__Ios_Openmode {
    return ((a as i32) | (b as i32)) as std__Ios_Openmode;
}
pub type std__Ios_Iostate = i32;
pub const std__Ios_Iostate__S_goodbit: std__Ios_Iostate = 0;
pub const std__Ios_Iostate__S_badbit: std__Ios_Iostate = 1;
pub const std__Ios_Iostate__S_eofbit: std__Ios_Iostate = 2;
pub const std__Ios_Iostate__S_failbit: std__Ios_Iostate = 4;
pub unsafe fn operator_bitand_122(
    mut a: std__Ios_Iostate,
    mut b: std__Ios_Iostate,
) -> std__Ios_Iostate {
    return ((a as i32) & (b as i32)) as std__Ios_Iostate;
}
pub unsafe fn operator_bitor_123(
    mut a: std__Ios_Iostate,
    mut b: std__Ios_Iostate,
) -> std__Ios_Iostate {
    return ((a as i32) | (b as i32)) as std__Ios_Iostate;
}
pub unsafe fn operator_bitor_assign_124(
    a: LvalueRef<std__Ios_Iostate>,
    mut b: std__Ios_Iostate,
) -> LvalueRef<Const<std__Ios_Iostate>> {
    let a = a.as_ptr() as *mut std__Ios_Iostate;
    return LvalueRef::bind(
        match (
            {
                {
                    let _a: std__Ios_Iostate = *a;
                    operator_bitor_123(_a, b)
                }
            },
            a as *mut std__Ios_Iostate,
        ) {
            (__tmp_43, __tmp_42) => {
                __tmp_42.write(__tmp_43);
                __tmp_42
            }
        },
    );
}
pub type std__Ios_Seekdir = i32;
pub const std__Ios_Seekdir__S_beg: std__Ios_Seekdir = 0;
pub const std__Ios_Seekdir__S_cur: std__Ios_Seekdir = 1;
pub const std__Ios_Seekdir__S_end: std__Ios_Seekdir = 2;
pub type std_io_errc = i32;
pub const std_io_errc_stream: std_io_errc = 1;
#[repr(C)]
#[derive(TypeTraits)]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_iostream_category {
    pub __base: std_error_category,
}
impl std___cpp2rust_iostream_category {
    const __VTABLE_0: std_error_category_VTable = std_error_category_VTable {
        __type: TypeInfo::of::<std___cpp2rust_iostream_category>(
            c"St28__cpp2rust_iostream_category",
        ),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_iostream_category, __base)
                as *mut std___cpp2rust_iostream_category;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_iostream_category>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_iostream_category, __base)
                as *mut std___cpp2rust_iostream_category;
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_iostream_category, __base)
                as *mut std___cpp2rust_iostream_category;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        name: |__this| unsafe {
            std___cpp2rust_iostream_category::name(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_error_category,
                std___cpp2rust_iostream_category,
                __base
            )
                as *const std___cpp2rust_iostream_category))
        },
        message: |__this, __a0, __a1| unsafe {
            std___cpp2rust_iostream_category::message(
                LvalueRef::bind(derived_ptr!(
                    __this.as_ptr() as *const std_error_category,
                    std___cpp2rust_iostream_category,
                    __base
                ) as *const std___cpp2rust_iostream_category),
                __a0,
                __a1,
            )
        },
        default_error_condition: |__this, __a0| unsafe {
            std_error_category::default_error_condition(
                LvalueRef::bind(__this.as_ptr() as *const std_error_category),
                __a0,
            )
        },
        equivalent_8: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_8(
                LvalueRef::bind(__this.as_ptr() as *const std_error_category),
                __a0,
                __a1,
            )
        },
        equivalent_9: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_9(
                LvalueRef::bind(__this.as_ptr() as *const std_error_category),
                __a0,
                __a1,
            )
        },
    };
    pub unsafe fn name_virtual(
        this: LvalueRef<Const<std___cpp2rust_iostream_category>>,
    ) -> *const libc::c_char {
        std_error_category::name_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std___cpp2rust_iostream_category,
            __base
        ) as *const std_error_category))
    }
    pub unsafe fn message_virtual(
        this: LvalueRef<Const<std___cpp2rust_iostream_category>>,
        __a0: *mut Vec<libc::c_char>,
        __a1: i32,
    ) {
        std_error_category::message_virtual(
            LvalueRef::bind(base_ptr!(
                this.as_ptr() as *const std___cpp2rust_iostream_category,
                __base
            ) as *const std_error_category),
            __a0,
            __a1,
        )
    }
}
impl std___cpp2rust_iostream_category {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_iostream_category) {
        let __p = base_ptr!(__p, __base) as *mut std_error_category;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_iostream_category {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_iostream_category>) {
        let __p = this.as_ptr() as *mut std___cpp2rust_iostream_category;
        let __p = base_ptr!(__p, __base) as *mut std_error_category;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_iostream_category {
    pub unsafe fn name(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std___cpp2rust_iostream_category;
        return c"iostream".as_ptr();
    }
    pub unsafe fn message(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
        mut code: i32,
    ) {
        let this = this.as_ptr() as *const std___cpp2rust_iostream_category;
        __return.write({
            let mut __tmp_44 = {
                if (code) == (std_io_errc_stream as i32) {
                    c"iostream error".as_ptr()
                } else {
                    c"Unknown error".as_ptr()
                }
            };
            std::slice::from_raw_parts(
                __tmp_44,
                (0..).take_while(|&i| *(__tmp_44).add(i) != 0).count() + 1,
            )
            .to_vec()
        });
        return;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_error_category::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std___cpp2rust_iostream_category::__VTABLE_0));
    }
}
pub unsafe fn iostream_category_125() -> LvalueRef<Const<std_error_category>> {
    std::cell::LazyCell::force(&*&raw const category_126);
    return LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut category_126)).__base);
}
pub unsafe fn make_error_code_110(mut code: std_io_errc) -> std_error_code {
    return {
        let mut __v: std_error_code = ZeroInitialization::zero_init();
        std_error_code::constructor_2(
            &raw mut __v,
            code as i32,
            LvalueRef::bind((iostream_category_125()).as_ptr() as *const std_error_category),
        );
        __v
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_stream_word {
    pub index: i32,
    pub number: i64,
    pub pointer: *mut ::libc::c_void,
    pub next: *mut std___cpp2rust_stream_word,
}
pub static mut boolalpha_127: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_boolalpha });
pub static mut dec_128: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_dec });
pub static mut fixed_129: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_fixed });
pub static mut hex_130: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_hex });
pub static mut internal_131: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_internal });
pub static mut left_132: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_left });
pub static mut oct_133: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_oct });
pub static mut right_134: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_right });
pub static mut scientific_135: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_scientific });
pub static mut showbase_136: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_showbase });
pub static mut showpoint_137: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_showpoint });
pub static mut showpos_138: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_showpos });
pub static mut skipws_139: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_skipws });
pub static mut unitbuf_140: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_unitbuf });
pub static mut uppercase_141: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_uppercase });
pub static mut adjustfield_142: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let _a: std__Ios_Fmtflags =
                operator_bitor_116(std__Ios_Fmtflags__S_left, std__Ios_Fmtflags__S_right);
            operator_bitor_116(_a, std__Ios_Fmtflags__S_internal)
        }
    });
pub static mut basefield_143: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let _a: std__Ios_Fmtflags =
                operator_bitor_116(std__Ios_Fmtflags__S_dec, std__Ios_Fmtflags__S_oct);
            operator_bitor_116(_a, std__Ios_Fmtflags__S_hex)
        }
    });
pub static mut floatfield_144: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe {
        operator_bitor_116(std__Ios_Fmtflags__S_scientific, std__Ios_Fmtflags__S_fixed)
    });
pub static mut badbit_145: std::cell::LazyCell<std__Ios_Iostate> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Iostate__S_badbit });
pub static mut eofbit_146: std::cell::LazyCell<std__Ios_Iostate> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Iostate__S_eofbit });
pub static mut failbit_147: std::cell::LazyCell<std__Ios_Iostate> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Iostate__S_failbit });
pub static mut goodbit_148: std::cell::LazyCell<std__Ios_Iostate> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Iostate__S_goodbit });
pub static mut app_149: std::cell::LazyCell<std__Ios_Openmode> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Openmode__S_app });
pub static mut ate_150: std::cell::LazyCell<std__Ios_Openmode> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Openmode__S_ate });
pub static mut binary_151: std::cell::LazyCell<std__Ios_Openmode> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Openmode__S_bin });
pub static mut in_152: std::cell::LazyCell<std__Ios_Openmode> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Openmode__S_in });
pub static mut out_153: std::cell::LazyCell<std__Ios_Openmode> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Openmode__S_out });
pub static mut trunc_154: std::cell::LazyCell<std__Ios_Openmode> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Openmode__S_trunc });
pub static mut __noreplace_155: std::cell::LazyCell<std__Ios_Openmode> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Openmode__S_noreplace });
pub static mut beg_156: std::cell::LazyCell<std__Ios_Seekdir> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Seekdir__S_beg });
pub static mut cur_157: std::cell::LazyCell<std__Ios_Seekdir> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Seekdir__S_cur });
pub static mut end_158: std::cell::LazyCell<std__Ios_Seekdir> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Seekdir__S_end });
pub type std_ios_base_event = u32;
pub const std_ios_base_event_erase_event: std_ios_base_event = 0;
pub const std_ios_base_event_imbue_event: std_ios_base_event = 1;
pub const std_ios_base_event_copyfmt_event: std_ios_base_event = 2;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_ios_base_failure {
    pub __base: std_system_error,
}
impl std_ios_base_failure {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_ios_base_failure>(c"NSt8ios_base7failureE"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_ios_base_failure, __base.__base.__base)
                as *mut std_ios_base_failure;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_ios_base_failure>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_system_error>() {
                return (base_ptr!(__p, __base) as *mut std_system_error).cast();
            }
            if __type == ::std::any::TypeId::of::<std_runtime_error>() {
                return (base_ptr!(__p, __base.__base) as *mut std_runtime_error).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_ios_base_failure, __base.__base.__base)
                as *mut std_ios_base_failure;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_ios_base_failure, __base.__base.__base)
                as *mut std_ios_base_failure;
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
}
impl std_ios_base_failure {
    unsafe fn delete_virtual(__p: *mut std_ios_base_failure) {
        let __p = base_ptr!(__p, __base.__base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_ios_base_failure {
    unsafe fn destroy_virtual(this: LvalueRef<std_ios_base_failure>) {
        let __p = this.as_ptr() as *mut std_ios_base_failure;
        let __p = base_ptr!(__p, __base.__base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_ios_base_failure {
    pub unsafe fn constructor_1(
        this: *mut Self,
        message: LvalueRef<Const<Vec<libc::c_char>>>,
        code: LvalueRef<Const<std_error_code>>,
    ) {
        let message = message.as_ptr() as *const Vec<libc::c_char>;
        let code = code.as_ptr() as *const std_error_code;
        std_system_error::constructor_2(&raw mut (*this).__base, *code, LvalueRef::bind(message));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__base.__vptr)
            .write(VPtr::new(&std_ios_base_failure::__VTABLE_0));
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut message: *const libc::c_char,
        code: LvalueRef<Const<std_error_code>>,
    ) {
        let code = code.as_ptr() as *const std_error_code;
        std_system_error::constructor_3(&raw mut (*this).__base, *code, message);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__base.__vptr)
            .write(VPtr::new(&std_ios_base_failure::__VTABLE_0));
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std_ios_base_failure>>) {
        let _a0 = _a0.as_ptr() as *const std_ios_base_failure;
        std_system_error::constructor_8(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__base.__vptr)
            .write(VPtr::new(&std_ios_base_failure::__VTABLE_0));
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_ios_base_failure>) {
        let _a0 = _a0.as_ptr() as *mut std_ios_base_failure;
        std_system_error::constructor_9(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__base.__vptr)
            .write(VPtr::new(&std_ios_base_failure::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std_ios_base_Init {
    __empty: EmptyObject,
}
impl std_ios_base_Init {
    pub unsafe fn constructor_1(this: *mut Self) {
        _ = <Self as Default>::default();
    }
}
impl Destructible for std_ios_base_Init {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_ios_base_Init;
    }
}
impl Default for std_ios_base_Init {
    fn default() -> Self {
        unsafe {
            std_ios_base_Init {
                __empty: EmptyObject::new(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ios_base___callback {
    pub function: Option<unsafe fn(std_ios_base_event, LvalueRef<std_ios_base>, i32)>,
    pub index: i32,
    pub next: *mut std_ios_base___callback,
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_ios_base {
    pub __vptr: VPtr<std_ios_base_VTable>,
    flags_: std__Ios_Fmtflags,
    precision_: isize,
    width_: isize,
    state_: std__Ios_Iostate,
    exceptions_: std__Ios_Iostate,
    callbacks_: *mut std_ios_base___callback,
    words_: *mut std___cpp2rust_stream_word,
    locale_: std_locale,
}
pub struct std_ios_base_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std_ios_base, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std_ios_base),
    pub __destroy: unsafe fn(*mut std_ios_base),
}
impl std_ios_base {
    const __VTABLE_0: std_ios_base_VTable = std_ios_base_VTable {
        __type: TypeInfo::of::<std_ios_base>(c"St8ios_base"),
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
impl std_ios_base {
    unsafe fn delete_virtual(__p: *mut std_ios_base) {
        let __p = __p as *mut std_ios_base;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_ios_base {
    unsafe fn destroy_virtual(this: LvalueRef<std_ios_base>) {
        let __p = this.as_ptr() as *mut std_ios_base;
        let __p = __p as *mut std_ios_base;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_ios_base {
    pub unsafe fn flags_4(this: LvalueRef<Const<Self>>) -> std__Ios_Fmtflags {
        let this = this.as_ptr() as *const std_ios_base;
        return (*this).flags_;
    }
    pub unsafe fn flags_5(
        this: LvalueRef<Self>,
        mut flags: std__Ios_Fmtflags,
    ) -> std__Ios_Fmtflags {
        let this = this.as_ptr() as *mut std_ios_base;
        let mut old: std__Ios_Fmtflags = (*this).flags_;
        (*this).flags_ = flags;
        return old;
    }
    pub unsafe fn setf_6(this: LvalueRef<Self>, mut flags: std__Ios_Fmtflags) -> std__Ios_Fmtflags {
        let this = this.as_ptr() as *mut std_ios_base;
        let mut old: std__Ios_Fmtflags = (*this).flags_;
        {
            let _a: *mut std__Ios_Fmtflags = &mut (*this).flags_;
            operator_bitor_assign_118(LvalueRef::bind(_a), flags)
        };
        return old;
    }
    pub unsafe fn setf_7(
        this: LvalueRef<Self>,
        mut flags: std__Ios_Fmtflags,
        mut mask: std__Ios_Fmtflags,
    ) -> std__Ios_Fmtflags {
        let this = this.as_ptr() as *mut std_ios_base;
        let mut old: std__Ios_Fmtflags = (*this).flags_;
        (*this).flags_ = {
            let _a: std__Ios_Fmtflags = {
                let _a: std__Ios_Fmtflags = (*this).flags_;
                operator_bitand_115(_a, {
                    let _a: std__Ios_Fmtflags = mask;
                    operator_bitnot_117(_a)
                })
            };
            let _b: std__Ios_Fmtflags = {
                let _a: std__Ios_Fmtflags = flags;
                operator_bitand_115(_a, mask)
            };
            operator_bitor_116(_a, _b)
        };
        return old;
    }
    pub unsafe fn unsetf(this: LvalueRef<Self>, mut mask: std__Ios_Fmtflags) {
        let this = this.as_ptr() as *mut std_ios_base;
        {
            let _a: *mut std__Ios_Fmtflags = &mut (*this).flags_;
            operator_bitand_assign_119(LvalueRef::bind(_a), {
                let _a: std__Ios_Fmtflags = mask;
                operator_bitnot_117(_a)
            })
        };
    }
    pub unsafe fn precision_9(this: LvalueRef<Const<Self>>) -> isize {
        let this = this.as_ptr() as *const std_ios_base;
        return (*this).precision_;
    }
    pub unsafe fn precision_10(this: LvalueRef<Self>, mut precision: isize) -> isize {
        let this = this.as_ptr() as *mut std_ios_base;
        let mut old: isize = (*this).precision_;
        (*this).precision_ = precision;
        return old;
    }
    pub unsafe fn width_11(this: LvalueRef<Const<Self>>) -> isize {
        let this = this.as_ptr() as *const std_ios_base;
        return (*this).width_;
    }
    pub unsafe fn width_12(this: LvalueRef<Self>, mut width: isize) -> isize {
        let this = this.as_ptr() as *mut std_ios_base;
        let mut old: isize = (*this).width_;
        (*this).width_ = width;
        return old;
    }
    pub unsafe fn sync_with_stdio(mut sync: bool) -> bool {
        let mut old: bool = *std::cell::LazyCell::force_mut(&mut *&raw mut synced_159);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut synced_159)) = sync;
        return old;
    }
    pub unsafe fn imbue(
        this: LvalueRef<Self>,
        __return: *mut std_locale,
        loc: LvalueRef<Const<std_locale>>,
    ) {
        let this = this.as_ptr() as *mut std_ios_base;
        let loc = loc.as_ptr() as *const std_locale;
        let old: *mut std_locale = __return as *mut std_locale;
        std_locale::constructor_2(__return, LvalueRef::bind(&(*this).locale_));
        let _returned_old = ::libcc2rs::ReturnGuard::new({
            let __object = __return;
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
            }
        });
        std_locale::copy_assign(
            LvalueRef::bind(&raw mut (*this).locale_),
            LvalueRef::bind(loc),
        );
        std_ios_base::__notify(LvalueRef::bind(this), std_ios_base_event_imbue_event);
        _returned_old.release();
        return;
    }
    pub unsafe fn getloc(this: LvalueRef<Const<Self>>, __return: *mut std_locale) {
        let this = this.as_ptr() as *const std_ios_base;
        std_locale::constructor_2(__return, LvalueRef::bind(&(*this).locale_));
        return;
    }
    pub unsafe fn _M_getloc(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_locale>> {
        let this = this.as_ptr() as *const std_ios_base;
        return LvalueRef::bind(&(*this).locale_);
    }
    pub unsafe fn xalloc() -> i32 {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut next_160)).postfix_inc();
    }
    pub unsafe fn iword(this: LvalueRef<Self>, mut index: i32) -> LvalueRef<i64> {
        let this = this.as_ptr() as *mut std_ios_base;
        let word: *mut std___cpp2rust_stream_word =
            (std_ios_base::__word(LvalueRef::bind(this), index)).as_ptr()
                as *mut std___cpp2rust_stream_word;
        std_ios_base::__check_word(LvalueRef::bind(this), index);
        return LvalueRef::bind(&mut (*word).number);
    }
    pub unsafe fn pword(this: LvalueRef<Self>, mut index: i32) -> LvalueRef<*mut ::libc::c_void> {
        let this = this.as_ptr() as *mut std_ios_base;
        let word: *mut std___cpp2rust_stream_word =
            (std_ios_base::__word(LvalueRef::bind(this), index)).as_ptr()
                as *mut std___cpp2rust_stream_word;
        std_ios_base::__check_word(LvalueRef::bind(this), index);
        return LvalueRef::bind(&mut (*word).pointer);
    }
    pub unsafe fn register_callback(
        this: LvalueRef<Self>,
        mut function: Option<unsafe fn(std_ios_base_event, LvalueRef<std_ios_base>, i32)>,
        mut index: i32,
    ) {
        let this = this.as_ptr() as *mut std_ios_base;
        (*this).callbacks_ = Box::leak(Box::new(std_ios_base___callback {
            function: function,
            index: index,
            next: (*this).callbacks_,
        })) as *mut std_ios_base___callback;
    }
    unsafe fn constructor_2(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std_ios_base::__VTABLE_0));
        (&raw mut (*this).flags_).write({
            let _a: std__Ios_Fmtflags = 4096 as std__Ios_Fmtflags;
            operator_bitor_116(_a, 2 as std__Ios_Fmtflags)
        });
        (&raw mut (*this).precision_).write(6_isize);
        (&raw mut (*this).width_).write(0_isize);
        (&raw mut (*this).state_).write(0 as std__Ios_Iostate);
        (&raw mut (*this).exceptions_).write(0 as std__Ios_Iostate);
        (&raw mut (*this).callbacks_).write(std::ptr::null_mut());
        (&raw mut (*this).words_).write(std::ptr::null_mut());
        std_locale::constructor_1(&raw mut (*this).locale_);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).locale_));
            }
        });
    }
    unsafe fn __notify(this: LvalueRef<Self>, mut event: std_ios_base_event) {
        let this = this.as_ptr() as *mut std_ios_base;
        {
            let mut it: *mut std_ios_base___callback = (*this).callbacks_;
            'loop_: while !((it).is_null()) {
                'for_body: {
                    {
                        let _arg2: i32 = (*it).index;
                        ((*it).function).unwrap()(event, LvalueRef::bind(&mut (*this)), _arg2)
                    };
                }
                it = (*it).next;
            }
        }
    }
    unsafe fn __forget(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_ios_base;
        'loop_: while !(((*this).callbacks_).is_null()) {
            let mut next: *mut std_ios_base___callback = (*(*this).callbacks_).next;
            {
                let __p = (*this).callbacks_;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            (*this).callbacks_ = next;
        }
        'loop_: while !(((*this).words_).is_null()) {
            let mut next: *mut std___cpp2rust_stream_word = (*(*this).words_).next;
            {
                let __p = (*this).words_;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            (*this).words_ = next;
        }
    }
    unsafe fn __check_word(this: LvalueRef<Self>, mut index: i32) {
        let this = this.as_ptr() as *mut std_ios_base;
        if ((index) < (0)) || ((index) == (2147483647)) {
            let word: *mut std___cpp2rust_stream_word =
                (std_ios_base::__word(LvalueRef::bind(this), index)).as_ptr()
                    as *mut std___cpp2rust_stream_word;
            (*word).number = 0_i64;
            (*word).pointer = std::ptr::null_mut();
            {
                let _a: *mut std__Ios_Iostate = &mut (*this).state_;
                operator_bitor_assign_124(LvalueRef::bind(_a), 1 as std__Ios_Iostate)
            };
            if ({
                let _a: std__Ios_Iostate = (*this).exceptions_;
                operator_bitand_122(_a, 1 as std__Ios_Iostate)
            }) != 0
            {
                {
                    temporary!(__tmp_45: std_error_code = ZeroInitialization::zero_init());
                    ::libcc2rs::throw_unsafe(
                        {
                            let __p: *mut std_ios_base_failure =
                                Box::leak(Box::new(<std_ios_base_failure>::zero_init()));
                            std_ios_base_failure::constructor_2(
                                __p,
                                c"ios_base::iword".as_ptr(),
                                LvalueRef::bind(temporary!(
                                    __tmp_45,
                                    std_error_code::constructor_3_1(
                                        &raw mut __tmp_45,
                                        std_io_errc_stream
                                    )
                                )),
                            );
                            __p
                        },
                        "failure",
                        [
                            ("NSt8ios_base7failureE", |__p| Box::new(__p)),
                            ("St12system_error", |__p| {
                                Box::new(base_ptr!(__p, __base) as *mut std_system_error)
                            }),
                            ("St13runtime_error", |__p| {
                                Box::new(base_ptr!(__p, __base.__base) as *mut std_runtime_error)
                            }),
                            ("St9exception", |__p| {
                                Box::new(base_ptr!(__p, __base.__base.__base) as *mut std_exception)
                            }),
                        ],
                    )
                };
            }
        }
    }
    unsafe fn __word(
        this: LvalueRef<Self>,
        mut index: i32,
    ) -> LvalueRef<std___cpp2rust_stream_word> {
        let this = this.as_ptr() as *mut std_ios_base;
        {
            let mut it: *mut std___cpp2rust_stream_word = (*this).words_;
            'loop_: while !((it).is_null()) {
                'for_body: {
                    if ((*it).index) == (index) {
                        return LvalueRef::bind(&mut (*it));
                    }
                }
                it = (*it).next;
            }
        }
        (*this).words_ = Box::leak(Box::new(std___cpp2rust_stream_word {
            index: index,
            number: 0_i64,
            pointer: std::ptr::null_mut(),
            next: (*this).words_,
        })) as *mut std___cpp2rust_stream_word;
        return LvalueRef::bind(&mut (*(*this).words_));
    }
    unsafe fn __copy_format(this: LvalueRef<Self>, other: LvalueRef<Const<std_ios_base>>) {
        let this = this.as_ptr() as *mut std_ios_base;
        let other = other.as_ptr() as *const std_ios_base;
        std_ios_base::__forget(LvalueRef::bind(this));
        let mut last: *mut *mut std_ios_base___callback =
            &mut (*this).callbacks_ as *mut *mut std_ios_base___callback;
        {
            let mut it: *mut std_ios_base___callback = (*other).callbacks_;
            'loop_: while !((it).is_null()) {
                'for_body: {
                    (*last) = Box::leak(Box::new(std_ios_base___callback {
                        function: ((*it).function),
                        index: (*it).index,
                        next: std::ptr::null_mut(),
                    })) as *mut std_ios_base___callback;
                    last = &mut (*(*last)).next as *mut *mut std_ios_base___callback;
                }
                it = (*it).next;
            }
        }
        {
            let mut it: *mut std___cpp2rust_stream_word = (*other).words_;
            'loop_: while !((it).is_null()) {
                'for_body: {
                    let word: *mut std___cpp2rust_stream_word =
                        (std_ios_base::__word(LvalueRef::bind(this), (*it).index)).as_ptr()
                            as *mut std___cpp2rust_stream_word;
                    (*word).number = (*it).number;
                    (*word).pointer = (*it).pointer;
                }
                it = (*it).next;
            }
        }
        (*this).flags_ = (*other).flags_;
        (*this).precision_ = (*other).precision_;
        (*this).width_ = (*other).width_;
        {
            let _other: *const std_locale = &(*other).locale_;
            std_locale::copy_assign(
                LvalueRef::bind(&raw mut (*this).locale_),
                LvalueRef::bind(_other),
            )
        };
    }
    unsafe fn __swap_format(this: LvalueRef<Self>, other: LvalueRef<std_ios_base>) {
        let this = this.as_ptr() as *mut std_ios_base;
        let other = other.as_ptr() as *mut std_ios_base;
        swap(
            (&mut (*this).flags_).bind_lvalue(),
            (&mut (*other).flags_).bind_lvalue(),
        );
        swap(
            ((&mut (*this).precision_ as *mut isize).cast::<i64>()).bind_lvalue(),
            ((&mut (*other).precision_ as *mut isize).cast::<i64>()).bind_lvalue(),
        );
        swap(
            ((&mut (*this).width_ as *mut isize).cast::<i64>()).bind_lvalue(),
            ((&mut (*other).width_ as *mut isize).cast::<i64>()).bind_lvalue(),
        );
        swap(
            (&mut (*this).state_).bind_lvalue(),
            (&mut (*other).state_).bind_lvalue(),
        );
        swap(
            (&mut (*this).exceptions_).bind_lvalue(),
            (&mut (*other).exceptions_).bind_lvalue(),
        );
        swap(
            (&mut (*this).callbacks_).bind_lvalue(),
            (&mut (*other).callbacks_).bind_lvalue(),
        );
        swap(
            (&mut (*this).words_).bind_lvalue(),
            (&mut (*other).words_).bind_lvalue(),
        );
        swap(
            (&mut (*this).locale_).bind_lvalue(),
            (&mut (*other).locale_).bind_lvalue(),
        );
    }
}
impl Destructible for std_ios_base {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std_ios_base;
        (&raw mut (*this).__vptr).write(VPtr::new(&std_ios_base::__VTABLE_0));
        std_ios_base::__notify(LvalueRef::bind(this), std_ios_base_event_erase_event);
        std_ios_base::__forget(LvalueRef::bind(this));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).locale_));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
static mut category_126: std::cell::LazyCell<std___cpp2rust_iostream_category> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: std___cpp2rust_iostream_category = {
                let mut __v: std___cpp2rust_iostream_category = ZeroInitialization::zero_init();
                std___cpp2rust_iostream_category::constructor_1(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    std::cell::LazyCell::force_mut(&mut *&raw mut category_126),
                ))
            });
            __static
        }
    });
static mut synced_159: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { true });
static mut next_160: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits, CppRecord, MoveAssignable)]
pub struct std_basic_streambuf_char__std_char_traits_char__ {
    pub __vptr: VPtr<std_basic_streambuf_char__std_char_traits_char___VTable>,
    eback_: *mut libc::c_char,
    gptr_: *mut libc::c_char,
    egptr_: *mut libc::c_char,
    pbase_: *mut libc::c_char,
    pptr_: *mut libc::c_char,
    epptr_: *mut libc::c_char,
    locale_: std_locale,
}
pub struct std_basic_streambuf_char__std_char_traits_char___VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(
        *mut std_basic_streambuf_char__std_char_traits_char__,
        ::std::any::TypeId,
    ) -> *mut (),
    pub __delete: unsafe fn(*mut std_basic_streambuf_char__std_char_traits_char__),
    pub __destroy: unsafe fn(*mut std_basic_streambuf_char__std_char_traits_char__),
    pub imbue: unsafe fn(
        LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        LvalueRef<Const<std_locale>>,
    ),
    pub setbuf: unsafe fn(
        LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        *mut libc::c_char,
        isize,
    ) -> *mut std_basic_streambuf_char__std_char_traits_char__,
    pub seekoff: unsafe fn(
        LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        i64,
        std__Ios_Seekdir,
        std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_,
    pub seekpos: unsafe fn(
        LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        std_fpos___mbstate_t_,
        std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_,
    pub sync: unsafe fn(LvalueRef<std_basic_streambuf_char__std_char_traits_char__>) -> i32,
    pub showmanyc: unsafe fn(LvalueRef<std_basic_streambuf_char__std_char_traits_char__>) -> isize,
    pub xsgetn: unsafe fn(
        LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        *mut libc::c_char,
        isize,
    ) -> isize,
    pub underflow: unsafe fn(LvalueRef<std_basic_streambuf_char__std_char_traits_char__>) -> i32,
    pub uflow: unsafe fn(LvalueRef<std_basic_streambuf_char__std_char_traits_char__>) -> i32,
    pub pbackfail:
        unsafe fn(LvalueRef<std_basic_streambuf_char__std_char_traits_char__>, i32) -> i32,
    pub xsputn: unsafe fn(
        LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        *const libc::c_char,
        isize,
    ) -> isize,
    pub overflow:
        unsafe fn(LvalueRef<std_basic_streambuf_char__std_char_traits_char__>, i32) -> i32,
}
impl std_basic_streambuf_char__std_char_traits_char__ {
    const __VTABLE_0: std_basic_streambuf_char__std_char_traits_char___VTable =
        std_basic_streambuf_char__std_char_traits_char___VTable {
            __type: TypeInfo::of::<std_basic_streambuf_char__std_char_traits_char__>(
                c"St15basic_streambufIcSt11char_traitsIcEE",
            ),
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
            imbue: |__this, __a0| unsafe {
                std_basic_streambuf_char__std_char_traits_char__::imbue(
                    LvalueRef::bind(
                        __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__
                    ),
                    __a0,
                )
            },
            setbuf: |__this, __a0, __a1| unsafe {
                std_basic_streambuf_char__std_char_traits_char__::setbuf(
                    LvalueRef::bind(
                        __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__
                    ),
                    __a0,
                    __a1,
                )
            },
            seekoff: |__this, __a0, __a1, __a2| unsafe {
                std_basic_streambuf_char__std_char_traits_char__::seekoff(
                    LvalueRef::bind(
                        __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__
                    ),
                    __a0,
                    __a1,
                    __a2,
                )
            },
            seekpos: |__this, __a0, __a1| unsafe {
                std_basic_streambuf_char__std_char_traits_char__::seekpos(
                    LvalueRef::bind(
                        __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__
                    ),
                    __a0,
                    __a1,
                )
            },
            sync: |__this| unsafe {
                std_basic_streambuf_char__std_char_traits_char__::sync(LvalueRef::bind(
                    __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__,
                ))
            },
            showmanyc: |__this| unsafe {
                std_basic_streambuf_char__std_char_traits_char__::showmanyc(LvalueRef::bind(
                    __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__,
                ))
            },
            xsgetn: |__this, __a0, __a1| unsafe {
                std_basic_streambuf_char__std_char_traits_char__::xsgetn(
                    LvalueRef::bind(
                        __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__
                    ),
                    __a0,
                    __a1,
                )
            },
            underflow: |__this| unsafe {
                std_basic_streambuf_char__std_char_traits_char__::underflow(LvalueRef::bind(
                    __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__,
                ))
            },
            uflow: |__this| unsafe {
                std_basic_streambuf_char__std_char_traits_char__::uflow(LvalueRef::bind(
                    __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__,
                ))
            },
            pbackfail: |__this, __a0| unsafe {
                std_basic_streambuf_char__std_char_traits_char__::pbackfail(
                    LvalueRef::bind(
                        __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__
                    ),
                    __a0,
                )
            },
            xsputn: |__this, __a0, __a1| unsafe {
                std_basic_streambuf_char__std_char_traits_char__::xsputn(
                    LvalueRef::bind(
                        __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__
                    ),
                    __a0,
                    __a1,
                )
            },
            overflow: |__this, __a0| unsafe {
                std_basic_streambuf_char__std_char_traits_char__::overflow(
                    LvalueRef::bind(
                        __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__
                    ),
                    __a0,
                )
            },
        };
    pub unsafe fn imbue_virtual(
        this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        __a0: LvalueRef<Const<std_locale>>,
    ) {
        let __f = (*(this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__))
            .__vptr
            .get()
            .imbue;
        __f(this, __a0)
    }
    pub unsafe fn setbuf_virtual(
        this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        __a0: *mut libc::c_char,
        __a1: isize,
    ) -> *mut std_basic_streambuf_char__std_char_traits_char__ {
        let __f = (*(this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__))
            .__vptr
            .get()
            .setbuf;
        __f(this, __a0, __a1)
    }
    pub unsafe fn seekoff_virtual(
        this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        __a0: i64,
        __a1: std__Ios_Seekdir,
        __a2: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        let __f = (*(this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__))
            .__vptr
            .get()
            .seekoff;
        __f(this, __a0, __a1, __a2)
    }
    pub unsafe fn seekpos_virtual(
        this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        __a0: std_fpos___mbstate_t_,
        __a1: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        let __f = (*(this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__))
            .__vptr
            .get()
            .seekpos;
        __f(this, __a0, __a1)
    }
    pub unsafe fn sync_virtual(
        this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
    ) -> i32 {
        let __f = (*(this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__))
            .__vptr
            .get()
            .sync;
        __f(this)
    }
    pub unsafe fn showmanyc_virtual(
        this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
    ) -> isize {
        let __f = (*(this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__))
            .__vptr
            .get()
            .showmanyc;
        __f(this)
    }
    pub unsafe fn xsgetn_virtual(
        this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        __a0: *mut libc::c_char,
        __a1: isize,
    ) -> isize {
        let __f = (*(this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__))
            .__vptr
            .get()
            .xsgetn;
        __f(this, __a0, __a1)
    }
    pub unsafe fn underflow_virtual(
        this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
    ) -> i32 {
        let __f = (*(this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__))
            .__vptr
            .get()
            .underflow;
        __f(this)
    }
    pub unsafe fn uflow_virtual(
        this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
    ) -> i32 {
        let __f = (*(this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__))
            .__vptr
            .get()
            .uflow;
        __f(this)
    }
    pub unsafe fn pbackfail_virtual(
        this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        __a0: i32,
    ) -> i32 {
        let __f = (*(this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__))
            .__vptr
            .get()
            .pbackfail;
        __f(this, __a0)
    }
    pub unsafe fn xsputn_virtual(
        this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        __a0: *const libc::c_char,
        __a1: isize,
    ) -> isize {
        let __f = (*(this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__))
            .__vptr
            .get()
            .xsputn;
        __f(this, __a0, __a1)
    }
    pub unsafe fn overflow_virtual(
        this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        __a0: i32,
    ) -> i32 {
        let __f = (*(this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__))
            .__vptr
            .get()
            .overflow;
        __f(this, __a0)
    }
}
impl std_basic_streambuf_char__std_char_traits_char__ {
    unsafe fn delete_virtual(__p: *mut std_basic_streambuf_char__std_char_traits_char__) {
        let __p = __p as *mut std_basic_streambuf_char__std_char_traits_char__;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_basic_streambuf_char__std_char_traits_char__ {
    unsafe fn destroy_virtual(this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>) {
        let __p = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        let __p = __p as *mut std_basic_streambuf_char__std_char_traits_char__;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_basic_streambuf_char__std_char_traits_char__ {
    pub unsafe fn pubsync(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        return std_basic_streambuf_char__std_char_traits_char__::sync_virtual(LvalueRef::bind(
            this,
        ));
    }
    pub unsafe fn snextc(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        return if {
            temporary!(__tmp_46: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_47: i32 = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_46 = std_basic_streambuf_char__std_char_traits_char__::sbumpc(
                        LvalueRef::bind(this),
                    )
                );
                temporary!(__tmp_47 = char_traits_eof_161() as i32);
                char_traits_eq_int_type_162(
                    LvalueRef::bind(&mut __tmp_46),
                    LvalueRef::bind(&mut __tmp_47),
                )
            }
        } {
            char_traits_eof_161() as i32
        } else {
            std_basic_streambuf_char__std_char_traits_char__::sgetc(LvalueRef::bind(this))
        };
    }
    pub unsafe fn sbumpc(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        if ((*this).gptr_) != ((*this).egptr_) {
            let mut c: i32 = char_traits_to_int_type_163(LvalueRef::bind(&(*(*this).gptr_))) as i32;
            (*this).gptr_.prefix_inc();
            return c;
        }
        return std_basic_streambuf_char__std_char_traits_char__::uflow_virtual(LvalueRef::bind(
            this,
        ));
    }
    pub unsafe fn sgetc(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        return if ((*this).gptr_) != ((*this).egptr_) {
            char_traits_to_int_type_163(LvalueRef::bind(&(*(*this).gptr_))) as i32
        } else {
            std_basic_streambuf_char__std_char_traits_char__::underflow_virtual(LvalueRef::bind(
                this,
            ))
        };
    }
    pub unsafe fn sputc(this: LvalueRef<Self>, mut c: libc::c_char) -> i32 {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        if ((*this).pptr_) != ((*this).epptr_) {
            (*(*this).pptr_) = c;
            (*this).pptr_.prefix_inc();
            return char_traits_to_int_type_163(LvalueRef::bind(&c)) as i32;
        }
        return std_basic_streambuf_char__std_char_traits_char__::overflow_virtual(
            LvalueRef::bind(this),
            char_traits_to_int_type_163(LvalueRef::bind(&c)) as i32,
        );
    }
    pub unsafe fn sputn(
        this: LvalueRef<Self>,
        mut chars: *const libc::c_char,
        mut n: isize,
    ) -> isize {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        return std_basic_streambuf_char__std_char_traits_char__::xsputn_virtual(
            LvalueRef::bind(this),
            chars,
            n,
        );
    }
    unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std_basic_streambuf_char__std_char_traits_char__::__VTABLE_0,
        ));
        (&raw mut (*this).eback_).write(std::ptr::null_mut());
        (&raw mut (*this).gptr_).write(std::ptr::null_mut());
        (&raw mut (*this).egptr_).write(std::ptr::null_mut());
        (&raw mut (*this).pbase_).write(std::ptr::null_mut());
        (&raw mut (*this).pptr_).write(std::ptr::null_mut());
        (&raw mut (*this).epptr_).write(std::ptr::null_mut());
        std_locale::constructor_1(&raw mut (*this).locale_);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).locale_));
            }
        });
    }
    unsafe fn constructor_2(
        this: *mut Self,
        other: LvalueRef<Const<std_basic_streambuf_char__std_char_traits_char__>>,
    ) {
        let other = other.as_ptr() as *const std_basic_streambuf_char__std_char_traits_char__;
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std_basic_streambuf_char__std_char_traits_char__::__VTABLE_0,
        ));
        (&raw mut (*this).eback_).write((*other).eback_);
        (&raw mut (*this).gptr_).write((*other).gptr_);
        (&raw mut (*this).egptr_).write((*other).egptr_);
        (&raw mut (*this).pbase_).write((*other).pbase_);
        (&raw mut (*this).pptr_).write((*other).pptr_);
        (&raw mut (*this).epptr_).write((*other).epptr_);
        std_locale::constructor_2(&raw mut (*this).locale_, LvalueRef::bind(&(*other).locale_));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).locale_));
            }
        });
    }
    unsafe fn eback(this: LvalueRef<Const<Self>>) -> *mut libc::c_char {
        let this = this.as_ptr() as *const std_basic_streambuf_char__std_char_traits_char__;
        return (*this).eback_;
    }
    unsafe fn gptr(this: LvalueRef<Const<Self>>) -> *mut libc::c_char {
        let this = this.as_ptr() as *const std_basic_streambuf_char__std_char_traits_char__;
        return (*this).gptr_;
    }
    unsafe fn egptr(this: LvalueRef<Const<Self>>) -> *mut libc::c_char {
        let this = this.as_ptr() as *const std_basic_streambuf_char__std_char_traits_char__;
        return (*this).egptr_;
    }
    unsafe fn gbump(this: LvalueRef<Self>, mut n: i32) {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        (*this).gptr_ = ((*this).gptr_).wrapping_add(n as usize);
    }
    unsafe fn setg(
        this: LvalueRef<Self>,
        mut begin: *mut libc::c_char,
        mut next: *mut libc::c_char,
        mut end: *mut libc::c_char,
    ) {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        (*this).eback_ = begin;
        (*this).gptr_ = next;
        (*this).egptr_ = end;
    }
    unsafe fn pbase(this: LvalueRef<Const<Self>>) -> *mut libc::c_char {
        let this = this.as_ptr() as *const std_basic_streambuf_char__std_char_traits_char__;
        return (*this).pbase_;
    }
    unsafe fn pptr(this: LvalueRef<Const<Self>>) -> *mut libc::c_char {
        let this = this.as_ptr() as *const std_basic_streambuf_char__std_char_traits_char__;
        return (*this).pptr_;
    }
    unsafe fn epptr(this: LvalueRef<Const<Self>>) -> *mut libc::c_char {
        let this = this.as_ptr() as *const std_basic_streambuf_char__std_char_traits_char__;
        return (*this).epptr_;
    }
    unsafe fn pbump(this: LvalueRef<Self>, mut n: i32) {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        (*this).pptr_ = ((*this).pptr_).wrapping_add(n as usize);
    }
    unsafe fn setp(
        this: LvalueRef<Self>,
        mut begin: *mut libc::c_char,
        mut end: *mut libc::c_char,
    ) {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        (*this).pbase_ = begin;
        (*this).pptr_ = begin;
        (*this).epptr_ = end;
    }
    unsafe fn imbue(this: LvalueRef<Self>, _a0: LvalueRef<Const<std_locale>>) {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        let _a0 = _a0.as_ptr() as *const std_locale;
    }
    unsafe fn setbuf(
        this: LvalueRef<Self>,
        mut _a0: *mut libc::c_char,
        mut _a1: isize,
    ) -> *mut std_basic_streambuf_char__std_char_traits_char__ {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        return this;
    }
    unsafe fn seekoff(
        this: LvalueRef<Self>,
        mut _a0: i64,
        mut _a1: std__Ios_Seekdir,
        mut _a2: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        return {
            let mut __v: std_fpos___mbstate_t_ = ZeroInitialization::zero_init();
            std_fpos___mbstate_t_::constructor_2(&raw mut __v, -1_i32 as i64);
            __v
        };
    }
    unsafe fn seekpos(
        this: LvalueRef<Self>,
        mut _a0: std_fpos___mbstate_t_,
        mut _a1: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        return {
            let mut __v: std_fpos___mbstate_t_ = ZeroInitialization::zero_init();
            std_fpos___mbstate_t_::constructor_2(&raw mut __v, -1_i32 as i64);
            __v
        };
    }
    unsafe fn sync(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        return 0;
    }
    unsafe fn showmanyc(this: LvalueRef<Self>) -> isize {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        return 0_isize;
    }
    unsafe fn xsgetn(this: LvalueRef<Self>, mut chars: *mut libc::c_char, mut n: isize) -> isize {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        let mut read: isize = 0_isize;
        'loop_: while (read) < (n) {
            let mut available: isize = (((*this).egptr_ as usize)
                .wrapping_sub((*this).gptr_ as usize)
                .cast_signed()
                / ::std::mem::size_of::<libc::c_char>().cast_signed())
                as i64 as isize;
            if (available) > (0_isize) {
                let mut count: isize = if (available) < ((n) - (read)) {
                    available
                } else {
                    (n) - (read)
                };
                char_traits_copy_164(
                    chars.offset((read) as isize),
                    ((*this).gptr_).cast_const(),
                    count as usize,
                );
                (*this).gptr_ = ((*this).gptr_).wrapping_add(count as usize);
                read += count;
                continue 'loop_;
            }
            let mut c: i32 = std_basic_streambuf_char__std_char_traits_char__::uflow_virtual(
                LvalueRef::bind(this),
            );
            if {
                temporary!(__tmp_48: i32 = ZeroInitialization::zero_init());
                {
                    temporary!(__tmp_48 = char_traits_eof_161() as i32);
                    char_traits_eq_int_type_162(LvalueRef::bind(&c), LvalueRef::bind(&mut __tmp_48))
                }
            } {
                break;
            }
            (*chars.offset((read) as isize)) =
                char_traits_to_char_type_165(LvalueRef::bind(&c)) as libc::c_char;
            read.prefix_inc();
        }
        return read;
    }
    unsafe fn underflow(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        return char_traits_eof_161() as i32;
    }
    unsafe fn uflow(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        if {
            temporary!(__tmp_49: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_50: i32 = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_49 = std_basic_streambuf_char__std_char_traits_char__::underflow_virtual(
                        LvalueRef::bind(this),
                    )
                );
                temporary!(__tmp_50 = char_traits_eof_161() as i32);
                char_traits_eq_int_type_162(
                    LvalueRef::bind(&mut __tmp_49),
                    LvalueRef::bind(&mut __tmp_50),
                )
            }
        } {
            return char_traits_eof_161() as i32;
        }
        let mut c: i32 = char_traits_to_int_type_163(LvalueRef::bind(&(*(*this).gptr_))) as i32;
        (*this).gptr_.prefix_inc();
        return c;
    }
    unsafe fn pbackfail(this: LvalueRef<Self>, mut _a0: i32) -> i32 {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        return char_traits_eof_161() as i32;
    }
    unsafe fn xsputn(this: LvalueRef<Self>, mut chars: *const libc::c_char, mut n: isize) -> isize {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        let mut written: isize = 0_isize;
        'loop_: while (written) < (n) {
            let mut available: isize = (((*this).epptr_ as usize)
                .wrapping_sub((*this).pptr_ as usize)
                .cast_signed()
                / ::std::mem::size_of::<libc::c_char>().cast_signed())
                as i64 as isize;
            if (available) > (0_isize) {
                let mut count: isize = if (available) < ((n) - (written)) {
                    available
                } else {
                    (n) - (written)
                };
                char_traits_copy_164(
                    (*this).pptr_,
                    chars.offset((written) as isize),
                    count as usize,
                );
                (*this).pptr_ = ((*this).pptr_).wrapping_add(count as usize);
                written += count;
                continue 'loop_;
            }
            if {
                temporary!(__tmp_51: i32 = ZeroInitialization::zero_init());
                temporary!(__tmp_52: i32 = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_51 =
                            std_basic_streambuf_char__std_char_traits_char__::overflow_virtual(
                                LvalueRef::bind(this),
                                char_traits_to_int_type_163(LvalueRef::bind(
                                    &(*chars.offset((written) as isize))
                                ),) as i32,
                            )
                    );
                    temporary!(__tmp_52 = char_traits_eof_161() as i32);
                    char_traits_eq_int_type_162(
                        LvalueRef::bind(&mut __tmp_51),
                        LvalueRef::bind(&mut __tmp_52),
                    )
                }
            } {
                break;
            }
            written.prefix_inc();
        }
        return written;
    }
    unsafe fn overflow(this: LvalueRef<Self>, mut _a0: i32) -> i32 {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        return char_traits_eof_161() as i32;
    }
}
impl Destructible for std_basic_streambuf_char__std_char_traits_char__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std_basic_streambuf_char__std_char_traits_char__::__VTABLE_0,
        ));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).locale_));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
impl CopyAssignable for std_basic_streambuf_char__std_char_traits_char__ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_basic_streambuf_char__std_char_traits_char__>>,
    ) -> LvalueRef<std_basic_streambuf_char__std_char_traits_char__> {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        let other = other.as_ptr() as *const std_basic_streambuf_char__std_char_traits_char__;
        (*this).eback_ = (*other).eback_;
        (*this).gptr_ = (*other).gptr_;
        (*this).egptr_ = (*other).egptr_;
        (*this).pbase_ = (*other).pbase_;
        (*this).pptr_ = (*other).pptr_;
        (*this).epptr_ = (*other).epptr_;
        {
            let _other: *const std_locale = &(*other).locale_;
            std_locale::copy_assign(
                LvalueRef::bind(&raw mut (*this).locale_),
                LvalueRef::bind(_other),
            )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ostreambuf_iterator_char__std_char_traits_char__ {
    buffer_: *mut std_basic_streambuf_char__std_char_traits_char__,
    failed_: bool,
}
impl std_ostreambuf_iterator_char__std_char_traits_char__ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        stream: LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
    ) {
        let stream = stream.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
        (&raw mut (*this).buffer_).write(std_basic_ios_char__std_char_traits_char__::rdbuf_16(
            LvalueRef::bind(&raw const (*(*stream).__vbase_ptr)),
        ));
        (&raw mut (*this).failed_).write(((*this).buffer_).is_null());
    }
    pub unsafe fn operator_assign_4(
        this: LvalueRef<Self>,
        mut value: libc::c_char,
    ) -> LvalueRef<std_ostreambuf_iterator_char__std_char_traits_char__> {
        let this = this.as_ptr() as *mut std_ostreambuf_iterator_char__std_char_traits_char__;
        if (!((*this).failed_))
            && ((std_basic_streambuf_char__std_char_traits_char__::sputc(
                LvalueRef::bind(&raw mut (*(*this).buffer_)),
                value,
            )) == (-1_i32 as i32))
        {
            (*this).failed_ = true;
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_ostreambuf_iterator_char__std_char_traits_char__> {
        let this = this.as_ptr() as *mut std_ostreambuf_iterator_char__std_char_traits_char__;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_ostreambuf_iterator_char__std_char_traits_char__> {
        let this = this.as_ptr() as *mut std_ostreambuf_iterator_char__std_char_traits_char__;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn failed(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_ostreambuf_iterator_char__std_char_traits_char__;
        return (*this).failed_;
    }
}
impl IteratorTraits for std_ostreambuf_iterator_char__std_char_traits_char__ {
    type DifferenceType = isize;
    type ValueType = ();
    type Pointer = ();
    type Reference = ();
    type IteratorCategory = OutputIteratorTag;
}
pub static mut upper_166: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (8)) as u16 });
pub static mut lower_167: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (9)) as u16 });
pub static mut alpha_168: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (10)) as u16 });
pub static mut digit_169: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (11)) as u16 });
pub static mut xdigit_170: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (12)) as u16 });
pub static mut space_171: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (13)) as u16 });
pub static mut print_172: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (14)) as u16 });
pub static mut graph_173: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((((1) << (10)) | ((1) << (11))) | ((1) << (2))) as u16 });
pub static mut cntrl_174: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (1)) as u16 });
pub static mut punct_175: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (2)) as u16 });
pub static mut alnum_176: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { (((1) << (10)) | ((1) << (11))) as u16 });
pub static mut blank_177: std::cell::LazyCell<u16> = std::cell::LazyCell::new(|| unsafe { 1_u16 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ctype_base {
    __empty: EmptyObject,
}
impl std_ctype_base {
    pub unsafe fn __classic_mask(mut c: i32) -> u16 {
        if ((c) >= (('a' as libc::c_char) as i32)) && ((c) <= (('z' as libc::c_char) as i32)) {
            return (((((512 as u16) as i32) | ((1024 as u16) as i32)) | ((16384 as u16) as i32))
                | (if (c) <= (('f' as libc::c_char) as i32) {
                    (4096 as u16) as i32
                } else {
                    0
                })) as u16;
        }
        if ((c) >= (('A' as libc::c_char) as i32)) && ((c) <= (('Z' as libc::c_char) as i32)) {
            return (((((256 as u16) as i32) | ((1024 as u16) as i32)) | ((16384 as u16) as i32))
                | (if (c) <= (('F' as libc::c_char) as i32) {
                    (4096 as u16) as i32
                } else {
                    0
                })) as u16;
        }
        if ((c) >= (('0' as libc::c_char) as i32)) && ((c) <= (('9' as libc::c_char) as i32)) {
            return ((((2048 as u16) as i32) | ((4096 as u16) as i32)) | ((16384 as u16) as i32))
                as u16;
        }
        if (c) == ((' ' as libc::c_char) as i32) {
            return ((((8192 as u16) as i32) | ((1 as u16) as i32)) | ((16384 as u16) as i32))
                as u16;
        }
        if (c) == (('\t' as libc::c_char) as i32) {
            return ((((8192 as u16) as i32) | ((1 as u16) as i32)) | ((2 as u16) as i32)) as u16;
        }
        if ((c) >= (('\n' as libc::c_char) as i32)) && ((c) <= (('\r' as libc::c_char) as i32)) {
            return (((8192 as u16) as i32) | ((2 as u16) as i32)) as u16;
        }
        if (((c) >= (0)) && ((c) < ((' ' as libc::c_char) as i32))) || ((c) == (127)) {
            return 2 as u16;
        }
        return if ((c) > ((' ' as libc::c_char) as i32)) && ((c) < (127)) {
            (((4 as u16) as i32) | ((16384 as u16) as i32)) as u16
        } else {
            0_u16
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_ctype_table {
    pub masks: [u16; 256],
}
impl std___cpp2rust_ctype_table {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).masks).write([0_u16; 256]);
        {
            let mut c: i32 = 0;
            'loop_: while (c) < (256) {
                'for_body: {
                    (*this).masks[(c) as usize] = std_ctype_base::__classic_mask(c);
                }
                c.prefix_inc();
            }
        }
    }
    pub unsafe fn use_c_library(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_ctype_table;
        {
            let mut c: i32 = 0;
            'loop_: while (c) < (256) {
                'for_body: {
                    let mut mask: i32 = 0;
                    mask |= if libcc2rs::ctype::isupper(c) != 0 {
                        (256 as u16) as i32
                    } else {
                        0
                    };
                    mask |= if libcc2rs::ctype::islower(c) != 0 {
                        (512 as u16) as i32
                    } else {
                        0
                    };
                    mask |= if libcc2rs::ctype::isalpha(c) != 0 {
                        (1024 as u16) as i32
                    } else {
                        0
                    };
                    mask |= if libcc2rs::ctype::isdigit(c) != 0 {
                        (2048 as u16) as i32
                    } else {
                        0
                    };
                    mask |= if libcc2rs::ctype::isxdigit(c) != 0 {
                        (4096 as u16) as i32
                    } else {
                        0
                    };
                    mask |= if libcc2rs::ctype::isspace(c) != 0 {
                        (8192 as u16) as i32
                    } else {
                        0
                    };
                    mask |= if libcc2rs::ctype::isprint(c) != 0 {
                        (16384 as u16) as i32
                    } else {
                        0
                    };
                    mask |= if libcc2rs::ctype::iscntrl(c) != 0 {
                        (2 as u16) as i32
                    } else {
                        0
                    };
                    mask |= if libcc2rs::ctype::ispunct(c) != 0 {
                        (4 as u16) as i32
                    } else {
                        0
                    };
                    mask |= if libcc2rs::ctype::isblank(c) != 0 {
                        (1 as u16) as i32
                    } else {
                        0
                    };
                    (*this).masks[(c) as usize] = mask as u16;
                }
                c.prefix_inc();
            }
        }
    }
}
pub static mut table_size_178: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { 256_usize });
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_ctype_char_ {
    pub __base_1: EmptyBase<std_ctype_base>,
    pub __base: std_locale_facet,
    pub __vptr: VPtr<std_ctype_char__VTable>,
    table_: *const u16,
    owned_: *const u16,
}
pub struct std_ctype_char__VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std_ctype_char_, ::std::any::TypeId) -> *mut (),
    pub do_toupper_17: unsafe fn(LvalueRef<Const<std_ctype_char_>>, libc::c_char) -> libc::c_char,
    pub do_toupper_18: unsafe fn(
        LvalueRef<Const<std_ctype_char_>>,
        *mut libc::c_char,
        *const libc::c_char,
    ) -> *const libc::c_char,
    pub do_tolower_19: unsafe fn(LvalueRef<Const<std_ctype_char_>>, libc::c_char) -> libc::c_char,
    pub do_tolower_20: unsafe fn(
        LvalueRef<Const<std_ctype_char_>>,
        *mut libc::c_char,
        *const libc::c_char,
    ) -> *const libc::c_char,
    pub do_widen_21: unsafe fn(LvalueRef<Const<std_ctype_char_>>, libc::c_char) -> libc::c_char,
    pub do_widen_22: unsafe fn(
        LvalueRef<Const<std_ctype_char_>>,
        *const libc::c_char,
        *const libc::c_char,
        *mut libc::c_char,
    ) -> *const libc::c_char,
    pub do_narrow_23:
        unsafe fn(LvalueRef<Const<std_ctype_char_>>, libc::c_char, libc::c_char) -> libc::c_char,
    pub do_narrow_24: unsafe fn(
        LvalueRef<Const<std_ctype_char_>>,
        *const libc::c_char,
        *const libc::c_char,
        libc::c_char,
        *mut libc::c_char,
    ) -> *const libc::c_char,
}
impl std_ctype_char_ {
    const __VTABLE_0: std_locale_facet_VTable = std_locale_facet_VTable {
        __type: TypeInfo::of::<std_ctype_char_>(c"St5ctypeIcE"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_ctype_char_, __base) as *mut std_ctype_char_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_ctype_char_>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_ctype_base>() {
                return (base_ptr!(__p, __base_1) as *mut std_ctype_base).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_ctype_char_, __base) as *mut std_ctype_char_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_ctype_char_, __base) as *mut std_ctype_char_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
    const __VTABLE_1: std_ctype_char__VTable = std_ctype_char__VTable {
        __type: TypeInfo::of::<std_ctype_char_>(c"St5ctypeIcE"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        do_toupper_17: |__this, __a0| unsafe {
            std_ctype_char_::do_toupper_17(
                LvalueRef::bind(__this.as_ptr() as *const std_ctype_char_),
                __a0,
            )
        },
        do_toupper_18: |__this, __a0, __a1| unsafe {
            std_ctype_char_::do_toupper_18(
                LvalueRef::bind(__this.as_ptr() as *const std_ctype_char_),
                __a0,
                __a1,
            )
        },
        do_tolower_19: |__this, __a0| unsafe {
            std_ctype_char_::do_tolower_19(
                LvalueRef::bind(__this.as_ptr() as *const std_ctype_char_),
                __a0,
            )
        },
        do_tolower_20: |__this, __a0, __a1| unsafe {
            std_ctype_char_::do_tolower_20(
                LvalueRef::bind(__this.as_ptr() as *const std_ctype_char_),
                __a0,
                __a1,
            )
        },
        do_widen_21: |__this, __a0| unsafe {
            std_ctype_char_::do_widen_21(
                LvalueRef::bind(__this.as_ptr() as *const std_ctype_char_),
                __a0,
            )
        },
        do_widen_22: |__this, __a0, __a1, __a2| unsafe {
            std_ctype_char_::do_widen_22(
                LvalueRef::bind(__this.as_ptr() as *const std_ctype_char_),
                __a0,
                __a1,
                __a2,
            )
        },
        do_narrow_23: |__this, __a0, __a1| unsafe {
            std_ctype_char_::do_narrow_23(
                LvalueRef::bind(__this.as_ptr() as *const std_ctype_char_),
                __a0,
                __a1,
            )
        },
        do_narrow_24: |__this, __a0, __a1, __a2, __a3| unsafe {
            std_ctype_char_::do_narrow_24(
                LvalueRef::bind(__this.as_ptr() as *const std_ctype_char_),
                __a0,
                __a1,
                __a2,
                __a3,
            )
        },
    };
    pub unsafe fn do_toupper_17_virtual(
        this: LvalueRef<Const<std_ctype_char_>>,
        __a0: libc::c_char,
    ) -> libc::c_char {
        let __f = (*(this.as_ptr() as *const std_ctype_char_))
            .__vptr
            .get()
            .do_toupper_17;
        __f(this, __a0)
    }
    pub unsafe fn do_toupper_18_virtual(
        this: LvalueRef<Const<std_ctype_char_>>,
        __a0: *mut libc::c_char,
        __a1: *const libc::c_char,
    ) -> *const libc::c_char {
        let __f = (*(this.as_ptr() as *const std_ctype_char_))
            .__vptr
            .get()
            .do_toupper_18;
        __f(this, __a0, __a1)
    }
    pub unsafe fn do_tolower_19_virtual(
        this: LvalueRef<Const<std_ctype_char_>>,
        __a0: libc::c_char,
    ) -> libc::c_char {
        let __f = (*(this.as_ptr() as *const std_ctype_char_))
            .__vptr
            .get()
            .do_tolower_19;
        __f(this, __a0)
    }
    pub unsafe fn do_tolower_20_virtual(
        this: LvalueRef<Const<std_ctype_char_>>,
        __a0: *mut libc::c_char,
        __a1: *const libc::c_char,
    ) -> *const libc::c_char {
        let __f = (*(this.as_ptr() as *const std_ctype_char_))
            .__vptr
            .get()
            .do_tolower_20;
        __f(this, __a0, __a1)
    }
    pub unsafe fn do_widen_21_virtual(
        this: LvalueRef<Const<std_ctype_char_>>,
        __a0: libc::c_char,
    ) -> libc::c_char {
        let __f = (*(this.as_ptr() as *const std_ctype_char_))
            .__vptr
            .get()
            .do_widen_21;
        __f(this, __a0)
    }
    pub unsafe fn do_widen_22_virtual(
        this: LvalueRef<Const<std_ctype_char_>>,
        __a0: *const libc::c_char,
        __a1: *const libc::c_char,
        __a2: *mut libc::c_char,
    ) -> *const libc::c_char {
        let __f = (*(this.as_ptr() as *const std_ctype_char_))
            .__vptr
            .get()
            .do_widen_22;
        __f(this, __a0, __a1, __a2)
    }
    pub unsafe fn do_narrow_23_virtual(
        this: LvalueRef<Const<std_ctype_char_>>,
        __a0: libc::c_char,
        __a1: libc::c_char,
    ) -> libc::c_char {
        let __f = (*(this.as_ptr() as *const std_ctype_char_))
            .__vptr
            .get()
            .do_narrow_23;
        __f(this, __a0, __a1)
    }
    pub unsafe fn do_narrow_24_virtual(
        this: LvalueRef<Const<std_ctype_char_>>,
        __a0: *const libc::c_char,
        __a1: *const libc::c_char,
        __a2: libc::c_char,
        __a3: *mut libc::c_char,
    ) -> *const libc::c_char {
        let __f = (*(this.as_ptr() as *const std_ctype_char_))
            .__vptr
            .get()
            .do_narrow_24;
        __f(this, __a0, __a1, __a2, __a3)
    }
}
impl std_ctype_char_ {
    unsafe fn delete_virtual(__p: *mut std_ctype_char_) {
        let __p = base_ptr!(__p, __base) as *mut std_locale_facet;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_ctype_char_ {
    unsafe fn destroy_virtual(this: LvalueRef<std_ctype_char_>) {
        let __p = this.as_ptr() as *mut std_ctype_char_;
        let __p = base_ptr!(__p, __base) as *mut std_locale_facet;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_ctype_char_ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut table: *const u16,
        mut del: bool,
        mut references: usize,
    ) {
        std_locale_facet::constructor_2(&raw mut (*this).__base, references);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_ctype_char_::__VTABLE_0));
        (&raw mut (*this).__vptr).write(VPtr::new(&std_ctype_char_::__VTABLE_1));
        (&raw mut (*this).table_).write(if !((table).is_null()) {
            table
        } else {
            std_ctype_char_::classic_table()
        });
        (&raw mut (*this).owned_).write(if (!((table).is_null())) && (del) {
            table
        } else {
            std::ptr::null()
        });
    }
    pub unsafe fn is_2(this: LvalueRef<Const<Self>>, mut kinds: u16, mut c: libc::c_char) -> bool {
        let this = this.as_ptr() as *const std_ctype_char_;
        return (((*(*this).table_.offset((c as u8) as isize)) as i32) & (kinds as i32)) != (0);
    }
    pub unsafe fn is_3(
        this: LvalueRef<Const<Self>>,
        mut begin: *const libc::c_char,
        mut end: *const libc::c_char,
        mut kinds: *mut u16,
    ) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_ctype_char_;
        'loop_: while (begin) != (end) {
            'for_body: {
                (*kinds) = *(*this).table_.offset(((*begin) as u8) as isize);
                kinds.prefix_inc();
            }
            begin.prefix_inc();
        }
        return end;
    }
    pub unsafe fn scan_is(
        this: LvalueRef<Const<Self>>,
        mut kinds: u16,
        mut begin: *const libc::c_char,
        mut end: *const libc::c_char,
    ) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_ctype_char_;
        'loop_: while ((begin) != (end))
            && (!(std_ctype_char_::is_2(LvalueRef::bind(this), kinds, *begin)))
        {
            begin.prefix_inc();
        }
        return begin;
    }
    pub unsafe fn scan_not(
        this: LvalueRef<Const<Self>>,
        mut kinds: u16,
        mut begin: *const libc::c_char,
        mut end: *const libc::c_char,
    ) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_ctype_char_;
        'loop_: while ((begin) != (end))
            && (std_ctype_char_::is_2(LvalueRef::bind(this), kinds, *begin))
        {
            begin.prefix_inc();
        }
        return begin;
    }
    pub unsafe fn toupper_6(this: LvalueRef<Const<Self>>, mut c: libc::c_char) -> libc::c_char {
        let this = this.as_ptr() as *const std_ctype_char_;
        return std_ctype_char_::do_toupper_17_virtual(LvalueRef::bind(this), c);
    }
    pub unsafe fn toupper_7(
        this: LvalueRef<Const<Self>>,
        mut begin: *mut libc::c_char,
        mut end: *const libc::c_char,
    ) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_ctype_char_;
        return std_ctype_char_::do_toupper_18_virtual(LvalueRef::bind(this), begin, end);
    }
    pub unsafe fn tolower_8(this: LvalueRef<Const<Self>>, mut c: libc::c_char) -> libc::c_char {
        let this = this.as_ptr() as *const std_ctype_char_;
        return std_ctype_char_::do_tolower_19_virtual(LvalueRef::bind(this), c);
    }
    pub unsafe fn tolower_9(
        this: LvalueRef<Const<Self>>,
        mut begin: *mut libc::c_char,
        mut end: *const libc::c_char,
    ) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_ctype_char_;
        return std_ctype_char_::do_tolower_20_virtual(LvalueRef::bind(this), begin, end);
    }
    pub unsafe fn widen_10(this: LvalueRef<Const<Self>>, mut c: libc::c_char) -> libc::c_char {
        let this = this.as_ptr() as *const std_ctype_char_;
        return std_ctype_char_::do_widen_21_virtual(LvalueRef::bind(this), c);
    }
    pub unsafe fn widen_11(
        this: LvalueRef<Const<Self>>,
        mut begin: *const libc::c_char,
        mut end: *const libc::c_char,
        mut to: *mut libc::c_char,
    ) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_ctype_char_;
        return std_ctype_char_::do_widen_22_virtual(LvalueRef::bind(this), begin, end, to);
    }
    pub unsafe fn narrow_12(
        this: LvalueRef<Const<Self>>,
        mut c: libc::c_char,
        mut other: libc::c_char,
    ) -> libc::c_char {
        let this = this.as_ptr() as *const std_ctype_char_;
        return std_ctype_char_::do_narrow_23_virtual(LvalueRef::bind(this), c, other);
    }
    pub unsafe fn narrow_13(
        this: LvalueRef<Const<Self>>,
        mut begin: *const libc::c_char,
        mut end: *const libc::c_char,
        mut other: libc::c_char,
        mut to: *mut libc::c_char,
    ) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_ctype_char_;
        return std_ctype_char_::do_narrow_24_virtual(LvalueRef::bind(this), begin, end, other, to);
    }
    pub unsafe fn table(this: LvalueRef<Const<Self>>) -> *const u16 {
        let this = this.as_ptr() as *const std_ctype_char_;
        return (*this).table_;
    }
    pub unsafe fn classic_table() -> *const u16 {
        let _noexcept = ::libcc2rs::NoExcept::new();
        table_179_guard.init_unsafe(|| unsafe {
            let __static: std___cpp2rust_ctype_table = {
                let mut __v: std___cpp2rust_ctype_table = ZeroInitialization::zero_init();
                std___cpp2rust_ctype_table::constructor_1(&raw mut __v);
                __v
            };
            libcc2rs::put_static_value(__static);
            std::cell::LazyCell::force(&*&raw const table_179);
        });
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut table_179))
            .masks
            .as_ptr();
    }
    unsafe fn do_toupper_17(this: LvalueRef<Const<Self>>, mut c: libc::c_char) -> libc::c_char {
        let this = this.as_ptr() as *const std_ctype_char_;
        return if ((c as i32) >= (('a' as libc::c_char) as i32))
            && ((c as i32) <= (('z' as libc::c_char) as i32))
        {
            (((c as i32) - (('a' as libc::c_char) as i32)) + (('A' as libc::c_char) as i32))
                as libc::c_char
        } else {
            c
        };
    }
    unsafe fn do_toupper_18(
        this: LvalueRef<Const<Self>>,
        mut begin: *mut libc::c_char,
        mut end: *const libc::c_char,
    ) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_ctype_char_;
        'loop_: while ((begin).cast_const()) != (end) {
            'for_body: {
                (*begin) = std_ctype_char_::do_toupper_17_virtual(LvalueRef::bind(this), *begin);
            }
            begin.prefix_inc();
        }
        return end;
    }
    unsafe fn do_tolower_19(this: LvalueRef<Const<Self>>, mut c: libc::c_char) -> libc::c_char {
        let this = this.as_ptr() as *const std_ctype_char_;
        return if ((c as i32) >= (('A' as libc::c_char) as i32))
            && ((c as i32) <= (('Z' as libc::c_char) as i32))
        {
            (((c as i32) - (('A' as libc::c_char) as i32)) + (('a' as libc::c_char) as i32))
                as libc::c_char
        } else {
            c
        };
    }
    unsafe fn do_tolower_20(
        this: LvalueRef<Const<Self>>,
        mut begin: *mut libc::c_char,
        mut end: *const libc::c_char,
    ) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_ctype_char_;
        'loop_: while ((begin).cast_const()) != (end) {
            'for_body: {
                (*begin) = std_ctype_char_::do_tolower_19_virtual(LvalueRef::bind(this), *begin);
            }
            begin.prefix_inc();
        }
        return end;
    }
    unsafe fn do_widen_21(this: LvalueRef<Const<Self>>, mut c: libc::c_char) -> libc::c_char {
        let this = this.as_ptr() as *const std_ctype_char_;
        return c;
    }
    unsafe fn do_widen_22(
        this: LvalueRef<Const<Self>>,
        mut begin: *const libc::c_char,
        mut end: *const libc::c_char,
        mut to: *mut libc::c_char,
    ) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_ctype_char_;
        'loop_: while (begin) != (end) {
            'for_body: {
                (*to) = std_ctype_char_::do_widen_21_virtual(LvalueRef::bind(this), *begin);
                to.prefix_inc();
            }
            begin.prefix_inc();
        }
        return end;
    }
    unsafe fn do_narrow_23(
        this: LvalueRef<Const<Self>>,
        mut c: libc::c_char,
        mut _a1: libc::c_char,
    ) -> libc::c_char {
        let this = this.as_ptr() as *const std_ctype_char_;
        return c;
    }
    unsafe fn do_narrow_24(
        this: LvalueRef<Const<Self>>,
        mut begin: *const libc::c_char,
        mut end: *const libc::c_char,
        mut other: libc::c_char,
        mut to: *mut libc::c_char,
    ) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_ctype_char_;
        'loop_: while (begin) != (end) {
            'for_body: {
                (*to) = std_ctype_char_::do_narrow_23_virtual(LvalueRef::bind(this), *begin, other);
                to.prefix_inc();
            }
            begin.prefix_inc();
        }
        return end;
    }
    unsafe fn __use_table(this: LvalueRef<Self>, mut table: *const u16) {
        let this = this.as_ptr() as *mut std_ctype_char_;
        (*this).table_ = table;
    }
}
impl Destructible for std_ctype_char_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_ctype_char_;
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_ctype_char_::__VTABLE_0));
        (&raw mut (*this).__vptr).write(VPtr::new(&std_ctype_char_::__VTABLE_1));
        if !(((*this).owned_).is_null()) {
            {
                let __p = (*this).owned_;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts(
                        __p,
                        libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                            / ::std::mem::size_of::<u16>(),
                    ) as *const [u16]
                        as *mut [u16]))
                }
            };
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
pub static mut id_105: std::cell::LazyCell<std_locale_id> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: std_locale_id = ZeroInitialization::zero_init();
        std_locale_id::constructor_2(&raw mut __v, std_locale___category { value: (1 as i32) });
        __v
    }
});
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_ctype_byname_char_ {
    pub __base: std_ctype_char_,
    name_: Vec<libc::c_char>,
    is_classic_: bool,
    masks_: std___cpp2rust_ctype_table,
}
impl std_ctype_byname_char_ {
    const __VTABLE_0: std_locale_facet_VTable = std_locale_facet_VTable {
        __type: TypeInfo::of::<std_ctype_byname_char_>(c"St12ctype_bynameIcE"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_ctype_byname_char_, __base.__base)
                as *mut std_ctype_byname_char_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_ctype_byname_char_>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_ctype_char_>() {
                return (base_ptr!(__p, __base) as *mut std_ctype_char_).cast();
            }
            if __type == ::std::any::TypeId::of::<std_ctype_base>() {
                return (base_ptr!(__p, __base.__base_1) as *mut std_ctype_base).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_ctype_byname_char_, __base.__base)
                as *mut std_ctype_byname_char_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_ctype_byname_char_, __base.__base)
                as *mut std_ctype_byname_char_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
    const __VTABLE_1: std_ctype_char__VTable = std_ctype_char__VTable {
        __type: TypeInfo::of::<std_ctype_byname_char_>(c"St12ctype_bynameIcE"),
        __cast: |__this, __type| unsafe {
            let __p =
                derived_ptr!(__this, std_ctype_byname_char_, __base) as *mut std_ctype_byname_char_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_ctype_byname_char_>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        do_toupper_17: |__this, __a0| unsafe {
            std_ctype_byname_char_::do_toupper(
                LvalueRef::bind(derived_ptr!(
                    __this.as_ptr() as *const std_ctype_char_,
                    std_ctype_byname_char_,
                    __base
                ) as *const std_ctype_byname_char_),
                __a0,
            )
        },
        do_toupper_18: |__this, __a0, __a1| unsafe {
            std_ctype_char_::do_toupper_18(
                LvalueRef::bind(__this.as_ptr() as *const std_ctype_char_),
                __a0,
                __a1,
            )
        },
        do_tolower_19: |__this, __a0| unsafe {
            std_ctype_byname_char_::do_tolower(
                LvalueRef::bind(derived_ptr!(
                    __this.as_ptr() as *const std_ctype_char_,
                    std_ctype_byname_char_,
                    __base
                ) as *const std_ctype_byname_char_),
                __a0,
            )
        },
        do_tolower_20: |__this, __a0, __a1| unsafe {
            std_ctype_char_::do_tolower_20(
                LvalueRef::bind(__this.as_ptr() as *const std_ctype_char_),
                __a0,
                __a1,
            )
        },
        do_widen_21: |__this, __a0| unsafe {
            std_ctype_char_::do_widen_21(
                LvalueRef::bind(__this.as_ptr() as *const std_ctype_char_),
                __a0,
            )
        },
        do_widen_22: |__this, __a0, __a1, __a2| unsafe {
            std_ctype_char_::do_widen_22(
                LvalueRef::bind(__this.as_ptr() as *const std_ctype_char_),
                __a0,
                __a1,
                __a2,
            )
        },
        do_narrow_23: |__this, __a0, __a1| unsafe {
            std_ctype_char_::do_narrow_23(
                LvalueRef::bind(__this.as_ptr() as *const std_ctype_char_),
                __a0,
                __a1,
            )
        },
        do_narrow_24: |__this, __a0, __a1, __a2, __a3| unsafe {
            std_ctype_char_::do_narrow_24(
                LvalueRef::bind(__this.as_ptr() as *const std_ctype_char_),
                __a0,
                __a1,
                __a2,
                __a3,
            )
        },
    };
    pub unsafe fn do_toupper_virtual(
        this: LvalueRef<Const<std_ctype_byname_char_>>,
        __a0: libc::c_char,
    ) -> libc::c_char {
        std_ctype_char_::do_toupper_17_virtual(
            LvalueRef::bind(
                base_ptr!(this.as_ptr() as *const std_ctype_byname_char_, __base)
                    as *const std_ctype_char_,
            ),
            __a0,
        )
    }
    pub unsafe fn do_tolower_virtual(
        this: LvalueRef<Const<std_ctype_byname_char_>>,
        __a0: libc::c_char,
    ) -> libc::c_char {
        std_ctype_char_::do_tolower_19_virtual(
            LvalueRef::bind(
                base_ptr!(this.as_ptr() as *const std_ctype_byname_char_, __base)
                    as *const std_ctype_char_,
            ),
            __a0,
        )
    }
}
impl std_ctype_byname_char_ {
    unsafe fn delete_virtual(__p: *mut std_ctype_byname_char_) {
        let __p = base_ptr!(__p, __base.__base) as *mut std_locale_facet;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_ctype_byname_char_ {
    unsafe fn destroy_virtual(this: LvalueRef<std_ctype_byname_char_>) {
        let __p = this.as_ptr() as *mut std_ctype_byname_char_;
        let __p = base_ptr!(__p, __base.__base) as *mut std_locale_facet;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_ctype_byname_char_ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut name: *const libc::c_char,
        mut references: usize,
    ) {
        {
            temporary!(__tmp_53: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_ctype_byname_char_::constructor_2(
                this,
                LvalueRef::bind(temporary!(
                    __tmp_53 = std::slice::from_raw_parts(
                        name,
                        (0..).take_while(|&i| *(name).add(i) != 0).count() + 1
                    )
                    .to_vec()
                )),
                references,
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        name: LvalueRef<Const<Vec<libc::c_char>>>,
        mut references: usize,
    ) {
        let name = name.as_ptr() as *const Vec<libc::c_char>;
        std_ctype_char_::constructor_1(
            &raw mut (*this).__base,
            std::ptr::null(),
            false,
            references,
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr)
            .write(VPtr::new(&std_ctype_byname_char_::__VTABLE_0));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_ctype_byname_char_::__VTABLE_1));
        (&raw mut (*this).name_).write((*name).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).name_));
            }
        });
        (&raw mut (*this).is_classic_).write(__cpp2rust_is_classic_92(LvalueRef::bind(name)));
        std___cpp2rust_ctype_table::constructor_1(&raw mut (*this).masks_);
        if !((*this).is_classic_) {
            object!(
                guard,
                std___cpp2rust_c_locale::constructor_1(0, LvalueRef::bind(&(*this).name_))
            );
            std___cpp2rust_ctype_table::use_c_library(LvalueRef::bind(&raw mut (*this).masks_));
            {
                let _table: *const u16 = ((*this).masks_.masks.as_mut_ptr()).cast_const();
                std_ctype_char_::__use_table(LvalueRef::bind(&raw mut (*this).__base), _table)
            };
        }
    }
    unsafe fn do_toupper(this: LvalueRef<Const<Self>>, mut c: libc::c_char) -> libc::c_char {
        let this = this.as_ptr() as *const std_ctype_byname_char_;
        if (*this).is_classic_ {
            return std_ctype_char_::do_toupper_17(LvalueRef::bind(&raw const (*this).__base), c);
        }
        object!(
            guard,
            std___cpp2rust_c_locale::constructor_1(0, LvalueRef::bind(&(*this).name_))
        );
        return ({
            let mut __tmp_54 = { (c as u8) as i32 };
            if (0..=255).contains(&(__tmp_54)) {
                ((__tmp_54) as u8).to_ascii_uppercase() as i32
            } else {
                __tmp_54
            }
        }) as libc::c_char;
    }
    unsafe fn do_tolower(this: LvalueRef<Const<Self>>, mut c: libc::c_char) -> libc::c_char {
        let this = this.as_ptr() as *const std_ctype_byname_char_;
        if (*this).is_classic_ {
            return std_ctype_char_::do_tolower_19(LvalueRef::bind(&raw const (*this).__base), c);
        }
        object!(
            guard,
            std___cpp2rust_c_locale::constructor_1(0, LvalueRef::bind(&(*this).name_))
        );
        return (libcc2rs::ctype::tolower((c as u8) as i32)) as libc::c_char;
    }
}
impl Destructible for std_ctype_byname_char_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_ctype_byname_char_;
        (&raw mut (*this).__base.__base.__vptr)
            .write(VPtr::new(&std_ctype_byname_char_::__VTABLE_0));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_ctype_byname_char_::__VTABLE_1));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).name_));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
pub unsafe fn __cpp2rust_widen_180(
    __return: *mut Vec<libc::c_char>,
    mut text: *const libc::c_char,
) {
    let mut result: Vec<libc::c_char> = vec![0];
    let _dtor_result = DestroyGuard::new(&raw mut result);
    'loop_: while ((*text) as i32) != (('\0' as libc::c_char) as i32) {
        'for_body: {
            {
                let mut __tmp_55 = { (*text) as libc::c_char };
                (result).pop();
                (result).push(__tmp_55);
                (result).push(0)
            };
        }
        text.prefix_inc();
    }
    __return.write(std::mem::replace(&mut result, vec![0]));
    return;
}
pub unsafe fn __cpp2rust_from_locale_181(
    mut text: *const libc::c_char,
    result: LvalueRef<Vec<libc::c_char>>,
) {
    let result = result.as_ptr() as *mut Vec<libc::c_char>;
    {
        let mut __s = ::std::slice::from_raw_parts(text, libc::strlen(text)).to_vec();
        __s.push(0);
        (*result) = __s;
    };
}
pub unsafe fn __cpp2rust_character_182(
    mut text: *const libc::c_char,
    mut other: libc::c_char,
) -> libc::c_char {
    let mut chars: Vec<libc::c_char> = vec![0];
    let _dtor_chars = DestroyGuard::new(&raw mut chars);
    __cpp2rust_from_locale_181(text, LvalueRef::bind(&mut chars));
    return if ((chars).len() - 1) == (1_usize) {
        chars[0_usize]
    } else {
        other as libc::c_char
    };
}
pub unsafe fn __cpp2rust_grouping_183(
    __return: *mut Vec<libc::c_char>,
    mut grouping: *const libc::c_char,
) {
    let mut result: Vec<libc::c_char> = std::slice::from_raw_parts(
        grouping,
        (0..).take_while(|&i| *(grouping).add(i) != 0).count() + 1,
    )
    .to_vec();
    let _dtor_result = DestroyGuard::new(&raw mut result);
    __return.write(
        if (!((result).len() <= 1))
            && (((result[0_usize] as i32) <= (0)) || ((result[0_usize] as i32) == (127)))
        {
            vec![0]
        } else {
            (result).clone()
        },
    );
    return;
}
pub static mut id_103: std::cell::LazyCell<std_locale_id> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: std_locale_id = ZeroInitialization::zero_init();
        std_locale_id::constructor_2(&raw mut __v, std_locale___category { value: (2 as i32) });
        __v
    }
});
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_numpunct_char_ {
    pub __base: std_locale_facet,
    pub __vptr: VPtr<std_numpunct_char__VTable>,
    point_: libc::c_char,
    separator_: libc::c_char,
    grouping_: Vec<libc::c_char>,
}
pub struct std_numpunct_char__VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std_numpunct_char_, ::std::any::TypeId) -> *mut (),
    pub do_decimal_point: unsafe fn(LvalueRef<Const<std_numpunct_char_>>) -> libc::c_char,
    pub do_thousands_sep: unsafe fn(LvalueRef<Const<std_numpunct_char_>>) -> libc::c_char,
    pub do_grouping: unsafe fn(LvalueRef<Const<std_numpunct_char_>>, *mut Vec<libc::c_char>),
    pub do_truename: unsafe fn(LvalueRef<Const<std_numpunct_char_>>, *mut Vec<libc::c_char>),
    pub do_falsename: unsafe fn(LvalueRef<Const<std_numpunct_char_>>, *mut Vec<libc::c_char>),
}
impl std_numpunct_char_ {
    const __VTABLE_0: std_locale_facet_VTable = std_locale_facet_VTable {
        __type: TypeInfo::of::<std_numpunct_char_>(c"NSt7__cxx118numpunctIcEE"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_numpunct_char_, __base) as *mut std_numpunct_char_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_numpunct_char_>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_numpunct_char_, __base) as *mut std_numpunct_char_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_numpunct_char_, __base) as *mut std_numpunct_char_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
    const __VTABLE_1: std_numpunct_char__VTable = std_numpunct_char__VTable {
        __type: TypeInfo::of::<std_numpunct_char_>(c"NSt7__cxx118numpunctIcEE"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        do_decimal_point: |__this| unsafe {
            std_numpunct_char_::do_decimal_point(LvalueRef::bind(
                __this.as_ptr() as *const std_numpunct_char_
            ))
        },
        do_thousands_sep: |__this| unsafe {
            std_numpunct_char_::do_thousands_sep(LvalueRef::bind(
                __this.as_ptr() as *const std_numpunct_char_
            ))
        },
        do_grouping: |__this, __a0| unsafe {
            std_numpunct_char_::do_grouping(
                LvalueRef::bind(__this.as_ptr() as *const std_numpunct_char_),
                __a0,
            )
        },
        do_truename: |__this, __a0| unsafe {
            std_numpunct_char_::do_truename(
                LvalueRef::bind(__this.as_ptr() as *const std_numpunct_char_),
                __a0,
            )
        },
        do_falsename: |__this, __a0| unsafe {
            std_numpunct_char_::do_falsename(
                LvalueRef::bind(__this.as_ptr() as *const std_numpunct_char_),
                __a0,
            )
        },
    };
    pub unsafe fn do_decimal_point_virtual(
        this: LvalueRef<Const<std_numpunct_char_>>,
    ) -> libc::c_char {
        let __f = (*(this.as_ptr() as *const std_numpunct_char_))
            .__vptr
            .get()
            .do_decimal_point;
        __f(this)
    }
    pub unsafe fn do_thousands_sep_virtual(
        this: LvalueRef<Const<std_numpunct_char_>>,
    ) -> libc::c_char {
        let __f = (*(this.as_ptr() as *const std_numpunct_char_))
            .__vptr
            .get()
            .do_thousands_sep;
        __f(this)
    }
    pub unsafe fn do_grouping_virtual(
        this: LvalueRef<Const<std_numpunct_char_>>,
        __a0: *mut Vec<libc::c_char>,
    ) {
        let __f = (*(this.as_ptr() as *const std_numpunct_char_))
            .__vptr
            .get()
            .do_grouping;
        __f(this, __a0)
    }
    pub unsafe fn do_truename_virtual(
        this: LvalueRef<Const<std_numpunct_char_>>,
        __a0: *mut Vec<libc::c_char>,
    ) {
        let __f = (*(this.as_ptr() as *const std_numpunct_char_))
            .__vptr
            .get()
            .do_truename;
        __f(this, __a0)
    }
    pub unsafe fn do_falsename_virtual(
        this: LvalueRef<Const<std_numpunct_char_>>,
        __a0: *mut Vec<libc::c_char>,
    ) {
        let __f = (*(this.as_ptr() as *const std_numpunct_char_))
            .__vptr
            .get()
            .do_falsename;
        __f(this, __a0)
    }
}
impl std_numpunct_char_ {
    unsafe fn delete_virtual(__p: *mut std_numpunct_char_) {
        let __p = base_ptr!(__p, __base) as *mut std_locale_facet;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_numpunct_char_ {
    unsafe fn destroy_virtual(this: LvalueRef<std_numpunct_char_>) {
        let __p = this.as_ptr() as *mut std_numpunct_char_;
        let __p = base_ptr!(__p, __base) as *mut std_locale_facet;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_numpunct_char_ {
    pub unsafe fn constructor_1(this: *mut Self, mut references: usize) {
        std_locale_facet::constructor_2(&raw mut (*this).__base, references);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_numpunct_char_::__VTABLE_0));
        (&raw mut (*this).__vptr).write(VPtr::new(&std_numpunct_char_::__VTABLE_1));
        (&raw mut (*this).point_).write('.' as libc::c_char);
        (&raw mut (*this).separator_).write(',' as libc::c_char);
        (&raw mut (*this).grouping_).write(vec![0]);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).grouping_));
            }
        });
    }
    pub unsafe fn decimal_point(this: LvalueRef<Const<Self>>) -> libc::c_char {
        let this = this.as_ptr() as *const std_numpunct_char_;
        return std_numpunct_char_::do_decimal_point_virtual(LvalueRef::bind(this));
    }
    pub unsafe fn thousands_sep(this: LvalueRef<Const<Self>>) -> libc::c_char {
        let this = this.as_ptr() as *const std_numpunct_char_;
        return std_numpunct_char_::do_thousands_sep_virtual(LvalueRef::bind(this));
    }
    pub unsafe fn grouping(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *const std_numpunct_char_;
        std_numpunct_char_::do_grouping_virtual(LvalueRef::bind(this), __return);
        return;
    }
    pub unsafe fn truename(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *const std_numpunct_char_;
        std_numpunct_char_::do_truename_virtual(LvalueRef::bind(this), __return);
        return;
    }
    pub unsafe fn falsename(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *const std_numpunct_char_;
        std_numpunct_char_::do_falsename_virtual(LvalueRef::bind(this), __return);
        return;
    }
    unsafe fn do_decimal_point(this: LvalueRef<Const<Self>>) -> libc::c_char {
        let this = this.as_ptr() as *const std_numpunct_char_;
        return (*this).point_;
    }
    unsafe fn do_thousands_sep(this: LvalueRef<Const<Self>>) -> libc::c_char {
        let this = this.as_ptr() as *const std_numpunct_char_;
        return (*this).separator_;
    }
    unsafe fn do_grouping(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *const std_numpunct_char_;
        __return.write(((*this).grouping_).clone());
        return;
    }
    unsafe fn do_truename(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *const std_numpunct_char_;
        __cpp2rust_widen_180(__return, c"true".as_ptr());
        return;
    }
    unsafe fn do_falsename(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *const std_numpunct_char_;
        __cpp2rust_widen_180(__return, c"false".as_ptr());
        return;
    }
}
impl Destructible for std_numpunct_char_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_numpunct_char_;
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_numpunct_char_::__VTABLE_0));
        (&raw mut (*this).__vptr).write(VPtr::new(&std_numpunct_char_::__VTABLE_1));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).grouping_));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_numpunct_byname_char_ {
    pub __base: std_numpunct_char_,
}
impl std_numpunct_byname_char_ {
    const __VTABLE_0: std_locale_facet_VTable = std_locale_facet_VTable {
        __type: TypeInfo::of::<std_numpunct_byname_char_>(c"NSt7__cxx1115numpunct_bynameIcEE"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_numpunct_byname_char_, __base.__base)
                as *mut std_numpunct_byname_char_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_numpunct_byname_char_>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_numpunct_char_>() {
                return (base_ptr!(__p, __base) as *mut std_numpunct_char_).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_numpunct_byname_char_, __base.__base)
                as *mut std_numpunct_byname_char_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_numpunct_byname_char_, __base.__base)
                as *mut std_numpunct_byname_char_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
    const __VTABLE_1: std_numpunct_char__VTable = std_numpunct_char__VTable {
        __type: TypeInfo::of::<std_numpunct_byname_char_>(c"NSt7__cxx1115numpunct_bynameIcEE"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_numpunct_byname_char_, __base)
                as *mut std_numpunct_byname_char_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_numpunct_byname_char_>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        do_decimal_point: |__this| unsafe {
            std_numpunct_char_::do_decimal_point(LvalueRef::bind(
                __this.as_ptr() as *const std_numpunct_char_
            ))
        },
        do_thousands_sep: |__this| unsafe {
            std_numpunct_char_::do_thousands_sep(LvalueRef::bind(
                __this.as_ptr() as *const std_numpunct_char_
            ))
        },
        do_grouping: |__this, __a0| unsafe {
            std_numpunct_char_::do_grouping(
                LvalueRef::bind(__this.as_ptr() as *const std_numpunct_char_),
                __a0,
            )
        },
        do_truename: |__this, __a0| unsafe {
            std_numpunct_char_::do_truename(
                LvalueRef::bind(__this.as_ptr() as *const std_numpunct_char_),
                __a0,
            )
        },
        do_falsename: |__this, __a0| unsafe {
            std_numpunct_char_::do_falsename(
                LvalueRef::bind(__this.as_ptr() as *const std_numpunct_char_),
                __a0,
            )
        },
    };
}
impl std_numpunct_byname_char_ {
    unsafe fn delete_virtual(__p: *mut std_numpunct_byname_char_) {
        let __p = base_ptr!(__p, __base.__base) as *mut std_locale_facet;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_numpunct_byname_char_ {
    unsafe fn destroy_virtual(this: LvalueRef<std_numpunct_byname_char_>) {
        let __p = this.as_ptr() as *mut std_numpunct_byname_char_;
        let __p = base_ptr!(__p, __base.__base) as *mut std_locale_facet;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_numpunct_byname_char_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        name: LvalueRef<Const<Vec<libc::c_char>>>,
        mut references: usize,
    ) {
        let name = name.as_ptr() as *const Vec<libc::c_char>;
        std_numpunct_char_::constructor_1(&raw mut (*this).__base, references);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr)
            .write(VPtr::new(&std_numpunct_byname_char_::__VTABLE_0));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_numpunct_byname_char_::__VTABLE_1));
        if !(__cpp2rust_is_classic_92(LvalueRef::bind(name))) {
            object!(
                characters,
                std___cpp2rust_c_locale::constructor_1(0, LvalueRef::bind(name))
            );
            object!(
                guard,
                std___cpp2rust_c_locale::constructor_1(1, LvalueRef::bind(name))
            );
            (*this).__base.point_ = __cpp2rust_character_182(
                (libc::nl_langinfo((65536_u32) as i32)).cast_const(),
                '.' as libc::c_char,
            );
            let mut separator: *const libc::c_char =
                (libc::nl_langinfo((65537_u32) as i32)).cast_const();
            if ((*separator) as i32) != (('\0' as libc::c_char) as i32) {
                (*this).__base.separator_ =
                    __cpp2rust_character_182(separator, ',' as libc::c_char);
                {
                    temporary!(__tmp_56: Vec<libc::c_char> = ZeroInitialization::zero_init());
                    {
                        (*this).__base.grouping_ = std::mem::replace(
                            &mut (*(temporary!(
                                __tmp_56,
                                __cpp2rust_grouping_183(
                                    &raw mut __tmp_56,
                                    (libc::nl_langinfo((65538_u32) as i32)).cast_const(),
                                )
                            ))),
                            vec![0],
                        );
                    }
                };
            }
        }
    }
}
impl Destructible for std_numpunct_byname_char_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_numpunct_byname_char_;
        (&raw mut (*this).__base.__base.__vptr)
            .write(VPtr::new(&std_numpunct_byname_char_::__VTABLE_0));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_numpunct_byname_char_::__VTABLE_1));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
pub unsafe fn __cpp2rust_group_184(
    __return: *mut Vec<libc::c_char>,
    digits: LvalueRef<Const<Vec<libc::c_char>>>,
    mut separator: libc::c_char,
    grouping: LvalueRef<Const<Vec<libc::c_char>>>,
) {
    let digits = digits.as_ptr() as *const Vec<libc::c_char>;
    let grouping = grouping.as_ptr() as *const Vec<libc::c_char>;
    if (*grouping).len() <= 1 {
        __return.write((*digits).clone());
        return;
    }
    let mut reversed: Vec<libc::c_char> = vec![0];
    let _dtor_reversed = DestroyGuard::new(&raw mut reversed);
    let mut group: usize = 0_usize;
    let mut count: i32 = 0;
    {
        let mut i: usize = (*digits).len() - 1;
        'loop_: while (i) > (0_usize) {
            'for_body: {
                let mut size: libc::c_char = (&(*grouping))[group];
                if ((size as i32) > (0)) && ((size as i32) != (127)) && ((count) == (size as i32)) {
                    {
                        (reversed).pop();
                        (reversed).push(separator);
                        (reversed).push(0)
                    };
                    count = 0;
                    if ((group).wrapping_add(1_usize)) < ((*grouping).len() - 1) {
                        group.prefix_inc();
                    }
                }
                {
                    let mut __tmp_57 = { (&(*digits))[(i).wrapping_sub(1_usize)] };
                    (reversed).pop();
                    (reversed).push(__tmp_57);
                    (reversed).push(0)
                };
                count.prefix_inc();
            }
            i.prefix_dec();
        }
    }
    {
        temporary!(__tmp_58: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
        {
            let _first: std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  = basic_string_rbegin_185 ( LvalueRef ::bind ( & mut reversed ) , ) ;
            let _last: std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  = basic_string_rend_186 ( LvalueRef ::bind ( & mut reversed ) , ) ;
            temporary!(__tmp_58 = CxxAllocator::zero_init());
            basic_string_construct_187(__return, _first, _last, LvalueRef::bind(&mut __tmp_58))
        }
    };
    return;
}
pub unsafe fn __cpp2rust_put_188(
    mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
    stream: LvalueRef<std_ios_base>,
    mut fill: libc::c_char,
    text: LvalueRef<Const<Vec<libc::c_char>>>,
    mut prefix: usize,
) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
    let stream = stream.as_ptr() as *mut std_ios_base;
    let text = text.as_ptr() as *const Vec<libc::c_char>;
    let mut width: isize = std_ios_base::width_11(LvalueRef::bind(&raw const (*stream)));
    let mut padding: usize = if (width) > (((*text).len() - 1) as isize) {
        (width as usize).wrapping_sub((*text).len() - 1)
    } else {
        0_usize
    };
    std_ios_base::width_12(LvalueRef::bind(&raw mut (*stream)), 0_isize);
    let mut adjust: std__Ios_Fmtflags = {
        let _a: std__Ios_Fmtflags = std_ios_base::flags_4(LvalueRef::bind(&raw const (*stream)));
        operator_bitand_115(_a, 176 as std__Ios_Fmtflags)
    };
    let mut before: usize = if (adjust as i32) == ((32 as std__Ios_Fmtflags) as i32) {
        (*text).len() - 1
    } else {
        if (adjust as i32) == ((16 as std__Ios_Fmtflags) as i32) {
            prefix
        } else {
            0_usize
        }
    };
    {
        let mut i: usize = 0_usize;
        'loop_: while (i) <= ((*text).len() - 1) {
            'for_body: {
                if (i) == (before) {
                    'loop_: while (padding) > (0_usize) {
                        'for_body: {
                            std_ostreambuf_iterator_char__std_char_traits_char__ :: operator_assign_4 ( LvalueRef::bind(&raw mut ( * ((std_ostreambuf_iterator_char__std_char_traits_char__ :: operator_deref ( LvalueRef::bind(&raw mut out ) , ) ).as_ptr() as *mut std_ostreambuf_iterator_char__std_char_traits_char__ ) ) ) , fill , ) ;
                            std_ostreambuf_iterator_char__std_char_traits_char__::operator_inc_6(
                                LvalueRef::bind(&raw mut out),
                            );
                        }
                        padding.prefix_dec();
                    }
                }
                if (i) < ((*text).len() - 1) {
                    std_ostreambuf_iterator_char__std_char_traits_char__ :: operator_assign_4 ( LvalueRef::bind(&raw mut ( * ((std_ostreambuf_iterator_char__std_char_traits_char__ :: operator_deref ( LvalueRef::bind(&raw mut out ) , ) ).as_ptr() as *mut std_ostreambuf_iterator_char__std_char_traits_char__ ) ) ) , ( & ( * text ) ) [   i   ] , ) ;
                    std_ostreambuf_iterator_char__std_char_traits_char__::operator_inc_6(
                        LvalueRef::bind(&raw mut out),
                    );
                }
            }
            i.prefix_inc();
        }
    }
    return out;
}
pub static mut id_101: std::cell::LazyCell<std_locale_id> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: std_locale_id = ZeroInitialization::zero_init();
        std_locale_id::constructor_2(&raw mut __v, std_locale___category { value: (2 as i32) });
        __v
    }
});
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___ {
    pub __base: std_locale_facet,
    pub __vptr:
        VPtr<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char____VTable>,
}
pub struct std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char____VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(
        *mut std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___,
        ::std::any::TypeId,
    ) -> *mut (),
    pub do_put_11: unsafe fn(
        LvalueRef<Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>>,
        std_ostreambuf_iterator_char__std_char_traits_char__,
        LvalueRef<std_ios_base>,
        libc::c_char,
        bool,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__,
    pub do_put_12: unsafe fn(
        LvalueRef<Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>>,
        std_ostreambuf_iterator_char__std_char_traits_char__,
        LvalueRef<std_ios_base>,
        libc::c_char,
        i64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__,
    pub do_put_13: unsafe fn(
        LvalueRef<Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>>,
        std_ostreambuf_iterator_char__std_char_traits_char__,
        LvalueRef<std_ios_base>,
        libc::c_char,
        i64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__,
    pub do_put_14: unsafe fn(
        LvalueRef<Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>>,
        std_ostreambuf_iterator_char__std_char_traits_char__,
        LvalueRef<std_ios_base>,
        libc::c_char,
        u64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__,
    pub do_put_15: unsafe fn(
        LvalueRef<Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>>,
        std_ostreambuf_iterator_char__std_char_traits_char__,
        LvalueRef<std_ios_base>,
        libc::c_char,
        u64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__,
    pub do_put_16: unsafe fn(
        LvalueRef<Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>>,
        std_ostreambuf_iterator_char__std_char_traits_char__,
        LvalueRef<std_ios_base>,
        libc::c_char,
        f64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__,
    pub do_put_17: unsafe fn(
        LvalueRef<Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>>,
        std_ostreambuf_iterator_char__std_char_traits_char__,
        LvalueRef<std_ios_base>,
        libc::c_char,
        f64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__,
    pub do_put_18: unsafe fn(
        LvalueRef<Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>>,
        std_ostreambuf_iterator_char__std_char_traits_char__,
        LvalueRef<std_ios_base>,
        libc::c_char,
        *const ::libc::c_void,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__,
}
impl std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___ {
    const __VTABLE_0: std_locale_facet_VTable = std_locale_facet_VTable {
        __type: TypeInfo::of::<
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___,
        >(c"St7num_putIcSt19ostreambuf_iteratorIcSt11char_traitsIcEEE"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(
                __this,
                std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___,
                __base
            )
                as *mut std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<
                    std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___,
                >()
            {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(
                __this,
                std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___,
                __base
            )
                as *mut std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(
                __this,
                std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___,
                __base
            )
                as *mut std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
    const __VTABLE_1:
        std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char____VTable =
        std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char____VTable {
            __type: TypeInfo::of::<
                std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___,
            >(c"St7num_putIcSt19ostreambuf_iteratorIcSt11char_traitsIcEEE"),
            __cast: |__this, __type| unsafe {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                ::core::ptr::null_mut()
            },
            do_put_11: |__this, __a0, __a1, __a2, __a3| unsafe {
                std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::do_put_11(LvalueRef::bind( __this.as_ptr() as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___  ), __a0,__a1,__a2,__a3,)
            },
            do_put_12: |__this, __a0, __a1, __a2, __a3| unsafe {
                std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::do_put_12(LvalueRef::bind( __this.as_ptr() as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___  ), __a0,__a1,__a2,__a3,)
            },
            do_put_13: |__this, __a0, __a1, __a2, __a3| unsafe {
                std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::do_put_13(LvalueRef::bind( __this.as_ptr() as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___  ), __a0,__a1,__a2,__a3,)
            },
            do_put_14: |__this, __a0, __a1, __a2, __a3| unsafe {
                std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::do_put_14(LvalueRef::bind( __this.as_ptr() as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___  ), __a0,__a1,__a2,__a3,)
            },
            do_put_15: |__this, __a0, __a1, __a2, __a3| unsafe {
                std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::do_put_15(LvalueRef::bind( __this.as_ptr() as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___  ), __a0,__a1,__a2,__a3,)
            },
            do_put_16: |__this, __a0, __a1, __a2, __a3| unsafe {
                std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::do_put_16(LvalueRef::bind( __this.as_ptr() as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___  ), __a0,__a1,__a2,__a3,)
            },
            do_put_17: |__this, __a0, __a1, __a2, __a3| unsafe {
                std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::do_put_17(LvalueRef::bind( __this.as_ptr() as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___  ), __a0,__a1,__a2,__a3,)
            },
            do_put_18: |__this, __a0, __a1, __a2, __a3| unsafe {
                std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::do_put_18(LvalueRef::bind( __this.as_ptr() as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___  ), __a0,__a1,__a2,__a3,)
            },
        };
    pub unsafe fn do_put_11_virtual(
        this: LvalueRef<
            Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>,
        >,
        __a0: std_ostreambuf_iterator_char__std_char_traits_char__,
        __a1: LvalueRef<std_ios_base>,
        __a2: libc::c_char,
        __a3: bool,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let __f = (*(this.as_ptr()
            as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___))
            .__vptr
            .get()
            .do_put_11;
        __f(this, __a0, __a1, __a2, __a3)
    }
    pub unsafe fn do_put_12_virtual(
        this: LvalueRef<
            Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>,
        >,
        __a0: std_ostreambuf_iterator_char__std_char_traits_char__,
        __a1: LvalueRef<std_ios_base>,
        __a2: libc::c_char,
        __a3: i64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let __f = (*(this.as_ptr()
            as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___))
            .__vptr
            .get()
            .do_put_12;
        __f(this, __a0, __a1, __a2, __a3)
    }
    pub unsafe fn do_put_13_virtual(
        this: LvalueRef<
            Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>,
        >,
        __a0: std_ostreambuf_iterator_char__std_char_traits_char__,
        __a1: LvalueRef<std_ios_base>,
        __a2: libc::c_char,
        __a3: i64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let __f = (*(this.as_ptr()
            as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___))
            .__vptr
            .get()
            .do_put_13;
        __f(this, __a0, __a1, __a2, __a3)
    }
    pub unsafe fn do_put_14_virtual(
        this: LvalueRef<
            Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>,
        >,
        __a0: std_ostreambuf_iterator_char__std_char_traits_char__,
        __a1: LvalueRef<std_ios_base>,
        __a2: libc::c_char,
        __a3: u64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let __f = (*(this.as_ptr()
            as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___))
            .__vptr
            .get()
            .do_put_14;
        __f(this, __a0, __a1, __a2, __a3)
    }
    pub unsafe fn do_put_15_virtual(
        this: LvalueRef<
            Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>,
        >,
        __a0: std_ostreambuf_iterator_char__std_char_traits_char__,
        __a1: LvalueRef<std_ios_base>,
        __a2: libc::c_char,
        __a3: u64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let __f = (*(this.as_ptr()
            as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___))
            .__vptr
            .get()
            .do_put_15;
        __f(this, __a0, __a1, __a2, __a3)
    }
    pub unsafe fn do_put_16_virtual(
        this: LvalueRef<
            Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>,
        >,
        __a0: std_ostreambuf_iterator_char__std_char_traits_char__,
        __a1: LvalueRef<std_ios_base>,
        __a2: libc::c_char,
        __a3: f64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let __f = (*(this.as_ptr()
            as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___))
            .__vptr
            .get()
            .do_put_16;
        __f(this, __a0, __a1, __a2, __a3)
    }
    pub unsafe fn do_put_17_virtual(
        this: LvalueRef<
            Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>,
        >,
        __a0: std_ostreambuf_iterator_char__std_char_traits_char__,
        __a1: LvalueRef<std_ios_base>,
        __a2: libc::c_char,
        __a3: f64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let __f = (*(this.as_ptr()
            as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___))
            .__vptr
            .get()
            .do_put_17;
        __f(this, __a0, __a1, __a2, __a3)
    }
    pub unsafe fn do_put_18_virtual(
        this: LvalueRef<
            Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>,
        >,
        __a0: std_ostreambuf_iterator_char__std_char_traits_char__,
        __a1: LvalueRef<std_ios_base>,
        __a2: libc::c_char,
        __a3: *const ::libc::c_void,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let __f = (*(this.as_ptr()
            as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___))
            .__vptr
            .get()
            .do_put_18;
        __f(this, __a0, __a1, __a2, __a3)
    }
}
impl std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___ {
    unsafe fn delete_virtual(
        __p: *mut std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___,
    ) {
        let __p = base_ptr!(__p, __base) as *mut std_locale_facet;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>,
    ) {
        let __p = this.as_ptr()
            as *mut std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___;
        let __p = base_ptr!(__p, __base) as *mut std_locale_facet;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___ {
    pub unsafe fn constructor_1(this: *mut Self, mut references: usize) {
        std_locale_facet::constructor_2(&raw mut (*this).__base, references);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__VTABLE_0,
        ));
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__VTABLE_1,
        ));
    }
    pub unsafe fn put_2(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: libc::c_char,
        mut value: bool,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.as_ptr()
            as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___;
        let stream = stream.as_ptr() as *mut std_ios_base;
        return std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::do_put_11_virtual ( LvalueRef::bind(this ) , out , LvalueRef ::bind ( stream ) , fill , value , ) ;
    }
    pub unsafe fn put_3(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: libc::c_char,
        mut value: i64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.as_ptr()
            as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___;
        let stream = stream.as_ptr() as *mut std_ios_base;
        return std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::do_put_12_virtual ( LvalueRef::bind(this ) , out , LvalueRef ::bind ( stream ) , fill , value , ) ;
    }
    pub unsafe fn put_5(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: libc::c_char,
        mut value: u64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.as_ptr()
            as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___;
        let stream = stream.as_ptr() as *mut std_ios_base;
        return std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::do_put_14_virtual ( LvalueRef::bind(this ) , out , LvalueRef ::bind ( stream ) , fill , value , ) ;
    }
    unsafe fn do_put_11(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: libc::c_char,
        mut value: bool,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.as_ptr()
            as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___;
        let stream = stream.as_ptr() as *mut std_ios_base;
        if (({
            let _a: std__Ios_Fmtflags =
                std_ios_base::flags_4(LvalueRef::bind(&raw const (*stream)));
            operator_bitand_115(_a, 1 as std__Ios_Fmtflags)
        }) as i32)
            == (((0) as std__Ios_Fmtflags) as i32)
        {
            return std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::do_put_12_virtual ( LvalueRef::bind(this ) , out , LvalueRef ::bind ( stream ) , fill ,   value as i64   , ) ;
        }
        let names: *const std_numpunct_char_ = (use_facet_107(LvalueRef::bind(
            (std_ios_base::_M_getloc(LvalueRef::bind(&raw const (*stream)))).as_ptr()
                as *const std_locale,
        )))
        .as_ptr() as *const std_numpunct_char_;
        return {
            temporary!(__tmp_59: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_59,
                    if value {
                        std_numpunct_char_::truename(
                            LvalueRef::bind(&raw const (*names)),
                            &raw mut __tmp_59,
                        );
                    } else {
                        std_numpunct_char_::falsename(
                            LvalueRef::bind(&raw const (*names)),
                            &raw mut __tmp_59,
                        );
                    }
                );
                __cpp2rust_put_188(
                    out,
                    LvalueRef::bind(stream),
                    fill,
                    LvalueRef::bind(&mut __tmp_59),
                    0_usize,
                )
            }
        };
    }
    unsafe fn do_put_12(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: libc::c_char,
        mut value: i64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.as_ptr()
            as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___;
        let stream = stream.as_ptr() as *mut std_ios_base;
        return std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__put_signed ( LvalueRef::bind(this ) , out , LvalueRef ::bind ( stream ) , fill , value , ) ;
    }
    unsafe fn do_put_13(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: libc::c_char,
        mut value: i64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.as_ptr()
            as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___;
        let stream = stream.as_ptr() as *mut std_ios_base;
        return std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__put_signed ( LvalueRef::bind(this ) , out , LvalueRef ::bind ( stream ) , fill , value , ) ;
    }
    unsafe fn do_put_14(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: libc::c_char,
        mut value: u64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.as_ptr()
            as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___;
        let stream = stream.as_ptr() as *mut std_ios_base;
        return std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__put_integer ( LvalueRef::bind(this ) , out , LvalueRef ::bind ( stream ) , fill , value , c"" .as_ptr() , ) ;
    }
    unsafe fn do_put_15(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: libc::c_char,
        mut value: u64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.as_ptr()
            as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___;
        let stream = stream.as_ptr() as *mut std_ios_base;
        return std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__put_integer ( LvalueRef::bind(this ) , out , LvalueRef ::bind ( stream ) , fill , value , c"" .as_ptr() , ) ;
    }
    unsafe fn do_put_16(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: libc::c_char,
        mut value: f64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.as_ptr()
            as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___;
        let stream = stream.as_ptr() as *mut std_ios_base;
        return std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__put_float_24_double ( LvalueRef::bind(this ) , out , LvalueRef ::bind ( stream ) , fill , value , c"" .as_ptr() , ) ;
    }
    unsafe fn do_put_17(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: libc::c_char,
        mut value: f64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.as_ptr()
            as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___;
        let stream = stream.as_ptr() as *mut std_ios_base;
        return std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__put_float_24_long_double ( LvalueRef::bind(this ) , out , LvalueRef ::bind ( stream ) , fill , value , c"L" .as_ptr() , ) ;
    }
    unsafe fn do_put_18(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: libc::c_char,
        mut value: *const ::libc::c_void,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.as_ptr()
            as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___;
        let stream = stream.as_ptr() as *mut std_ios_base;
        let mut flags: std__Ios_Fmtflags =
            std_ios_base::flags_4(LvalueRef::bind(&raw const (*stream)));
        std_ios_base::flags_5(LvalueRef::bind(&raw mut (*stream)), {
            let _a: std__Ios_Fmtflags = {
                let _a: std__Ios_Fmtflags = {
                    let _a: std__Ios_Fmtflags = flags;
                    operator_bitand_115(_a, {
                        let _a: std__Ios_Fmtflags = {
                            let _a: std__Ios_Fmtflags = 74 as std__Ios_Fmtflags;
                            operator_bitor_116(_a, 16384 as std__Ios_Fmtflags)
                        };
                        operator_bitnot_117(_a)
                    })
                };
                operator_bitor_116(_a, 8 as std__Ios_Fmtflags)
            };
            operator_bitor_116(_a, 512 as std__Ios_Fmtflags)
        });
        out =
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__put_integer(
                LvalueRef::bind(this),
                out,
                LvalueRef::bind(stream),
                fill,
                value as u64,
                c"".as_ptr(),
            );
        std_ios_base::flags_5(LvalueRef::bind(&raw mut (*stream)), flags);
        return out;
    }
    unsafe fn __has(stream: LvalueRef<std_ios_base>, mut flag: std__Ios_Fmtflags) -> bool {
        let stream = stream.as_ptr() as *mut std_ios_base;
        return (({
            let _a: std__Ios_Fmtflags =
                std_ios_base::flags_4(LvalueRef::bind(&raw const (*stream)));
            operator_bitand_115(_a, flag)
        }) as i32)
            != (((0) as std__Ios_Fmtflags) as i32);
    }
    unsafe fn __put_signed(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: libc::c_char,
        mut value: i64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.as_ptr()
            as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___;
        let stream = stream.as_ptr() as *mut std_ios_base;
        let mut base: std__Ios_Fmtflags = {
            let _a: std__Ios_Fmtflags =
                std_ios_base::flags_4(LvalueRef::bind(&raw const (*stream)));
            operator_bitand_115(_a, 74 as std__Ios_Fmtflags)
        };
        if ((base as i32) == ((64 as std__Ios_Fmtflags) as i32))
            || ((base as i32) == ((8 as std__Ios_Fmtflags) as i32))
        {
            return std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__put_integer ( LvalueRef::bind(this ) , out , LvalueRef ::bind ( stream ) , fill , std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__to_unsigned ( value , ) , c"" .as_ptr() , ) ;
        }
        let mut magnitude: u64 = value as u64;
        if (value) < (0_i64) {
            return std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__put_integer ( LvalueRef::bind(this ) , out , LvalueRef ::bind ( stream ) , fill , ( 0_u64 ) . wrapping_sub ( magnitude ) , c"-" .as_ptr() , ) ;
        }
        return {
            let __object = this;
            let _stream: *mut std_ios_base = stream;
            let _sign: *const libc::c_char =
                if std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__has(
                    LvalueRef::bind(stream),
                    2048 as std__Ios_Fmtflags,
                ) {
                    c"+".as_ptr()
                } else {
                    c"".as_ptr()
                };
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__put_integer(
                LvalueRef::bind(__object),
                out,
                LvalueRef::bind(_stream),
                fill,
                magnitude,
                _sign,
            )
        };
    }
    unsafe fn __to_unsigned(mut value: i64) -> u64 {
        return value as u64;
    }
    unsafe fn __widen(
        __return: *mut Vec<libc::c_char>,
        kinds: LvalueRef<Const<std_ctype_char_>>,
        mut text: *const libc::c_char,
    ) {
        let kinds = kinds.as_ptr() as *const std_ctype_char_;
        let mut result: Vec<libc::c_char> = vec![0];
        let _dtor_result = DestroyGuard::new(&raw mut result);
        'loop_: while ((*text) as i32) != (('\0' as libc::c_char) as i32) {
            'for_body: {
                {
                    let mut __tmp_60 =
                        { std_ctype_char_::widen_10(LvalueRef::bind(&raw const (*kinds)), *text) };
                    (result).pop();
                    (result).push(__tmp_60);
                    (result).push(0)
                };
            }
            text.prefix_inc();
        }
        __return.write(std::mem::replace(&mut result, vec![0]));
        return;
    }
    unsafe fn __put_integer(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: libc::c_char,
        mut value: u64,
        mut sign: *const libc::c_char,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.as_ptr()
            as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___;
        let stream = stream.as_ptr() as *mut std_ios_base;
        let mut base: std__Ios_Fmtflags = {
            let _a: std__Ios_Fmtflags =
                std_ios_base::flags_4(LvalueRef::bind(&raw const (*stream)));
            operator_bitand_115(_a, 74 as std__Ios_Fmtflags)
        };
        let kinds: *const std_ctype_char_ = (use_facet_108(LvalueRef::bind(
            (std_ios_base::_M_getloc(LvalueRef::bind(&raw const (*stream)))).as_ptr()
                as *const std_locale,
        )))
        .as_ptr() as *const std_ctype_char_;
        let mut upper: bool =
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__has(
                LvalueRef::bind(stream),
                16384 as std__Ios_Fmtflags,
            );
        let mut radix: u32 = if (base as i32) == ((64 as std__Ios_Fmtflags) as i32) {
            8
        } else {
            if (base as i32) == ((8 as std__Ios_Fmtflags) as i32) {
                16
            } else {
                10
            }
        } as u32;
        object!(prefix, Vec<libc::c_char>, |prefix| {
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__widen(
                prefix,
                LvalueRef::bind(kinds),
                sign,
            )
        });
        let mut has_base: bool = ((value) != (0_u64))
            && (std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__has(
                LvalueRef::bind(stream),
                512 as std__Ios_Fmtflags,
            ));
        if (has_base) && ((radix) == (16_u32)) {
            {
                temporary!(__tmp_61: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    prefix = std::mem::replace( &mut ( * (temporary!(__tmp_61, std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__widen ( &raw mut __tmp_61 , LvalueRef ::bind ( kinds ) , ( * if upper {   c"0X".as_ptr().cast::<[ libc::c_char ; 3] >()   } else {   c"0x".as_ptr().cast::<[ libc::c_char ; 3] >()   } ) .as_ptr() , ) ) ) )  , vec![0]) ;
                }
            };
        }
        let mut reversed: Vec<libc::c_char> = vec![0];
        let _dtor_reversed = DestroyGuard::new(&raw mut reversed);
        let mut __do_while = true;
        'loop_: while __do_while || ((value) != (0_u64)) {
            __do_while = false;
            let mut digit: u32 = ((value).wrapping_rem(radix as u64)) as u32;
            {
                let mut __tmp_62 = {
                    std_ctype_char_::widen_10(
                        LvalueRef::bind(&raw const (*kinds)),
                        if (digit) < (10_u32) {
                            (('0' as libc::c_char) as u32).wrapping_add(digit)
                        } else {
                            ((if upper {
                                'A' as libc::c_char
                            } else {
                                'a' as libc::c_char
                            }) as u32)
                                .wrapping_add((digit).wrapping_sub(10_u32))
                        } as libc::c_char,
                    )
                };
                (reversed).pop();
                (reversed).push(__tmp_62);
                (reversed).push(0)
            };
            value = (value).wrapping_div(radix as u64);
        }
        object!(digits, Vec<libc::c_char>, |digits| {
            temporary!(__tmp_63: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
            {
                let _first: std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  = basic_string_rbegin_185 ( LvalueRef ::bind ( & mut reversed ) , ) ;
                let _last: std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  = basic_string_rend_186 ( LvalueRef ::bind ( & mut reversed ) , ) ;
                temporary!(__tmp_63 = CxxAllocator::zero_init());
                basic_string_construct_187(digits, _first, _last, LvalueRef::bind(&mut __tmp_63))
            }
        });
        let marks: *const std_numpunct_char_ = (use_facet_107(LvalueRef::bind(
            (std_ios_base::_M_getloc(LvalueRef::bind(&raw const (*stream)))).as_ptr()
                as *const std_locale,
        )))
        .as_ptr() as *const std_numpunct_char_;
        {
            temporary!(__tmp_65: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_64: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                digits = std::mem::replace(
                    &mut (*(temporary!(__tmp_64, {
                        let _separator: libc::c_char =
                            std_numpunct_char_::thousands_sep(LvalueRef::bind(&raw const (*marks)));
                        temporary!(
                            __tmp_65,
                            std_numpunct_char_::grouping(
                                LvalueRef::bind(&raw const (*marks)),
                                &raw mut __tmp_65,
                            )
                        );
                        __cpp2rust_group_184(
                            &raw mut __tmp_64,
                            LvalueRef::bind(&digits),
                            _separator,
                            LvalueRef::bind(&mut __tmp_65),
                        )
                    }))),
                    vec![0],
                );
            }
        };
        if (has_base) && ((radix) == (8_u32)) {
            {
                temporary!(__tmp_67: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                temporary!(__tmp_66: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                {
                    let mut __v: RandomAccessIterator<libc::c_char> =
                        ZeroInitialization::zero_init();
                    {
                        let _self_: *mut Vec<libc::c_char> = &mut digits;
                        temporary!(
                            __tmp_66,
                            Constructor::construct(
                                &raw mut __tmp_66,
                                ((temporary!(
                                    __tmp_67 = RandomAccessIterator::Vec((digits).as_mut_ptr())
                                ))
                                .bind_lvalue_const(),)
                            )
                        );
                        basic_string_insert_189(
                            &raw mut __v,
                            LvalueRef::bind(_self_),
                            ParameterObject::bind(&mut __tmp_66),
                            std_ctype_char_::widen_10(
                                LvalueRef::bind(&raw const (*kinds)),
                                '0' as libc::c_char,
                            ),
                        )
                    };
                }
            };
        }
        return {
            temporary!(__tmp_68: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_68 = {
                        let mut __s = (prefix).clone();
                        __s.append_chars((digits).chars());
                        __s
                    }
                );
                let _prefix: usize = (prefix).len() - 1;
                __cpp2rust_put_188(
                    out,
                    LvalueRef::bind(stream),
                    fill,
                    LvalueRef::bind(&mut __tmp_68),
                    _prefix,
                )
            }
        };
    }
    unsafe fn __put_float_24_double(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: libc::c_char,
        mut value: f64,
        mut length: *const libc::c_char,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.as_ptr()
            as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___;
        let stream = stream.as_ptr() as *mut std_ios_base;
        let mut kind: std__Ios_Fmtflags = {
            let _a: std__Ios_Fmtflags =
                std_ios_base::flags_4(LvalueRef::bind(&raw const (*stream)));
            operator_bitand_115(_a, 260 as std__Ios_Fmtflags)
        };
        let mut upper: bool =
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__has(
                LvalueRef::bind(stream),
                16384 as std__Ios_Fmtflags,
            );
        let mut is_hex: bool = (kind as i32) == ((260 as std__Ios_Fmtflags) as i32);
        let mut format: Vec<libc::c_char> = std::slice::from_raw_parts(
            c"%".as_ptr(),
            (0..).take_while(|&i| *(c"%".as_ptr()).add(i) != 0).count() + 1,
        )
        .to_vec();
        let _dtor_format = DestroyGuard::new(&raw mut format);
        if std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__has(
            LvalueRef::bind(stream),
            2048 as std__Ios_Fmtflags,
        ) {
            {
                (format).append_chars(&['+' as libc::c_char]);
            };
        }
        if std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__has(
            LvalueRef::bind(stream),
            1024 as std__Ios_Fmtflags,
        ) {
            {
                (format).append_chars(&['#' as libc::c_char]);
            };
        }
        if !(is_hex) {
            {
                let __s =
                    ::std::slice::from_raw_parts(c".*".as_ptr(), libc::strlen(c".*".as_ptr()))
                        .to_vec();
                (format).append_chars(&__s);
            };
        }
        {
            let __s = ::std::slice::from_raw_parts(length, libc::strlen(length)).to_vec();
            (format).append_chars(&__s);
        };
        {
            (format).append_chars(&[if is_hex {
                if upper {
                    'A' as libc::c_char
                } else {
                    'a' as libc::c_char
                }
            } else {
                if (kind as i32) == ((4 as std__Ios_Fmtflags) as i32) {
                    if upper {
                        'F' as libc::c_char
                    } else {
                        'f' as libc::c_char
                    }
                } else {
                    if (kind as i32) == ((256 as std__Ios_Fmtflags) as i32) {
                        if upper {
                            'E' as libc::c_char
                        } else {
                            'e' as libc::c_char
                        }
                    } else {
                        if upper {
                            'G' as libc::c_char
                        } else {
                            'g' as libc::c_char
                        }
                    }
                }
            }]);
        };
        let mut precision: i32 =
            std_ios_base::precision_9(LvalueRef::bind(&raw const (*stream))) as i32;
        let mut size: i32 = if is_hex {
            libc::snprintf(
                std::ptr::null_mut() as *mut libc::c_char,
                0_usize as usize,
                (format).as_ptr() as *const libc::c_char,
                value,
            )
        } else {
            libc::snprintf(
                std::ptr::null_mut() as *mut libc::c_char,
                0_usize as usize,
                (format).as_ptr() as *const libc::c_char,
                precision,
                value,
            )
        };
        object!(text, CxxVector<libc::c_char>, |text| {
            temporary!(__tmp_69: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_69 = CxxAllocator::zero_init());
                throwing_vector_construct_190(
                    text,
                    (size as usize).wrapping_add(1_usize),
                    LvalueRef::bind(&mut __tmp_69),
                )
            }
        });
        if is_hex {
            libc::snprintf(
                (text).data() as *mut libc::c_char,
                (text).size() as usize,
                (format).as_ptr() as *const libc::c_char,
                value,
            );
        } else {
            libc::snprintf(
                (text).data() as *mut libc::c_char,
                (text).size() as usize,
                (format).as_ptr() as *const libc::c_char,
                precision,
                value,
            );
        }
        let kinds: *const std_ctype_char_ = (use_facet_108(LvalueRef::bind(
            (std_ios_base::_M_getloc(LvalueRef::bind(&raw const (*stream)))).as_ptr()
                as *const std_locale,
        )))
        .as_ptr() as *const std_ctype_char_;
        let mut next: usize = 0_usize;
        let mut end: usize = size as usize;
        let mut result: Vec<libc::c_char> = vec![0];
        let _dtor_result = DestroyGuard::new(&raw mut result);
        if (((*(text).element(0_usize)) as i32) == (('-' as libc::c_char) as i32))
            || (((*(text).element(0_usize)) as i32) == (('+' as libc::c_char) as i32))
        {
            {
                let mut __tmp_70 = {
                    std_ctype_char_::widen_10(
                        LvalueRef::bind(&raw const (*kinds)),
                        *(text).element(next),
                    )
                };
                (result).pop();
                (result).push(__tmp_70);
                (result).push(0)
            };
            next.prefix_inc();
        }
        if (is_hex)
            && (((end).wrapping_sub(next)) > (2_usize))
            && (((*(text).element(next)) as i32) == (('0' as libc::c_char) as i32))
            && ((((*(text).element((next).wrapping_add(1_usize))) as i32)
                == (('x' as libc::c_char) as i32))
                || (((*(text).element((next).wrapping_add(1_usize))) as i32)
                    == (('X' as libc::c_char) as i32)))
        {
            {
                let mut __tmp_71 = {
                    std_ctype_char_::widen_10(
                        LvalueRef::bind(&raw const (*kinds)),
                        *(text).element(next),
                    )
                };
                (result).pop();
                (result).push(__tmp_71);
                (result).push(0)
            };
            {
                let mut __tmp_72 = {
                    std_ctype_char_::widen_10(
                        LvalueRef::bind(&raw const (*kinds)),
                        *(text).element((next).wrapping_add(1_usize)),
                    )
                };
                (result).pop();
                (result).push(__tmp_72);
                (result).push(0)
            };
            next = (next).wrapping_add(2_usize);
        }
        let mut prefix: usize = (result).len() - 1;
        let marks: *const std_numpunct_char_ = (use_facet_107(LvalueRef::bind(
            (std_ios_base::_M_getloc(LvalueRef::bind(&raw const (*stream)))).as_ptr()
                as *const std_locale,
        )))
        .as_ptr() as *const std_numpunct_char_;
        let mut digits: Vec<libc::c_char> = vec![0];
        let _dtor_digits = DestroyGuard::new(&raw mut digits);
        'loop_: while ((next) < (end))
            && (((*(text).element(next)) as i32) >= (('0' as libc::c_char) as i32))
            && (((*(text).element(next)) as i32) <= (('9' as libc::c_char) as i32))
        {
            {
                let mut __tmp_73 = {
                    std_ctype_char_::widen_10(
                        LvalueRef::bind(&raw const (*kinds)),
                        *(text).element(next),
                    )
                };
                (digits).pop();
                (digits).push(__tmp_73);
                (digits).push(0)
            };
            next.prefix_inc();
        }
        {
            temporary!(__tmp_75: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_74: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                (result).append_chars(
                    (*temporary!(
                        __tmp_74,
                        if is_hex {
                            (&raw mut __tmp_74).write((digits).clone());
                        } else {
                            {
                                let _separator: libc::c_char = std_numpunct_char_::thousands_sep(
                                    LvalueRef::bind(&raw const (*marks)),
                                );
                                temporary!(
                                    __tmp_75,
                                    std_numpunct_char_::grouping(
                                        LvalueRef::bind(&raw const (*marks)),
                                        &raw mut __tmp_75,
                                    )
                                );
                                __cpp2rust_group_184(
                                    &raw mut __tmp_74,
                                    LvalueRef::bind(&digits),
                                    _separator,
                                    LvalueRef::bind(&mut __tmp_75),
                                )
                            };
                        }
                    ))
                    .chars(),
                );
            }
        };
        if ((next) < (end))
            && (!((digits).len() <= 1))
            && (((*(text).element(next)) as i32) != (('e' as libc::c_char) as i32))
            && (((*(text).element(next)) as i32) != (('E' as libc::c_char) as i32))
            && (((*(text).element(next)) as i32) != (('p' as libc::c_char) as i32))
            && (((*(text).element(next)) as i32) != (('P' as libc::c_char) as i32))
        {
            {
                let mut __tmp_76 =
                    { std_numpunct_char_::decimal_point(LvalueRef::bind(&raw const (*marks))) };
                (result).pop();
                (result).push(__tmp_76);
                (result).push(0)
            };
            next.prefix_inc();
        }
        'loop_: while (next) < (end) {
            'for_body: {
                {
                    let mut __tmp_77 = {
                        std_ctype_char_::widen_10(
                            LvalueRef::bind(&raw const (*kinds)),
                            *(text).element(next),
                        )
                    };
                    (result).pop();
                    (result).push(__tmp_77);
                    (result).push(0)
                };
            }
            next.prefix_inc();
        }
        return __cpp2rust_put_188(
            out,
            LvalueRef::bind(stream),
            fill,
            LvalueRef::bind(&result),
            prefix,
        );
    }
    unsafe fn __put_float_24_long_double(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: libc::c_char,
        mut value: f64,
        mut length: *const libc::c_char,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.as_ptr()
            as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___;
        let stream = stream.as_ptr() as *mut std_ios_base;
        let mut kind: std__Ios_Fmtflags = {
            let _a: std__Ios_Fmtflags =
                std_ios_base::flags_4(LvalueRef::bind(&raw const (*stream)));
            operator_bitand_115(_a, 260 as std__Ios_Fmtflags)
        };
        let mut upper: bool =
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__has(
                LvalueRef::bind(stream),
                16384 as std__Ios_Fmtflags,
            );
        let mut is_hex: bool = (kind as i32) == ((260 as std__Ios_Fmtflags) as i32);
        let mut format: Vec<libc::c_char> = std::slice::from_raw_parts(
            c"%".as_ptr(),
            (0..).take_while(|&i| *(c"%".as_ptr()).add(i) != 0).count() + 1,
        )
        .to_vec();
        let _dtor_format = DestroyGuard::new(&raw mut format);
        if std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__has(
            LvalueRef::bind(stream),
            2048 as std__Ios_Fmtflags,
        ) {
            {
                (format).append_chars(&['+' as libc::c_char]);
            };
        }
        if std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__has(
            LvalueRef::bind(stream),
            1024 as std__Ios_Fmtflags,
        ) {
            {
                (format).append_chars(&['#' as libc::c_char]);
            };
        }
        if !(is_hex) {
            {
                let __s =
                    ::std::slice::from_raw_parts(c".*".as_ptr(), libc::strlen(c".*".as_ptr()))
                        .to_vec();
                (format).append_chars(&__s);
            };
        }
        {
            let __s = ::std::slice::from_raw_parts(length, libc::strlen(length)).to_vec();
            (format).append_chars(&__s);
        };
        {
            (format).append_chars(&[if is_hex {
                if upper {
                    'A' as libc::c_char
                } else {
                    'a' as libc::c_char
                }
            } else {
                if (kind as i32) == ((4 as std__Ios_Fmtflags) as i32) {
                    if upper {
                        'F' as libc::c_char
                    } else {
                        'f' as libc::c_char
                    }
                } else {
                    if (kind as i32) == ((256 as std__Ios_Fmtflags) as i32) {
                        if upper {
                            'E' as libc::c_char
                        } else {
                            'e' as libc::c_char
                        }
                    } else {
                        if upper {
                            'G' as libc::c_char
                        } else {
                            'g' as libc::c_char
                        }
                    }
                }
            }]);
        };
        let mut precision: i32 =
            std_ios_base::precision_9(LvalueRef::bind(&raw const (*stream))) as i32;
        let mut size: i32 = if is_hex {
            libcc2rs::unsafe_va::vsnprintf(
                std::ptr::null_mut() as *mut libc::c_char,
                0_usize as usize,
                (format).as_ptr() as *const libc::c_char,
                [(value).into()].as_ptr(),
            )
        } else {
            libcc2rs::unsafe_va::vsnprintf(
                std::ptr::null_mut() as *mut libc::c_char,
                0_usize as usize,
                (format).as_ptr() as *const libc::c_char,
                [(precision).into(), (value).into()].as_ptr(),
            )
        };
        object!(text, CxxVector<libc::c_char>, |text| {
            temporary!(__tmp_78: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_78 = CxxAllocator::zero_init());
                throwing_vector_construct_190(
                    text,
                    (size as usize).wrapping_add(1_usize),
                    LvalueRef::bind(&mut __tmp_78),
                )
            }
        });
        if is_hex {
            libcc2rs::unsafe_va::vsnprintf(
                (text).data() as *mut libc::c_char,
                (text).size() as usize,
                (format).as_ptr() as *const libc::c_char,
                [(value).into()].as_ptr(),
            );
        } else {
            libcc2rs::unsafe_va::vsnprintf(
                (text).data() as *mut libc::c_char,
                (text).size() as usize,
                (format).as_ptr() as *const libc::c_char,
                [(precision).into(), (value).into()].as_ptr(),
            );
        }
        let kinds: *const std_ctype_char_ = (use_facet_108(LvalueRef::bind(
            (std_ios_base::_M_getloc(LvalueRef::bind(&raw const (*stream)))).as_ptr()
                as *const std_locale,
        )))
        .as_ptr() as *const std_ctype_char_;
        let mut next: usize = 0_usize;
        let mut end: usize = size as usize;
        let mut result: Vec<libc::c_char> = vec![0];
        let _dtor_result = DestroyGuard::new(&raw mut result);
        if (((*(text).element(0_usize)) as i32) == (('-' as libc::c_char) as i32))
            || (((*(text).element(0_usize)) as i32) == (('+' as libc::c_char) as i32))
        {
            {
                let mut __tmp_79 = {
                    std_ctype_char_::widen_10(
                        LvalueRef::bind(&raw const (*kinds)),
                        *(text).element(next),
                    )
                };
                (result).pop();
                (result).push(__tmp_79);
                (result).push(0)
            };
            next.prefix_inc();
        }
        if (is_hex)
            && (((end).wrapping_sub(next)) > (2_usize))
            && (((*(text).element(next)) as i32) == (('0' as libc::c_char) as i32))
            && ((((*(text).element((next).wrapping_add(1_usize))) as i32)
                == (('x' as libc::c_char) as i32))
                || (((*(text).element((next).wrapping_add(1_usize))) as i32)
                    == (('X' as libc::c_char) as i32)))
        {
            {
                let mut __tmp_80 = {
                    std_ctype_char_::widen_10(
                        LvalueRef::bind(&raw const (*kinds)),
                        *(text).element(next),
                    )
                };
                (result).pop();
                (result).push(__tmp_80);
                (result).push(0)
            };
            {
                let mut __tmp_81 = {
                    std_ctype_char_::widen_10(
                        LvalueRef::bind(&raw const (*kinds)),
                        *(text).element((next).wrapping_add(1_usize)),
                    )
                };
                (result).pop();
                (result).push(__tmp_81);
                (result).push(0)
            };
            next = (next).wrapping_add(2_usize);
        }
        let mut prefix: usize = (result).len() - 1;
        let marks: *const std_numpunct_char_ = (use_facet_107(LvalueRef::bind(
            (std_ios_base::_M_getloc(LvalueRef::bind(&raw const (*stream)))).as_ptr()
                as *const std_locale,
        )))
        .as_ptr() as *const std_numpunct_char_;
        let mut digits: Vec<libc::c_char> = vec![0];
        let _dtor_digits = DestroyGuard::new(&raw mut digits);
        'loop_: while ((next) < (end))
            && (((*(text).element(next)) as i32) >= (('0' as libc::c_char) as i32))
            && (((*(text).element(next)) as i32) <= (('9' as libc::c_char) as i32))
        {
            {
                let mut __tmp_82 = {
                    std_ctype_char_::widen_10(
                        LvalueRef::bind(&raw const (*kinds)),
                        *(text).element(next),
                    )
                };
                (digits).pop();
                (digits).push(__tmp_82);
                (digits).push(0)
            };
            next.prefix_inc();
        }
        {
            temporary!(__tmp_84: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_83: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                (result).append_chars(
                    (*temporary!(
                        __tmp_83,
                        if is_hex {
                            (&raw mut __tmp_83).write((digits).clone());
                        } else {
                            {
                                let _separator: libc::c_char = std_numpunct_char_::thousands_sep(
                                    LvalueRef::bind(&raw const (*marks)),
                                );
                                temporary!(
                                    __tmp_84,
                                    std_numpunct_char_::grouping(
                                        LvalueRef::bind(&raw const (*marks)),
                                        &raw mut __tmp_84,
                                    )
                                );
                                __cpp2rust_group_184(
                                    &raw mut __tmp_83,
                                    LvalueRef::bind(&digits),
                                    _separator,
                                    LvalueRef::bind(&mut __tmp_84),
                                )
                            };
                        }
                    ))
                    .chars(),
                );
            }
        };
        if ((next) < (end))
            && (!((digits).len() <= 1))
            && (((*(text).element(next)) as i32) != (('e' as libc::c_char) as i32))
            && (((*(text).element(next)) as i32) != (('E' as libc::c_char) as i32))
            && (((*(text).element(next)) as i32) != (('p' as libc::c_char) as i32))
            && (((*(text).element(next)) as i32) != (('P' as libc::c_char) as i32))
        {
            {
                let mut __tmp_85 =
                    { std_numpunct_char_::decimal_point(LvalueRef::bind(&raw const (*marks))) };
                (result).pop();
                (result).push(__tmp_85);
                (result).push(0)
            };
            next.prefix_inc();
        }
        'loop_: while (next) < (end) {
            'for_body: {
                {
                    let mut __tmp_86 = {
                        std_ctype_char_::widen_10(
                            LvalueRef::bind(&raw const (*kinds)),
                            *(text).element(next),
                        )
                    };
                    (result).pop();
                    (result).push(__tmp_86);
                    (result).push(0)
                };
            }
            next.prefix_inc();
        }
        return __cpp2rust_put_188(
            out,
            LvalueRef::bind(stream),
            fill,
            LvalueRef::bind(&result),
            prefix,
        );
    }
}
impl Destructible for std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___;
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__VTABLE_0,
        ));
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__VTABLE_1,
        ));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
static mut table_179: std::cell::LazyCell<std___cpp2rust_ctype_table> =
    std::cell::LazyCell::new(|| unsafe { libcc2rs::take_static_value() });
static table_179_guard: libcc2rs::StaticGuard = libcc2rs::StaticGuard::new();
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_basic_ios_char__std_char_traits_char__ {
    pub __base: std_ios_base,
    buffer_: *mut std_basic_streambuf_char__std_char_traits_char__,
    tie_: *mut std_basic_ostream_char__std_char_traits_char__,
    fill_: libc::c_char,
    has_fill_: bool,
}
impl std_basic_ios_char__std_char_traits_char__ {
    const __VTABLE_0: std_ios_base_VTable = std_ios_base_VTable {
        __type: TypeInfo::of::<std_basic_ios_char__std_char_traits_char__>(
            c"St9basic_iosIcSt11char_traitsIcEE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_basic_ios_char__std_char_traits_char__, __base)
                as *mut std_basic_ios_char__std_char_traits_char__;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_basic_ios_char__std_char_traits_char__>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_basic_ios_char__std_char_traits_char__, __base)
                as *mut std_basic_ios_char__std_char_traits_char__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_basic_ios_char__std_char_traits_char__, __base)
                as *mut std_basic_ios_char__std_char_traits_char__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl std_basic_ios_char__std_char_traits_char__ {
    unsafe fn delete_virtual(__p: *mut std_basic_ios_char__std_char_traits_char__) {
        let __p = base_ptr!(__p, __base) as *mut std_ios_base;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_basic_ios_char__std_char_traits_char__ {
    unsafe fn destroy_virtual(this: LvalueRef<std_basic_ios_char__std_char_traits_char__>) {
        let __p = this.as_ptr() as *mut std_basic_ios_char__std_char_traits_char__;
        let __p = base_ptr!(__p, __base) as *mut std_ios_base;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_basic_ios_char__std_char_traits_char__ {
    pub unsafe fn clear(this: LvalueRef<Self>, mut state: std__Ios_Iostate) {
        let this = this.as_ptr() as *mut std_basic_ios_char__std_char_traits_char__;
        (*this).__base.state_ = if !(((*this).buffer_).is_null()) {
            state
        } else {
            {
                let _a: std__Ios_Iostate = state;
                operator_bitor_123(_a, 1 as std__Ios_Iostate)
            }
        };
        if (({
            let _a: std__Ios_Iostate = (*this).__base.exceptions_;
            let _b: std__Ios_Iostate = (*this).__base.state_;
            operator_bitand_122(_a, _b)
        }) as i32)
            != ((0 as std__Ios_Iostate) as i32)
        {
            {
                temporary!(__tmp_87: std_error_code = ZeroInitialization::zero_init());
                ::libcc2rs::throw_unsafe(
                    {
                        let __p: *mut std_ios_base_failure =
                            Box::leak(Box::new(<std_ios_base_failure>::zero_init()));
                        std_ios_base_failure::constructor_2(
                            __p,
                            c"basic_ios::clear".as_ptr(),
                            LvalueRef::bind(temporary!(
                                __tmp_87 = make_error_code_110(std_io_errc_stream,)
                            )),
                        );
                        __p
                    },
                    "failure",
                    [
                        ("NSt8ios_base7failureE", |__p| Box::new(__p)),
                        ("St12system_error", |__p| {
                            Box::new(base_ptr!(__p, __base) as *mut std_system_error)
                        }),
                        ("St13runtime_error", |__p| {
                            Box::new(base_ptr!(__p, __base.__base) as *mut std_runtime_error)
                        }),
                        ("St9exception", |__p| {
                            Box::new(base_ptr!(__p, __base.__base.__base) as *mut std_exception)
                        }),
                    ],
                )
            };
        }
    }
    pub unsafe fn setstate(this: LvalueRef<Self>, mut state: std__Ios_Iostate) {
        let this = this.as_ptr() as *mut std_basic_ios_char__std_char_traits_char__;
        {
            let __object = this;
            let _state: std__Ios_Iostate = {
                let _a: std__Ios_Iostate = (*this).__base.state_;
                operator_bitor_123(_a, state)
            };
            std_basic_ios_char__std_char_traits_char__::clear(LvalueRef::bind(__object), _state)
        };
    }
    pub unsafe fn good(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_basic_ios_char__std_char_traits_char__;
        return ((*this).__base.state_ as i32) == ((0 as std__Ios_Iostate) as i32);
    }
    pub unsafe fn bad(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_basic_ios_char__std_char_traits_char__;
        return (({
            let _a: std__Ios_Iostate = (*this).__base.state_;
            operator_bitand_122(_a, 1 as std__Ios_Iostate)
        }) as i32)
            != ((0 as std__Ios_Iostate) as i32);
    }
    pub unsafe fn tie_14(
        this: LvalueRef<Const<Self>>,
    ) -> *mut std_basic_ostream_char__std_char_traits_char__ {
        let this = this.as_ptr() as *const std_basic_ios_char__std_char_traits_char__;
        return (*this).tie_;
    }
    pub unsafe fn tie_15(
        this: LvalueRef<Self>,
        mut stream: *mut std_basic_ostream_char__std_char_traits_char__,
    ) -> *mut std_basic_ostream_char__std_char_traits_char__ {
        let this = this.as_ptr() as *mut std_basic_ios_char__std_char_traits_char__;
        let mut old: *mut std_basic_ostream_char__std_char_traits_char__ = (*this).tie_;
        (*this).tie_ = stream;
        return old;
    }
    pub unsafe fn rdbuf_16(
        this: LvalueRef<Const<Self>>,
    ) -> *mut std_basic_streambuf_char__std_char_traits_char__ {
        let this = this.as_ptr() as *const std_basic_ios_char__std_char_traits_char__;
        return (*this).buffer_;
    }
    pub unsafe fn fill_19(this: LvalueRef<Const<Self>>) -> libc::c_char {
        let this = this.as_ptr() as *const std_basic_ios_char__std_char_traits_char__;
        return if (*this).has_fill_ {
            (*this).fill_
        } else {
            std_basic_ios_char__std_char_traits_char__::widen(
                LvalueRef::bind(this),
                ' ' as libc::c_char,
            )
        };
    }
    pub unsafe fn widen(this: LvalueRef<Const<Self>>, mut c: libc::c_char) -> libc::c_char {
        let this = this.as_ptr() as *const std_basic_ios_char__std_char_traits_char__;
        return std_ctype_char_::widen_10(
            LvalueRef::bind(
                &raw const (*((use_facet_108(LvalueRef::bind(&(*this).__base.locale_))).as_ptr()
                    as *const std_ctype_char_)),
            ),
            c,
        );
    }
    pub unsafe fn __set_bad(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_basic_ios_char__std_char_traits_char__;
        {
            let _a: *mut std__Ios_Iostate = &mut (*this).__base.state_;
            operator_bitor_assign_124(LvalueRef::bind(_a), 1 as std__Ios_Iostate)
        };
        if (({
            let _a: std__Ios_Iostate = (*this).__base.exceptions_;
            operator_bitand_122(_a, 1 as std__Ios_Iostate)
        }) as i32)
            != ((0 as std__Ios_Iostate) as i32)
        {
            ::libcc2rs::rethrow();
        }
    }
    pub unsafe fn __set_state(this: LvalueRef<Self>, mut state: std__Ios_Iostate) {
        let this = this.as_ptr() as *mut std_basic_ios_char__std_char_traits_char__;
        {
            let _a: *mut std__Ios_Iostate = &mut (*this).__base.state_;
            operator_bitor_assign_124(LvalueRef::bind(_a), state)
        };
    }
    unsafe fn constructor_2(this: *mut Self) {
        std_ios_base::constructor_2(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std_basic_ios_char__std_char_traits_char__::__VTABLE_0,
        ));
        (&raw mut (*this).buffer_).write(std::ptr::null_mut());
        (&raw mut (*this).tie_).write(std::ptr::null_mut());
        (&raw mut (*this).fill_).write(0 as libc::c_char);
        (&raw mut (*this).has_fill_).write(false);
    }
    unsafe fn init(
        this: LvalueRef<Self>,
        mut buffer: *mut std_basic_streambuf_char__std_char_traits_char__,
    ) {
        let this = this.as_ptr() as *mut std_basic_ios_char__std_char_traits_char__;
        (*this).__base.flags_ = {
            let _a: std__Ios_Fmtflags = 4096 as std__Ios_Fmtflags;
            operator_bitor_116(_a, 2 as std__Ios_Fmtflags)
        };
        (*this).__base.precision_ = 6_isize;
        (*this).__base.width_ = 0_isize;
        (*this).__base.exceptions_ = 0 as std__Ios_Iostate;
        (*this).tie_ = std::ptr::null_mut();
        (*this).has_fill_ = false;
        (*this).buffer_ = buffer;
        (*this).__base.state_ = if !((buffer).is_null()) {
            *std::cell::LazyCell::force_mut(&mut *&raw mut goodbit_148)
        } else {
            *std::cell::LazyCell::force_mut(&mut *&raw mut badbit_145)
        };
    }
    unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_basic_ios_char__std_char_traits_char__>,
    ) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std_basic_ios_char__std_char_traits_char__;
        let other = other.as_ptr() as *mut std_basic_ios_char__std_char_traits_char__;
        std_ios_base::__swap_format(
            LvalueRef::bind(&raw mut (*this).__base),
            LvalueRef::bind(&mut (*other).__base),
        );
        swap(
            (&mut (*this).tie_).bind_lvalue(),
            (&mut (*other).tie_).bind_lvalue(),
        );
        swap(
            (&mut (*this).fill_).bind_lvalue(),
            (&mut (*other).fill_).bind_lvalue(),
        );
        swap(
            (&mut (*this).has_fill_).bind_lvalue(),
            (&mut (*other).has_fill_).bind_lvalue(),
        );
    }
}
impl Destructible for std_basic_ios_char__std_char_traits_char__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_basic_ios_char__std_char_traits_char__;
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std_basic_ios_char__std_char_traits_char__::__VTABLE_0,
        ));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_basic_ostream_char__sentry {
    stream_: *mut std_basic_ostream_char__std_char_traits_char__,
    ok_: bool,
}
impl std_basic_ostream_char__sentry {
    pub unsafe fn constructor_1(
        this: *mut Self,
        stream: LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
    ) {
        let stream = stream.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
        (&raw mut (*this).stream_).write(stream);
        (&raw mut (*this).ok_).write(false);
        if (!((std_basic_ios_char__std_char_traits_char__::tie_14(LvalueRef::bind(
            &raw const (*(*stream).__vbase_ptr),
        )))
        .is_null()))
            && (std_basic_ios_char__std_char_traits_char__::good(LvalueRef::bind(
                &raw const (*(*stream).__vbase_ptr),
            )))
        {
            std_basic_ostream_char__std_char_traits_char__::flush(LvalueRef::bind(
                &raw mut (*std_basic_ios_char__std_char_traits_char__::tie_14(LvalueRef::bind(
                    &raw const (*(*stream).__vbase_ptr),
                ))),
            ));
        }
        if std_basic_ios_char__std_char_traits_char__::good(LvalueRef::bind(
            &raw const (*(*stream).__vbase_ptr),
        )) {
            (*this).ok_ = true;
        } else if std_basic_ios_char__std_char_traits_char__::bad(LvalueRef::bind(
            &raw const (*(*stream).__vbase_ptr),
        )) {
            std_basic_ios_char__std_char_traits_char__::setstate(
                LvalueRef::bind(&raw mut (*(*stream).__vbase_ptr)),
                4 as std__Ios_Iostate,
            );
        }
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_basic_ostream_char__sentry;
        return (*this).ok_;
    }
}
impl Destructible for std_basic_ostream_char__sentry {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std_basic_ostream_char__sentry;
        if ((({
            let _a: std__Ios_Fmtflags = std_ios_base::flags_4(LvalueRef::bind(
                &raw const (*(*(*this).stream_).__vbase_ptr).__base,
            ));
            operator_bitand_115(_a, 8192 as std__Ios_Fmtflags)
        }) as i32)
            != (((0) as std__Ios_Fmtflags) as i32))
            && (!(libcc2rs::uncaught_exceptions() > 0))
            && (std_basic_ios_char__std_char_traits_char__::good(LvalueRef::bind(
                &raw const (*(*(*this).stream_).__vbase_ptr),
            )))
            && (!((std_basic_ios_char__std_char_traits_char__::rdbuf_16(LvalueRef::bind(
                &raw const (*(*(*this).stream_).__vbase_ptr),
            )))
            .is_null()))
            && ((std_basic_streambuf_char__std_char_traits_char__::pubsync(LvalueRef::bind(
                &raw mut (*std_basic_ios_char__std_char_traits_char__::rdbuf_16(LvalueRef::bind(
                    &raw const (*(*(*this).stream_).__vbase_ptr),
                ))),
            ))) == (-1_i32))
        {
            std_basic_ios_char__std_char_traits_char__::__set_state(
                LvalueRef::bind(&raw mut (*(*(*this).stream_).__vbase_ptr)),
                1 as std__Ios_Iostate,
            );
        }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_basic_ostream_char__std_char_traits_char__ {
    pub __vbase_ptr: *mut std_basic_ios_char__std_char_traits_char__,
    pub __vbase: VirtualBase<std_basic_ios_char__std_char_traits_char__>,
}
impl std_basic_ostream_char__std_char_traits_char__ {
    const __VTABLE_0: std_ios_base_VTable = std_ios_base_VTable {
        __type: TypeInfo::of::<std_basic_ostream_char__std_char_traits_char__>(c"So"),
        __cast: |__this, __type| unsafe {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner(
                (derived_ptr!(__this, std_basic_ios_char__std_char_traits_char__, __base)
                    as *mut std_basic_ios_char__std_char_traits_char__) as *mut _,
            ) as *mut std_basic_ostream_char__std_char_traits_char__;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_basic_ostream_char__std_char_traits_char__>()
            {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_basic_ios_char__std_char_traits_char__>() {
                return (virtual_base_ptr!(__p, __vbase_ptr)
                    as *mut std_basic_ios_char__std_char_traits_char__)
                    .cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner(
                (derived_ptr!(__this, std_basic_ios_char__std_char_traits_char__, __base)
                    as *mut std_basic_ios_char__std_char_traits_char__) as *mut _,
            ) as *mut std_basic_ostream_char__std_char_traits_char__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner(
                (derived_ptr!(__this, std_basic_ios_char__std_char_traits_char__, __base)
                    as *mut std_basic_ios_char__std_char_traits_char__) as *mut _,
            ) as *mut std_basic_ostream_char__std_char_traits_char__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl std_basic_ostream_char__std_char_traits_char__ {
    unsafe fn delete_virtual(__p: *mut std_basic_ostream_char__std_char_traits_char__) {
        let __p = base_ptr!(virtual_base_ptr!(__p, __vbase_ptr), __base) as *mut std_ios_base;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_basic_ostream_char__std_char_traits_char__ {
    unsafe fn destroy_virtual(this: LvalueRef<std_basic_ostream_char__std_char_traits_char__>) {
        let __p = this.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
        let __p = base_ptr!(virtual_base_ptr!(__p, __vbase_ptr), __base) as *mut std_ios_base;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_basic_ostream_char__std_char_traits_char__ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut buffer: *mut std_basic_streambuf_char__std_char_traits_char__,
    ) {
        Self::constructor_1_base(this, true, buffer)
    }
    pub unsafe fn constructor_1_base(
        this: *mut Self,
        __complete: bool,
        mut buffer: *mut std_basic_streambuf_char__std_char_traits_char__,
    ) {
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            std_basic_ios_char__std_char_traits_char__::constructor_2((*this).__vbase_ptr);
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
            }
        });
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__base.__vptr).write(VPtr::new(
            &std_basic_ostream_char__std_char_traits_char__::__VTABLE_0,
        ));
        std_basic_ios_char__std_char_traits_char__::init(
            LvalueRef::bind(&raw mut (*(*this).__vbase_ptr)),
            buffer,
        );
    }
    pub unsafe fn operator_shl_6(
        this: LvalueRef<Self>,
        mut value: bool,
    ) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
        let this = this.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
        return LvalueRef::bind(
            (std_basic_ostream_char__std_char_traits_char__::__insert_37__Bool(
                LvalueRef::bind(this),
                value,
            ))
            .as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__,
        );
    }
    pub unsafe fn operator_shl_9(
        this: LvalueRef<Self>,
        mut value: i32,
    ) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
        let this = this.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
        return LvalueRef::bind(
            if std_basic_ostream_char__std_char_traits_char__::__is_decimal(LvalueRef::bind(
                (this).cast_const(),
            )) {
                (std_basic_ostream_char__std_char_traits_char__::__insert_37_long(
                    LvalueRef::bind(this),
                    value as i64,
                ))
                .as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__
            } else {
                (std_basic_ostream_char__std_char_traits_char__::__insert_37_long(
                    LvalueRef::bind(this),
                    (value as u32) as i64,
                ))
                .as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__
            },
        );
    }
    pub unsafe fn operator_shl_11(
        this: LvalueRef<Self>,
        mut value: i64,
    ) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
        let this = this.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
        return LvalueRef::bind(
            (std_basic_ostream_char__std_char_traits_char__::__insert_37_long(
                LvalueRef::bind(this),
                value,
            ))
            .as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__,
        );
    }
    pub unsafe fn operator_shl_12(
        this: LvalueRef<Self>,
        mut value: u64,
    ) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
        let this = this.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
        return LvalueRef::bind(
            (std_basic_ostream_char__std_char_traits_char__::__insert_37_unsigned_long(
                LvalueRef::bind(this),
                value,
            ))
            .as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__,
        );
    }
    pub unsafe fn flush(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
        let this = this.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
        if !((std_basic_ios_char__std_char_traits_char__::rdbuf_16(LvalueRef::bind(
            &raw const (*(*this).__vbase_ptr),
        )))
        .is_null())
        {
            object!(
                ok,
                std_basic_ostream_char__sentry::constructor_1(LvalueRef::bind(&mut (*this)))
            );
            if std_basic_ostream_char__sentry::to_bool(LvalueRef::bind(&raw const ok)) {
                let mut state: std__Ios_Iostate = 0 as std__Ios_Iostate;
                match ::libcc2rs::catch::<()>(&["..."], || unsafe {
                    if (std_basic_streambuf_char__std_char_traits_char__::pubsync(LvalueRef::bind(
                        &raw mut (*std_basic_ios_char__std_char_traits_char__::rdbuf_16(
                            LvalueRef::bind(&raw const (*(*this).__vbase_ptr)),
                        )),
                    ))) == (-1_i32)
                    {
                        state = 1 as std__Ios_Iostate;
                    };
                    ::libcc2rs::Flow::Next
                }) {
                    Ok(::libcc2rs::Flow::Next) => {}
                    Err(__caught) => {
                        std_basic_ios_char__std_char_traits_char__::__set_bad(LvalueRef::bind(
                            &raw mut (*(*this).__vbase_ptr),
                        ));
                    }
                    _ => unreachable!(),
                };
                if (state as i32) != ((0 as std__Ios_Iostate) as i32) {
                    std_basic_ios_char__std_char_traits_char__::setstate(
                        LvalueRef::bind(&raw mut (*(*this).__vbase_ptr)),
                        state,
                    );
                }
            }
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn __put_text(
        this: LvalueRef<Self>,
        mut chars: *const libc::c_char,
        mut n: isize,
    ) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
        let this = this.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
        object!(
            ok,
            std_basic_ostream_char__sentry::constructor_1(LvalueRef::bind(&mut (*this)))
        );
        if std_basic_ostream_char__sentry::to_bool(LvalueRef::bind(&raw const ok)) {
            let mut good: bool = true;
            match ::libcc2rs::catch::<()>(&["..."], || unsafe {
                let mut padding: isize = if (std_ios_base::width_11(LvalueRef::bind(
                    &raw const (*(*this).__vbase_ptr).__base,
                ))) > (n)
                {
                    (std_ios_base::width_11(LvalueRef::bind(
                        &raw const (*(*this).__vbase_ptr).__base,
                    ))) - (n)
                } else {
                    0_isize
                };
                let mut left: bool = (({
                    let _a: std__Ios_Fmtflags = std_ios_base::flags_4(LvalueRef::bind(
                        &raw const (*(*this).__vbase_ptr).__base,
                    ));
                    operator_bitand_115(_a, 176 as std__Ios_Fmtflags)
                }) as i32)
                    == ((32 as std__Ios_Fmtflags) as i32);
                good = ((left)
                    || (std_basic_ostream_char__std_char_traits_char__::__pad(
                        LvalueRef::bind(this),
                        padding,
                    )))
                    && ((std_basic_streambuf_char__std_char_traits_char__::sputn(
                        LvalueRef::bind(
                            &raw mut (*std_basic_ios_char__std_char_traits_char__::rdbuf_16(
                                LvalueRef::bind(&raw const (*(*this).__vbase_ptr)),
                            )),
                        ),
                        chars,
                        n,
                    )) == (n))
                    && ((!(left))
                        || (std_basic_ostream_char__std_char_traits_char__::__pad(
                            LvalueRef::bind(this),
                            padding,
                        )));
                std_ios_base::width_12(
                    LvalueRef::bind(&raw mut (*(*this).__vbase_ptr).__base),
                    0_isize,
                );
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    std_basic_ios_char__std_char_traits_char__::__set_bad(LvalueRef::bind(
                        &raw mut (*(*this).__vbase_ptr),
                    ));
                }
                _ => unreachable!(),
            };
            if !(good) {
                std_basic_ios_char__std_char_traits_char__::setstate(
                    LvalueRef::bind(&raw mut (*(*this).__vbase_ptr)),
                    1 as std__Ios_Iostate,
                );
            }
        }
        return LvalueRef::bind(&mut (*this));
    }
    unsafe fn constructor_2(this: *mut Self) {
        Self::constructor_2_base(this, true)
    }
    unsafe fn constructor_2_base(this: *mut Self, __complete: bool) {
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            std_basic_ios_char__std_char_traits_char__::constructor_2((*this).__vbase_ptr);
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
            }
        });
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__base.__vptr).write(VPtr::new(
            &std_basic_ostream_char__std_char_traits_char__::__VTABLE_0,
        ));
        std_basic_ios_char__std_char_traits_char__::init(
            LvalueRef::bind(&raw mut (*(*this).__vbase_ptr)),
            std::ptr::null_mut(),
        );
    }
    unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
    ) {
        let this = this.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
        let other = other.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
        std_basic_ios_char__std_char_traits_char__::swap(
            LvalueRef::bind(&raw mut (*(*this).__vbase_ptr)),
            LvalueRef::bind((*other).__vbase_ptr),
        );
    }
    unsafe fn __is_decimal(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_basic_ostream_char__std_char_traits_char__;
        let mut base: std__Ios_Fmtflags = {
            let _a: std__Ios_Fmtflags =
                std_ios_base::flags_4(LvalueRef::bind(&raw const (*(*this).__vbase_ptr).__base));
            operator_bitand_115(_a, 74 as std__Ios_Fmtflags)
        };
        return ((base as i32) != ((64 as std__Ios_Fmtflags) as i32))
            && ((base as i32) != ((8 as std__Ios_Fmtflags) as i32));
    }
    unsafe fn __pad(this: LvalueRef<Self>, mut n: isize) -> bool {
        let this = this.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
        let mut fill: libc::c_char = std_basic_ios_char__std_char_traits_char__::fill_19(
            LvalueRef::bind(&raw const (*(*this).__vbase_ptr)),
        );
        'loop_: while (n) > (0_isize) {
            'for_body: {
                if {
                    temporary!(__tmp_88: i32 = ZeroInitialization::zero_init());
                    temporary!(__tmp_89: i32 = ZeroInitialization::zero_init());
                    {
                        temporary!(__tmp_88 = std_basic_streambuf_char__std_char_traits_char__::sputc ( LvalueRef::bind(&raw mut ( * std_basic_ios_char__std_char_traits_char__::rdbuf_16 ( LvalueRef::bind(&raw const ( * ( * this ) . __vbase_ptr ) ) , ) ) ) , fill , ) );
                        temporary!(__tmp_89 = char_traits_eof_161() as i32);
                        char_traits_eq_int_type_162(
                            LvalueRef::bind(&mut __tmp_88),
                            LvalueRef::bind(&mut __tmp_89),
                        )
                    }
                } {
                    return false;
                }
            }
            n.prefix_dec();
        }
        return true;
    }
    unsafe fn __insert_37_long(
        this: LvalueRef<Self>,
        mut value: i64,
    ) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
        let this = this.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
        object!(
            ok,
            std_basic_ostream_char__sentry::constructor_1(LvalueRef::bind(&mut (*this)))
        );
        if std_basic_ostream_char__sentry::to_bool(LvalueRef::bind(&raw const ok)) {
            let mut state: std__Ios_Iostate = 0 as std__Ios_Iostate;
            match ::libcc2rs::catch::<()>(&["..."], || unsafe {
                object!(
                    out,
                    std_ostreambuf_iterator_char__std_char_traits_char__::constructor_2(
                        LvalueRef::bind(&mut (*this))
                    )
                );
                if {
                    temporary!(__tmp_90: std_ostreambuf_iterator_char__std_char_traits_char__ = ZeroInitialization::zero_init());
                    std_ostreambuf_iterator_char__std_char_traits_char__::failed(LvalueRef::bind(
                        &(*(temporary!(
                            __tmp_90 = {
                                let __object = &raw const ( * ((use_facet_106 ( LvalueRef ::bind (  (std_ios_base::_M_getloc ( LvalueRef::bind(&raw const ( * ( * this ) . __vbase_ptr ) . __base ) , ) ).as_ptr() as *const std_locale   ) , ) ).as_ptr() as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___ ) ) ;
                                let _stream: *mut std_ios_base = &mut (*(*this).__vbase_ptr).__base;
                                let _fill: libc::c_char =
                                    std_basic_ios_char__std_char_traits_char__::fill_19(
                                        LvalueRef::bind(&raw const (*(*this).__vbase_ptr)),
                                    );
                                std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::put_3 ( LvalueRef::bind(__object) , out , LvalueRef ::bind ( _stream ) , _fill , value , )
                            }
                        ))),
                    ))
                } {
                    state = 1 as std__Ios_Iostate;
                };
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    std_basic_ios_char__std_char_traits_char__::__set_bad(LvalueRef::bind(
                        &raw mut (*(*this).__vbase_ptr),
                    ));
                }
                _ => unreachable!(),
            };
            if (state as i32) != ((0 as std__Ios_Iostate) as i32) {
                std_basic_ios_char__std_char_traits_char__::setstate(
                    LvalueRef::bind(&raw mut (*(*this).__vbase_ptr)),
                    state,
                );
            }
        }
        return LvalueRef::bind(&mut (*this));
    }
    unsafe fn __insert_37__Bool(
        this: LvalueRef<Self>,
        mut value: bool,
    ) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
        let this = this.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
        object!(
            ok,
            std_basic_ostream_char__sentry::constructor_1(LvalueRef::bind(&mut (*this)))
        );
        if std_basic_ostream_char__sentry::to_bool(LvalueRef::bind(&raw const ok)) {
            let mut state: std__Ios_Iostate = 0 as std__Ios_Iostate;
            match ::libcc2rs::catch::<()>(&["..."], || unsafe {
                object!(
                    out,
                    std_ostreambuf_iterator_char__std_char_traits_char__::constructor_2(
                        LvalueRef::bind(&mut (*this))
                    )
                );
                if {
                    temporary!(__tmp_91: std_ostreambuf_iterator_char__std_char_traits_char__ = ZeroInitialization::zero_init());
                    std_ostreambuf_iterator_char__std_char_traits_char__::failed(LvalueRef::bind(
                        &(*(temporary!(
                            __tmp_91 = {
                                let __object = &raw const ( * ((use_facet_106 ( LvalueRef ::bind (  (std_ios_base::_M_getloc ( LvalueRef::bind(&raw const ( * ( * this ) . __vbase_ptr ) . __base ) , ) ).as_ptr() as *const std_locale   ) , ) ).as_ptr() as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___ ) ) ;
                                let _stream: *mut std_ios_base = &mut (*(*this).__vbase_ptr).__base;
                                let _fill: libc::c_char =
                                    std_basic_ios_char__std_char_traits_char__::fill_19(
                                        LvalueRef::bind(&raw const (*(*this).__vbase_ptr)),
                                    );
                                std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::put_2 ( LvalueRef::bind(__object) , out , LvalueRef ::bind ( _stream ) , _fill , value , )
                            }
                        ))),
                    ))
                } {
                    state = 1 as std__Ios_Iostate;
                };
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    std_basic_ios_char__std_char_traits_char__::__set_bad(LvalueRef::bind(
                        &raw mut (*(*this).__vbase_ptr),
                    ));
                }
                _ => unreachable!(),
            };
            if (state as i32) != ((0 as std__Ios_Iostate) as i32) {
                std_basic_ios_char__std_char_traits_char__::setstate(
                    LvalueRef::bind(&raw mut (*(*this).__vbase_ptr)),
                    state,
                );
            }
        }
        return LvalueRef::bind(&mut (*this));
    }
    unsafe fn __insert_37_unsigned_long(
        this: LvalueRef<Self>,
        mut value: u64,
    ) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
        let this = this.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
        object!(
            ok,
            std_basic_ostream_char__sentry::constructor_1(LvalueRef::bind(&mut (*this)))
        );
        if std_basic_ostream_char__sentry::to_bool(LvalueRef::bind(&raw const ok)) {
            let mut state: std__Ios_Iostate = 0 as std__Ios_Iostate;
            match ::libcc2rs::catch::<()>(&["..."], || unsafe {
                object!(
                    out,
                    std_ostreambuf_iterator_char__std_char_traits_char__::constructor_2(
                        LvalueRef::bind(&mut (*this))
                    )
                );
                if {
                    temporary!(__tmp_92: std_ostreambuf_iterator_char__std_char_traits_char__ = ZeroInitialization::zero_init());
                    std_ostreambuf_iterator_char__std_char_traits_char__::failed(LvalueRef::bind(
                        &(*(temporary!(
                            __tmp_92 = {
                                let __object = &raw const ( * ((use_facet_106 ( LvalueRef ::bind (  (std_ios_base::_M_getloc ( LvalueRef::bind(&raw const ( * ( * this ) . __vbase_ptr ) . __base ) , ) ).as_ptr() as *const std_locale   ) , ) ).as_ptr() as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___ ) ) ;
                                let _stream: *mut std_ios_base = &mut (*(*this).__vbase_ptr).__base;
                                let _fill: libc::c_char =
                                    std_basic_ios_char__std_char_traits_char__::fill_19(
                                        LvalueRef::bind(&raw const (*(*this).__vbase_ptr)),
                                    );
                                std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::put_5 ( LvalueRef::bind(__object) , out , LvalueRef ::bind ( _stream ) , _fill , value , )
                            }
                        ))),
                    ))
                } {
                    state = 1 as std__Ios_Iostate;
                };
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    std_basic_ios_char__std_char_traits_char__::__set_bad(LvalueRef::bind(
                        &raw mut (*(*this).__vbase_ptr),
                    ));
                }
                _ => unreachable!(),
            };
            if (state as i32) != ((0 as std__Ios_Iostate) as i32) {
                std_basic_ios_char__std_char_traits_char__::setstate(
                    LvalueRef::bind(&raw mut (*(*this).__vbase_ptr)),
                    state,
                );
            }
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl Destructible for std_basic_ostream_char__std_char_traits_char__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__base.__vptr).write(VPtr::new(
            &std_basic_ostream_char__std_char_traits_char__::__VTABLE_0,
        ));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
impl MoveAssignable for std_basic_ostream_char__std_char_traits_char__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_basic_ostream_char__std_char_traits_char__>,
    ) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
        let this = this.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
        let other = other.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
        std_basic_ostream_char__std_char_traits_char__::swap(
            LvalueRef::bind(this),
            LvalueRef::bind(other),
        );
        return LvalueRef::bind(&mut (*this));
    }
}
pub unsafe fn operator_shl_191(
    out: LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
    mut c: libc::c_char,
) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
    let out = out.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
    return LvalueRef::bind(
        (std_basic_ostream_char__std_char_traits_char__::__put_text(
            LvalueRef::bind(&raw mut (*out)),
            (&raw mut c as *mut libc::c_char).cast_const(),
            1_isize,
        ))
        .as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__,
    );
}
pub unsafe fn operator_shl_192(
    out: LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
    mut text: *const libc::c_char,
) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
    let out = out.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
    if (text).is_null() {
        std_basic_ios_char__std_char_traits_char__::setstate(
            LvalueRef::bind(&raw mut (*(*out).__vbase_ptr)),
            1 as std__Ios_Iostate,
        );
        return LvalueRef::bind(out);
    }
    return LvalueRef::bind(
        ({
            let __object = &raw mut (*out);
            let _chars: *const libc::c_char = text;
            let _n: isize = (char_traits_length_193(text) as usize) as isize;
            std_basic_ostream_char__std_char_traits_char__::__put_text(
                LvalueRef::bind(__object),
                _chars,
                _n,
            )
        })
        .as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__,
    );
}
pub unsafe fn operator_shl_194(
    out: LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
    text: LvalueRef<Const<Vec<libc::c_char>>>,
) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
    let out = out.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
    let text = text.as_ptr() as *const Vec<libc::c_char>;
    return LvalueRef::bind(
        ({
            let _chars: *const libc::c_char = (*text).as_ptr();
            let _n: isize = ((*text).len() - 1) as isize;
            std_basic_ostream_char__std_char_traits_char__::__put_text(
                LvalueRef::bind(&raw mut (*out)),
                _chars,
                _n,
            )
        })
        .as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__,
    );
}
#[repr(C)]
#[derive(TypeTraits, Copy, Clone, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_basic_istream_char__sentry {
    ok_: bool,
}
impl std_basic_istream_char__sentry {
    pub unsafe fn constructor_1(
        this: *mut Self,
        stream: LvalueRef<std_basic_istream_char__std_char_traits_char__>,
        mut keep_spaces: bool,
    ) {
        let stream = stream.as_ptr() as *mut std_basic_istream_char__std_char_traits_char__;
        (&raw mut (*this).ok_).write(false);
        let mut state: std__Ios_Iostate = 0 as std__Ios_Iostate;
        if std_basic_ios_char__std_char_traits_char__::good(LvalueRef::bind(
            &raw const (*(*stream).__vbase_ptr),
        )) {
            match ::libcc2rs::catch::<()>(&["..."], || unsafe {
                if !((std_basic_ios_char__std_char_traits_char__::tie_14(LvalueRef::bind(
                    &raw const (*(*stream).__vbase_ptr),
                )))
                .is_null())
                {
                    std_basic_ostream_char__std_char_traits_char__::flush(LvalueRef::bind(
                        &raw mut (*std_basic_ios_char__std_char_traits_char__::tie_14(
                            LvalueRef::bind(&raw const (*(*stream).__vbase_ptr)),
                        )),
                    ));
                }
                if (!(keep_spaces))
                    && ((({
                        let _a: std__Ios_Fmtflags = std_ios_base::flags_4(LvalueRef::bind(
                            &raw const (*(*stream).__vbase_ptr).__base,
                        ));
                        operator_bitand_115(_a, 4096 as std__Ios_Fmtflags)
                    }) as i32)
                        != (((0) as std__Ios_Fmtflags) as i32))
                {
                    state = std_basic_istream_char__std_char_traits_char__::__skip_spaces(
                        LvalueRef::bind(&raw mut (*stream)),
                    );
                };
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    std_basic_ios_char__std_char_traits_char__::__set_bad(LvalueRef::bind(
                        &raw mut (*(*stream).__vbase_ptr),
                    ));
                }
                _ => unreachable!(),
            };
        }
        if (std_basic_ios_char__std_char_traits_char__::good(LvalueRef::bind(
            &raw const (*(*stream).__vbase_ptr),
        ))) && ((state as i32) == ((0 as std__Ios_Iostate) as i32))
        {
            (*this).ok_ = true;
        } else {
            std_basic_ios_char__std_char_traits_char__::setstate(
                LvalueRef::bind(&raw mut (*(*stream).__vbase_ptr)),
                {
                    let _a: std__Ios_Iostate = state;
                    operator_bitor_123(_a, 4 as std__Ios_Iostate)
                },
            );
        }
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_basic_istream_char__sentry;
        return (*this).ok_;
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_basic_istream_char__std_char_traits_char__ {
    pub __vbase_ptr: *mut std_basic_ios_char__std_char_traits_char__,
    pub __vbase: VirtualBase<std_basic_ios_char__std_char_traits_char__>,
    count_: isize,
}
impl std_basic_istream_char__std_char_traits_char__ {
    const __VTABLE_0: std_ios_base_VTable = std_ios_base_VTable {
        __type: TypeInfo::of::<std_basic_istream_char__std_char_traits_char__>(c"Si"),
        __cast: |__this, __type| unsafe {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner(
                (derived_ptr!(__this, std_basic_ios_char__std_char_traits_char__, __base)
                    as *mut std_basic_ios_char__std_char_traits_char__) as *mut _,
            ) as *mut std_basic_istream_char__std_char_traits_char__;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_basic_istream_char__std_char_traits_char__>()
            {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_basic_ios_char__std_char_traits_char__>() {
                return (virtual_base_ptr!(__p, __vbase_ptr)
                    as *mut std_basic_ios_char__std_char_traits_char__)
                    .cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner(
                (derived_ptr!(__this, std_basic_ios_char__std_char_traits_char__, __base)
                    as *mut std_basic_ios_char__std_char_traits_char__) as *mut _,
            ) as *mut std_basic_istream_char__std_char_traits_char__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner(
                (derived_ptr!(__this, std_basic_ios_char__std_char_traits_char__, __base)
                    as *mut std_basic_ios_char__std_char_traits_char__) as *mut _,
            ) as *mut std_basic_istream_char__std_char_traits_char__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl std_basic_istream_char__std_char_traits_char__ {
    unsafe fn delete_virtual(__p: *mut std_basic_istream_char__std_char_traits_char__) {
        let __p = base_ptr!(virtual_base_ptr!(__p, __vbase_ptr), __base) as *mut std_ios_base;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_basic_istream_char__std_char_traits_char__ {
    unsafe fn destroy_virtual(this: LvalueRef<std_basic_istream_char__std_char_traits_char__>) {
        let __p = this.as_ptr() as *mut std_basic_istream_char__std_char_traits_char__;
        let __p = base_ptr!(virtual_base_ptr!(__p, __vbase_ptr), __base) as *mut std_ios_base;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_basic_istream_char__std_char_traits_char__ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut buffer: *mut std_basic_streambuf_char__std_char_traits_char__,
    ) {
        Self::constructor_1_base(this, true, buffer)
    }
    pub unsafe fn constructor_1_base(
        this: *mut Self,
        __complete: bool,
        mut buffer: *mut std_basic_streambuf_char__std_char_traits_char__,
    ) {
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            std_basic_ios_char__std_char_traits_char__::constructor_2((*this).__vbase_ptr);
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
            }
        });
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__base.__vptr).write(VPtr::new(
            &std_basic_istream_char__std_char_traits_char__::__VTABLE_0,
        ));
        (&raw mut (*this).count_).write(0_isize);
        std_basic_ios_char__std_char_traits_char__::init(
            LvalueRef::bind(&raw mut (*(*this).__vbase_ptr)),
            buffer,
        );
    }
    pub unsafe fn peek(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut std_basic_istream_char__std_char_traits_char__;
        let mut c: i32 = char_traits_eof_161() as i32;
        (*this).count_ = 0_isize;
        object!(
            ok,
            std_basic_istream_char__sentry::constructor_1(LvalueRef::bind(&mut (*this)), true)
        );
        if std_basic_istream_char__sentry::to_bool(LvalueRef::bind(&raw const ok)) {
            let mut state: std__Ios_Iostate = 0 as std__Ios_Iostate;
            match ::libcc2rs::catch::<()>(&["..."], || unsafe {
                c = std_basic_streambuf_char__std_char_traits_char__::sgetc(LvalueRef::bind(
                    &raw mut (*std_basic_ios_char__std_char_traits_char__::rdbuf_16(
                        LvalueRef::bind(&raw const (*(*this).__vbase_ptr)),
                    )),
                ));
                if std_basic_istream_char__std_char_traits_char__::__is_end(c) {
                    state = 2 as std__Ios_Iostate;
                };
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    std_basic_ios_char__std_char_traits_char__::__set_bad(LvalueRef::bind(
                        &raw mut (*(*this).__vbase_ptr),
                    ));
                }
                _ => unreachable!(),
            };
            if (state as i32) != ((0 as std__Ios_Iostate) as i32) {
                std_basic_ios_char__std_char_traits_char__::setstate(
                    LvalueRef::bind(&raw mut (*(*this).__vbase_ptr)),
                    state,
                );
            }
        }
        return c;
    }
    pub unsafe fn __is_end(mut c: i32) -> bool {
        return {
            temporary!(__tmp_93: i32 = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_93 = char_traits_eof_161() as i32);
                char_traits_eq_int_type_162(LvalueRef::bind(&c), LvalueRef::bind(&mut __tmp_93))
            }
        };
    }
    pub unsafe fn __skip_spaces(this: LvalueRef<Self>) -> std__Ios_Iostate {
        let this = this.as_ptr() as *mut std_basic_istream_char__std_char_traits_char__;
        let kinds: *const std_ctype_char_ = (use_facet_108(LvalueRef::bind(
            (std_ios_base::_M_getloc(LvalueRef::bind(&raw const (*(*this).__vbase_ptr).__base)))
                .as_ptr() as *const std_locale,
        )))
        .as_ptr() as *const std_ctype_char_;
        let mut c: i32 = std_basic_streambuf_char__std_char_traits_char__::sgetc(LvalueRef::bind(
            &raw mut (*std_basic_ios_char__std_char_traits_char__::rdbuf_16(LvalueRef::bind(
                &raw const (*(*this).__vbase_ptr),
            ))),
        ));
        'loop_: while (!(std_basic_istream_char__std_char_traits_char__::__is_end(c)))
            && (std_ctype_char_::is_2(
                LvalueRef::bind(&raw const (*kinds)),
                8192 as u16,
                char_traits_to_char_type_165(LvalueRef::bind(&c)) as libc::c_char,
            ))
        {
            c = std_basic_streambuf_char__std_char_traits_char__::snextc(LvalueRef::bind(
                &raw mut (*std_basic_ios_char__std_char_traits_char__::rdbuf_16(LvalueRef::bind(
                    &raw const (*(*this).__vbase_ptr),
                ))),
            ));
        }
        return if std_basic_istream_char__std_char_traits_char__::__is_end(c) {
            *std::cell::LazyCell::force_mut(&mut *&raw mut eofbit_146)
        } else {
            *std::cell::LazyCell::force_mut(&mut *&raw mut goodbit_148)
        };
    }
    unsafe fn constructor_2(this: *mut Self) {
        Self::constructor_2_base(this, true)
    }
    unsafe fn constructor_2_base(this: *mut Self, __complete: bool) {
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            std_basic_ios_char__std_char_traits_char__::constructor_2((*this).__vbase_ptr);
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
            }
        });
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__base.__vptr).write(VPtr::new(
            &std_basic_istream_char__std_char_traits_char__::__VTABLE_0,
        ));
        (&raw mut (*this).count_).write(0_isize);
        std_basic_ios_char__std_char_traits_char__::init(
            LvalueRef::bind(&raw mut (*(*this).__vbase_ptr)),
            std::ptr::null_mut(),
        );
    }
    unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_basic_istream_char__std_char_traits_char__>,
    ) {
        let this = this.as_ptr() as *mut std_basic_istream_char__std_char_traits_char__;
        let other = other.as_ptr() as *mut std_basic_istream_char__std_char_traits_char__;
        std_basic_ios_char__std_char_traits_char__::swap(
            LvalueRef::bind(&raw mut (*(*this).__vbase_ptr)),
            LvalueRef::bind((*other).__vbase_ptr),
        );
        swap(
            ((&mut (*this).count_ as *mut isize).cast::<i64>()).bind_lvalue(),
            ((&mut (*other).count_ as *mut isize).cast::<i64>()).bind_lvalue(),
        );
    }
}
impl Destructible for std_basic_istream_char__std_char_traits_char__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_basic_istream_char__std_char_traits_char__;
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__base.__vptr).write(VPtr::new(
            &std_basic_istream_char__std_char_traits_char__::__VTABLE_0,
        ));
        (*this).count_ = 0_isize;
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
impl MoveAssignable for std_basic_istream_char__std_char_traits_char__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_basic_istream_char__std_char_traits_char__>,
    ) -> LvalueRef<std_basic_istream_char__std_char_traits_char__> {
        let this = this.as_ptr() as *mut std_basic_istream_char__std_char_traits_char__;
        let other = other.as_ptr() as *mut std_basic_istream_char__std_char_traits_char__;
        std_basic_istream_char__std_char_traits_char__::swap(
            LvalueRef::bind(this),
            LvalueRef::bind(other),
        );
        return LvalueRef::bind(&mut (*this));
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_basic_iostream_char__std_char_traits_char__ {
    pub __vbase_ptr: *mut std_basic_ios_char__std_char_traits_char__,
    pub __vbase: VirtualBase<std_basic_ios_char__std_char_traits_char__>,
    pub __base: std_basic_istream_char__std_char_traits_char__,
    pub __base_1: std_basic_ostream_char__std_char_traits_char__,
}
impl std_basic_iostream_char__std_char_traits_char__ {
    const __VTABLE_0: std_ios_base_VTable = std_ios_base_VTable {
        __type: TypeInfo::of::<std_basic_iostream_char__std_char_traits_char__>(c"Sd"),
        __cast: |__this, __type| unsafe {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner(
                (derived_ptr!(__this, std_basic_ios_char__std_char_traits_char__, __base)
                    as *mut std_basic_ios_char__std_char_traits_char__) as *mut _,
            ) as *mut std_basic_iostream_char__std_char_traits_char__;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_basic_iostream_char__std_char_traits_char__>()
            {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_basic_istream_char__std_char_traits_char__>()
            {
                return (base_ptr!(__p, __base)
                    as *mut std_basic_istream_char__std_char_traits_char__)
                    .cast();
            }
            if __type == ::std::any::TypeId::of::<std_basic_ios_char__std_char_traits_char__>() {
                return (virtual_base_ptr!(__p, __vbase_ptr)
                    as *mut std_basic_ios_char__std_char_traits_char__)
                    .cast();
            }
            if __type == ::std::any::TypeId::of::<std_basic_ostream_char__std_char_traits_char__>()
            {
                return (base_ptr!(__p, __base_1)
                    as *mut std_basic_ostream_char__std_char_traits_char__)
                    .cast();
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_istream_char__std_char_traits_char__,
                    std_basic_iostream_char__std_char_traits_char__,
                )>()
            {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_istream_char__std_char_traits_char__,
                    std_basic_ostream_char__std_char_traits_char__,
                )>()
            {
                return (base_ptr!(__p, __base_1)
                    as *mut std_basic_ostream_char__std_char_traits_char__)
                    .cast();
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_ostream_char__std_char_traits_char__,
                    std_basic_iostream_char__std_char_traits_char__,
                )>()
            {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_ostream_char__std_char_traits_char__,
                    std_basic_istream_char__std_char_traits_char__,
                )>()
            {
                return (base_ptr!(__p, __base)
                    as *mut std_basic_istream_char__std_char_traits_char__)
                    .cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner(
                (derived_ptr!(__this, std_basic_ios_char__std_char_traits_char__, __base)
                    as *mut std_basic_ios_char__std_char_traits_char__) as *mut _,
            ) as *mut std_basic_iostream_char__std_char_traits_char__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner(
                (derived_ptr!(__this, std_basic_ios_char__std_char_traits_char__, __base)
                    as *mut std_basic_ios_char__std_char_traits_char__) as *mut _,
            ) as *mut std_basic_iostream_char__std_char_traits_char__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl std_basic_iostream_char__std_char_traits_char__ {
    unsafe fn delete_virtual(__p: *mut std_basic_iostream_char__std_char_traits_char__) {
        let __p = base_ptr!(virtual_base_ptr!(__p, __vbase_ptr), __base) as *mut std_ios_base;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_basic_iostream_char__std_char_traits_char__ {
    unsafe fn destroy_virtual(this: LvalueRef<std_basic_iostream_char__std_char_traits_char__>) {
        let __p = this.as_ptr() as *mut std_basic_iostream_char__std_char_traits_char__;
        let __p = base_ptr!(virtual_base_ptr!(__p, __vbase_ptr), __base) as *mut std_ios_base;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_basic_iostream_char__std_char_traits_char__ {
    unsafe fn constructor_2(this: *mut Self) {
        Self::constructor_2_base(this, true)
    }
    unsafe fn constructor_2_base(this: *mut Self, __complete: bool) {
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            std_basic_ios_char__std_char_traits_char__::constructor_2((*this).__vbase_ptr);
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
            }
        });
        (&raw mut (*(&raw mut (*this).__base)).__vbase_ptr).write((*this).__vbase_ptr);
        std_basic_istream_char__std_char_traits_char__::constructor_2_base(
            &raw mut (*this).__base,
            false,
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*(&raw mut (*this).__base_1)).__vbase_ptr).write((*this).__vbase_ptr);
        std_basic_ostream_char__std_char_traits_char__::constructor_2_base(
            &raw mut (*this).__base_1,
            false,
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base_1));
            }
        });
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__base.__vptr).write(VPtr::new(
            &std_basic_iostream_char__std_char_traits_char__::__VTABLE_0,
        ));
    }
}
impl Destructible for std_basic_iostream_char__std_char_traits_char__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_basic_iostream_char__std_char_traits_char__;
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__base.__vptr).write(VPtr::new(
            &std_basic_iostream_char__std_char_traits_char__::__VTABLE_0,
        ));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base_1));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
impl std_bitset_4_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        str: LvalueRef<Const<Vec<libc::c_char>>>,
        mut pos: usize,
        mut n: usize,
        mut zero: libc::c_char,
        mut one: libc::c_char,
    ) {
        let str = str.as_ptr() as *const Vec<libc::c_char>;
        (&raw mut (*this).words_).write([0_u64]);
        if (pos) > ((*str).len() - 1) {
            throwing___throw_out_of_range_195(
                c"bitset::bitset: __position > this->size()".as_ptr(),
            );
        }
        let mut rest: usize = ((*str).len() - 1).wrapping_sub(pos);
        std_bitset_4_::__set_39_char_struct_std_char_traits_char_(
            LvalueRef::bind(this),
            (*str).as_ptr().offset((pos) as isize),
            if (n) < (rest) { n } else { rest },
            zero,
            one,
        );
    }
}
static mut kWords_196: std::cell::LazyCell<usize> = std::cell::LazyCell::new(|| unsafe {
    (if (4_u64) == (0_u64) {
        1_u64
    } else {
        (((4_u64 as u64).wrapping_add(63_u64)) as u64).wrapping_div(64_u64)
    } as usize)
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible, MoveAssignable)]
pub struct std_bitset_4__reference {
    set_: *mut std_bitset_4_,
    pos_: usize,
}
impl std_bitset_4__reference {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_bitset_4_ {
    words_: [u64; 1],
}
impl std_bitset_4_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn operator_shr_assign(
        this: LvalueRef<Self>,
        mut n: usize,
    ) -> LvalueRef<std_bitset_4_> {
        let this = this.as_ptr() as *mut std_bitset_4_;
        if (n) >= (4_u64 as usize) {
            return LvalueRef::bind(
                (std_bitset_4_::reset_15(LvalueRef::bind(this))).as_ptr() as *mut std_bitset_4_
            );
        }
        let mut words: usize = (n).wrapping_div(64_usize);
        let mut bits: usize = (n).wrapping_rem(64_usize);
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (1 as usize) {
                'for_body: {
                    let mut word: u64 = if ((i).wrapping_add(words)) < (1 as usize) {
                        ((*this).words_[(i).wrapping_add(words)]) >> (bits)
                    } else {
                        0_u64
                    };
                    if ((bits) != (0_usize))
                        && ((((i).wrapping_add(words)).wrapping_add(1_usize)) < (1 as usize))
                    {
                        word |= ((*this).words_[((i).wrapping_add(words)).wrapping_add(1_usize)])
                            << ((64_usize).wrapping_sub(bits));
                    }
                    (*this).words_[i] = word;
                }
                i.prefix_inc();
            }
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_shr(this: LvalueRef<Const<Self>>, mut n: usize) -> std_bitset_4_ {
        let this = this.as_ptr() as *const std_bitset_4_;
        let mut result: std_bitset_4_ = *this;
        std_bitset_4_::operator_shr_assign(LvalueRef::bind(&raw mut result), n);
        return result;
    }
    pub unsafe fn reset_15(this: LvalueRef<Self>) -> LvalueRef<std_bitset_4_> {
        let this = this.as_ptr() as *mut std_bitset_4_;
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (1 as usize) {
                'for_body: {
                    (*this).words_[i] = 0_u64;
                }
                i.prefix_inc();
            }
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn __get(this: LvalueRef<Const<Self>>, mut pos: usize) -> bool {
        let this = this.as_ptr() as *const std_bitset_4_;
        return ((((*this).words_[(pos).wrapping_div(64_usize)])
            >> ((pos).wrapping_rem(64_usize)))
            & (1_u64))
            != (0_u64);
    }
    pub unsafe fn __assign(this: LvalueRef<Self>, mut pos: usize, mut value: bool) {
        let this = this.as_ptr() as *mut std_bitset_4_;
        let mut mask: u64 = (1_u64) << ((pos).wrapping_rem(64_usize));
        if value {
            (*this).words_[(pos).wrapping_div(64_usize)] |= mask;
        } else {
            (*this).words_[(pos).wrapping_div(64_usize)] &= !mask;
        }
    }
    pub unsafe fn to_string_30_char_struct_std_char_traits_char__class_std_allocator_char_(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
        mut zero: libc::c_char,
        mut one: libc::c_char,
    ) {
        let this = this.as_ptr() as *const std_bitset_4_;
        let mut str: Vec<libc::c_char> = vec![zero; (4_u64 as usize) as usize]
            .iter()
            .cloned()
            .chain(std::iter::once(0))
            .collect::<Vec<_>>();
        let _dtor_str = DestroyGuard::new(&raw mut str);
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (4_u64 as usize) {
                'for_body: {
                    if std_bitset_4_::__get(LvalueRef::bind(this), i) {
                        str[(((4_u64 as u64).wrapping_sub(1_u64) as u64).wrapping_sub(i as u64))
                            as usize] = one;
                    }
                }
                i.prefix_inc();
            }
        }
        __return.write(std::mem::replace(&mut str, vec![0]));
        return;
    }
    unsafe fn __set_39_char_struct_std_char_traits_char_(
        this: LvalueRef<Self>,
        mut str: *const libc::c_char,
        mut size: usize,
        mut zero: libc::c_char,
        mut one: libc::c_char,
    ) {
        let this = this.as_ptr() as *mut std_bitset_4_;
        let mut used: usize = if (size) < (4_u64 as usize) {
            size as u64
        } else {
            4_u64
        } as usize;
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (used) {
                'for_body: {
                    if char_traits_eq_197(
                        LvalueRef::bind(&(*str.offset((i) as isize))),
                        LvalueRef::bind(&one),
                    ) {
                        std_bitset_4_::__assign(
                            LvalueRef::bind(this),
                            ((used).wrapping_sub(1_usize)).wrapping_sub(i),
                            true,
                        );
                    } else if !(char_traits_eq_197(
                        LvalueRef::bind(&(*str.offset((i) as isize))),
                        LvalueRef::bind(&zero),
                    )) {
                        throwing___throw_invalid_argument_198(c"bitset::_M_copy_from_ptr".as_ptr());
                    }
                }
                i.prefix_inc();
            }
        }
    }
}
impl Default for std_bitset_4_ {
    fn default() -> Self {
        unsafe { std_bitset_4_ { words_: [0_u64] } }
    }
}
pub unsafe fn operator_shl_199(
    os: LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
    set: LvalueRef<Const<std_bitset_4_>>,
) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
    let os = os.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
    let set = set.as_ptr() as *const std_bitset_4_;
    let facet: *const std_ctype_char_ = {
        temporary!(__tmp_94: std_locale = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_94,
                std_ios_base::getloc(
                    LvalueRef::bind(&raw const (*(*os).__vbase_ptr).__base),
                    &raw mut __tmp_94,
                )
            );
            use_facet_108(LvalueRef::bind(&mut __tmp_94))
        })
        .as_ptr() as *const std_ctype_char_
    };
    return LvalueRef::bind({
        temporary!(__tmp_95: Vec<libc::c_char> = ZeroInitialization::zero_init());
        & mut ( * ((  { let _out: *mut std_basic_ostream_char__std_char_traits_char__  = os ; temporary!(__tmp_95,   { let __object = &raw const ( * set ) ; let _zero: libc::c_char  = std_ctype_char_::widen_10 ( LvalueRef::bind(&raw const ( * facet ) ) ,   '0' as libc::c_char   , ) ; let _one: libc::c_char  = std_ctype_char_::widen_10 ( LvalueRef::bind(&raw const ( * facet ) ) ,   '1' as libc::c_char   , ) ; std_bitset_4_::to_string_30_char_struct_std_char_traits_char__class_std_allocator_char_ ( LvalueRef::bind(__object) , &raw mut __tmp_95 , _zero , _one , ) }   ); operator_shl_194 ( LvalueRef ::bind ( _out ) , LvalueRef ::bind ( & mut __tmp_95 ) , ) }   ).as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__ ) )
    });
}
pub unsafe fn operator_shr_200(
    is: LvalueRef<std_basic_istream_char__std_char_traits_char__>,
    set: LvalueRef<std_bitset_4_>,
) -> LvalueRef<std_basic_istream_char__std_char_traits_char__> {
    let is = is.as_ptr() as *mut std_basic_istream_char__std_char_traits_char__;
    let set = set.as_ptr() as *mut std_bitset_4_;
    let mut str: Vec<libc::c_char> = vec![0];
    let _dtor_str = DestroyGuard::new(&raw mut str);
    let zero: libc::c_char = std_basic_ios_char__std_char_traits_char__::widen(
        LvalueRef::bind(&raw const (*(*is).__vbase_ptr)),
        '0' as libc::c_char,
    );
    let one: libc::c_char = std_basic_ios_char__std_char_traits_char__::widen(
        LvalueRef::bind(&raw const (*(*is).__vbase_ptr)),
        '1' as libc::c_char,
    );
    let mut state: std__Ios_Iostate = 0 as std__Ios_Iostate;
    object!(
        sentry,
        std_basic_istream_char__sentry::constructor_1(LvalueRef::bind(is), false)
    );
    if std_basic_istream_char__sentry::to_bool(LvalueRef::bind(&raw const sentry)) {
        'loop_: while ((str).len() - 1) < (4_u64 as usize) {
            let mut next: i32 =
                std_basic_streambuf_char__std_char_traits_char__::sgetc(LvalueRef::bind(
                    &raw mut (*std_basic_ios_char__std_char_traits_char__::rdbuf_16(
                        LvalueRef::bind(&raw const (*(*is).__vbase_ptr)),
                    )),
                ));
            if {
                temporary!(__tmp_96: i32 = ZeroInitialization::zero_init());
                {
                    temporary!(__tmp_96 = char_traits_eof_161() as i32);
                    char_traits_eq_int_type_162(
                        LvalueRef::bind(&next),
                        LvalueRef::bind(&mut __tmp_96),
                    )
                }
            } {
                {
                    let _a: *mut std__Ios_Iostate = &mut state;
                    operator_bitor_assign_124(LvalueRef::bind(_a), 2 as std__Ios_Iostate)
                };
                break;
            }
            let c: libc::c_char =
                char_traits_to_char_type_165(LvalueRef::bind(&next)) as libc::c_char;
            if (!(char_traits_eq_197(LvalueRef::bind(&c), LvalueRef::bind(&zero))))
                && (!(char_traits_eq_197(LvalueRef::bind(&c), LvalueRef::bind(&one))))
            {
                break;
            }
            {
                (str).pop();
                (str).push(c);
                (str).push(0)
            };
            std_basic_streambuf_char__std_char_traits_char__::sbumpc(LvalueRef::bind(
                &raw mut (*std_basic_ios_char__std_char_traits_char__::rdbuf_16(LvalueRef::bind(
                    &raw const (*(*is).__vbase_ptr),
                ))),
            ));
        }
    }
    if ((4_u64) != (0_u64)) && ((str).len() <= 1) {
        {
            let _a: *mut std__Ios_Iostate = &mut state;
            operator_bitor_assign_124(LvalueRef::bind(_a), 4 as std__Ios_Iostate)
        };
    } else {
        (*set) = {
            let mut __v: std_bitset_4_ = ZeroInitialization::zero_init();
            std_bitset_4_::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(&str),
                0_usize,
                4_u64 as usize,
                zero,
                one,
            );
            __v
        };
    }
    if (state as i32) != ((0 as std__Ios_Iostate) as i32) {
        std_basic_ios_char__std_char_traits_char__::setstate(
            LvalueRef::bind(&raw mut (*(*is).__vbase_ptr)),
            state,
        );
    }
    return LvalueRef::bind(is);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int___ {
    __empty: EmptyObject,
}
impl std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int___ {
    pub unsafe fn key(
        value: LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
    ) -> LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>> {
        let value = value.as_ptr() as *const std_unique_ptr_int__std_default_delete_int__;
        return LvalueRef::bind(value);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_unique_ptr_int__std_default_delete_int_____std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____
{
    pub __node_: *mut std___cpp2rust_hash_node_std_unique_ptr_int__std_default_delete_int___,
    pub __allocator_: *mut CxxAllocator<std_unique_ptr_int__std_default_delete_int__>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_unique_ptr_int__std_default_delete_int_____std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_unique_ptr_int__std_default_delete_int_____std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_unique_ptr_int__std_default_delete_int_____std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____  ; (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_unique_ptr_int__std_default_delete_int_____std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_unique_ptr_int__std_default_delete_int_____std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_unique_ptr_int__std_default_delete_int_____std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____  ; let mut node : *mut std___cpp2rust_hash_node_std_unique_ptr_int__std_default_delete_int___ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<std_unique_ptr_int__std_default_delete_int__> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_unique_ptr_int__std_default_delete_int_____std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_unique_ptr_int__std_default_delete_int_____std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_unique_ptr_int__std_default_delete_int_____std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____ > { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_unique_ptr_int__std_default_delete_int_____std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_unique_ptr_int__std_default_delete_int_____std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____  ; object!(taken, std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_unique_ptr_int__std_default_delete_int_____std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::constructor_3(RvalueRef::bind(other ))); ;
;
if   ( this ) != (   other   )   { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_unique_ptr_int__std_default_delete_int_____std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_unique_ptr_int__std_default_delete_int_____std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_unique_ptr_int__std_default_delete_int_____std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____  ; if ! ( ( ( * this ) . __node_ ).is_null() ) {   { let _allocator: *const CxxAllocator<std_unique_ptr_int__std_default_delete_int__>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_hash_node_std_unique_ptr_int__std_default_delete_int___  = ( * this ) . __node_ ; __cpp2rust_delete_74 ( LvalueRef ::bind ( _allocator ) , _object , ) }   ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_unique_ptr_int__std_default_delete_int_____std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_unique_ptr_int__std_default_delete_int_____std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_unique_ptr_int__std_default_delete_int____true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_unique_ptr_int__std_default_delete_int_____std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int_____ { pub position : std___cpp2rust_hash_iterator_std_unique_ptr_int__std_default_delete_int____true_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_unique_ptr_int__std_default_delete_int_____std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_unique_ptr_int__std_default_delete_int____true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_unique_ptr_int__std_default_delete_int_____std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int_____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_unique_ptr_int__std_default_delete_int____true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_unique_ptr_int__std_default_delete_int_____std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int_____ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_unique_ptr_int__std_default_delete_int____true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_unique_ptr_int__std_default_delete_int_____std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int_____  ; (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_unique_ptr_int__std_default_delete_int_____std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).node));
 } }); } pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_unique_ptr_int__std_default_delete_int____true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_unique_ptr_int__std_default_delete_int_____std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int_____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_unique_ptr_int__std_default_delete_int____true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_unique_ptr_int__std_default_delete_int_____std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int_____ { position : <std___cpp2rust_hash_iterator_std_unique_ptr_int__std_default_delete_int____true_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_unique_ptr_int__std_default_delete_int_____std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____ >::default() , } } } }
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
impl std___cpp2rust_hash_node_std_unique_ptr_int__std_default_delete_int___ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        args: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let args = args.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        std_unique_ptr_int__std_default_delete_int__::constructor_6(
            &raw mut (*this).value,
            RvalueRef::bind(args),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
            }
        });
    }
}
impl std___cpp2rust_hash_node_std_unique_ptr_int__std_default_delete_int___ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_hash_node_std_unique_ptr_int__std_default_delete_int___ {
    pub __base: std___cpp2rust_hash_link,
    pub code: usize,
    pub value: std_unique_ptr_int__std_default_delete_int__,
}
impl std___cpp2rust_hash_node_std_unique_ptr_int__std_default_delete_int___ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_hash_node_std_unique_ptr_int__std_default_delete_int___>,
    ) {
        let _a0 = _a0.as_ptr()
            as *mut std___cpp2rust_hash_node_std_unique_ptr_int__std_default_delete_int___;
        (&raw mut (*this).__base).write((*_a0).__base);
        (&raw mut (*this).code).write((*_a0).code);
        std_unique_ptr_int__std_default_delete_int__::constructor_6(
            &raw mut (*this).value,
            RvalueRef::bind(&mut (*_a0).value),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
            }
        });
    }
}
pub unsafe fn __cpp2rust_next_bucket_count_201(mut n: usize) -> usize {
    if (n) < (14_usize) {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut small_202))[n] as usize;
    }
    let mut count: usize = (::std::mem::size_of::<[u32; 239]>() as usize)
        .wrapping_div(::std::mem::size_of::<u32>() as usize);
    let mut first: usize = 0_usize;
    'loop_: while (count) > (0_usize) {
        let mut half: usize = (count).wrapping_div(2_usize);
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut primes_203))[(first).wrapping_add(half)]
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut primes_203))[first] as usize
    } else {
        (n) | (1_usize)
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_iterator_std_unique_ptr_int__std_default_delete_int____true_ {
    pub __link_: *mut std___cpp2rust_hash_link,
}
impl std___cpp2rust_hash_iterator_std_unique_ptr_int__std_default_delete_int____true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_hash_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>> {
        let this =  this.as_ptr() as *const std___cpp2rust_hash_iterator_std_unique_ptr_int__std_default_delete_int____true_  ;
        return LvalueRef::bind(
            &(*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_hash_node_std_unique_ptr_int__std_default_delete_int___,
                __base
            )
                as *mut std___cpp2rust_hash_node_std_unique_ptr_int__std_default_delete_int___))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_hash_iterator_std_unique_ptr_int__std_default_delete_int____true_>
    {
        let this =  this.as_ptr() as *mut std___cpp2rust_hash_iterator_std_unique_ptr_int__std_default_delete_int____true_  ;
        (*this).__link_ = (*(*this).__link_).next;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_hash_iterator_std_unique_ptr_int__std_default_delete_int____true_ {
        let this =  this.as_ptr() as *mut std___cpp2rust_hash_iterator_std_unique_ptr_int__std_default_delete_int____true_  ;
        let mut old : std___cpp2rust_hash_iterator_std_unique_ptr_int__std_default_delete_int____true_ =   * this   ;
        (*this).__link_ = (*(*this).__link_).next;
        return old;
    }
}
impl IteratorTraits
    for std___cpp2rust_hash_iterator_std_unique_ptr_int__std_default_delete_int____true_
{
    type DifferenceType = isize;
    type ValueType = std_unique_ptr_int__std_default_delete_int__;
    type Pointer = *const std_unique_ptr_int__std_default_delete_int__;
    type Reference = LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>;
    type IteratorCategory = ForwardIteratorTag;
}
impl Default for std___cpp2rust_hash_iterator_std_unique_ptr_int__std_default_delete_int____true_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_hash_iterator_std_unique_ptr_int__std_default_delete_int____true_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
pub unsafe fn operator_eq_204(
    a: LvalueRef<
        Const<std___cpp2rust_hash_iterator_std_unique_ptr_int__std_default_delete_int____true_>,
    >,
    b: LvalueRef<
        Const<std___cpp2rust_hash_iterator_std_unique_ptr_int__std_default_delete_int____true_>,
    >,
) -> bool {
    let a = a.as_ptr()
        as *const std___cpp2rust_hash_iterator_std_unique_ptr_int__std_default_delete_int____true_;
    let b = b.as_ptr()
        as *const std___cpp2rust_hash_iterator_std_unique_ptr_int__std_default_delete_int____true_;
    return ((*a).__link_) == ((*b).__link_);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_local_iterator_std_unique_ptr_int__std_default_delete_int____true_ {
    pub __base: std___cpp2rust_hash_iterator_std_unique_ptr_int__std_default_delete_int____true_,
    pub __bucket_: usize,
    pub __bucket_count_: usize,
}
impl std___cpp2rust_hash_local_iterator_std_unique_ptr_int__std_default_delete_int____true_ {}
impl IteratorTraits
    for std___cpp2rust_hash_local_iterator_std_unique_ptr_int__std_default_delete_int____true_
{
    type DifferenceType = isize;
    type ValueType = std_unique_ptr_int__std_default_delete_int__;
    type Pointer = *const std_unique_ptr_int__std_default_delete_int__;
    type Reference = LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>;
    type IteratorCategory = ForwardIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_
{
    head_: *mut std___cpp2rust_hash_link,
    buckets_: *mut *mut std___cpp2rust_hash_link,
    bucket_count_: usize,
    size_: usize,
    max_load_factor_: f32,
    next_resize_: usize,
    hash_: std_hash_std_unique_ptr_int__std_default_delete_int___,
    equal_: std_equal_to_std_unique_ptr_int__std_default_delete_int___,
    allocator_: CxxAllocator<std_unique_ptr_int__std_default_delete_int__>,
}
impl std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_ { pub unsafe fn constructor_1(this: *mut Self, mut buckets: usize , hash: LvalueRef<Const<std_hash_std_unique_ptr_int__std_default_delete_int___ >>, equal: LvalueRef<Const<std_equal_to_std_unique_ptr_int__std_default_delete_int___ >>, allocator: LvalueRef<Const<CxxAllocator<std_unique_ptr_int__std_default_delete_int__> >>, ) { let hash =  hash.as_ptr() as *const std_hash_std_unique_ptr_int__std_default_delete_int___  ; let equal =  equal.as_ptr() as *const std_equal_to_std_unique_ptr_int__std_default_delete_int___  ; let allocator =  allocator.as_ptr() as *const CxxAllocator<std_unique_ptr_int__std_default_delete_int__>  ; (&raw mut (*this).head_).write( Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link   ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(  * hash   ); (&raw mut (*this).equal_).write(  * equal   ); (&raw mut (*this).allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_::__reset ( LvalueRef::bind(this ) , 1_usize , ) ;
  { let __object = this ; let _count: usize  = std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_::__next_bucket_count ( LvalueRef::bind(this ) , buckets , ) ; std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_::__reset ( LvalueRef::bind(__object) , _count , ) }   ;
} pub unsafe fn constructor_15(this: *mut Self, other: RvalueRef<std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_  ; (&raw mut (*this).head_).write(( * other ) . head_ ); (&raw mut (*this).buckets_).write(( * other ) . buckets_ ); (&raw mut (*this).bucket_count_).write(( * other ) . bucket_count_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).max_load_factor_).write(( * other ) . max_load_factor_ ); (&raw mut (*this).next_resize_).write(( * other ) . next_resize_ ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); (&raw mut (*this).allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); ( * other ) . head_ =  Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link   ;
( * other ) . buckets_ = std::ptr::null_mut() ;
( * other ) . size_ = 0_usize ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} pub unsafe fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_unique_ptr_int__std_default_delete_int____true_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_  ; return { let mut __v: std___cpp2rust_hash_iterator_std_unique_ptr_int__std_default_delete_int____true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_unique_ptr_int__std_default_delete_int____true_::constructor_2(&raw mut __v, ( * ( * this ) . head_ ) . next ) ;
__v } ;
} pub unsafe fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_unique_ptr_int__std_default_delete_int____true_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_  ; return { let mut __v: std___cpp2rust_hash_iterator_std_unique_ptr_int__std_default_delete_int____true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_unique_ptr_int__std_default_delete_int____true_::constructor_2(&raw mut __v, std::ptr::null_mut() ) ;
__v } ;
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_  ; return ( * this ) . size_ ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_  ; std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_::__destroy ( LvalueRef::bind(this ) , ) ;
  { let _count: usize  = ( * this ) . bucket_count_ ; std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_::__reset ( LvalueRef::bind(this ) , _count , ) }   ;
} pub unsafe fn insert_42 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_hash_iterator_std_unique_ptr_int__std_default_delete_int____true_, bool) , value: RvalueRef<std_unique_ptr_int__std_default_delete_int__ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_  ; let value =  value.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__  ; { let mut code : usize = std___unique_ptr_hash_int__std_default_delete_int___int_ptr__true_ :: operator_call ( LvalueRef::bind(&raw const (*(&raw const ( * this ) . hash_ . __base ).cast_mut().cast::<std___unique_ptr_hash_int__std_default_delete_int___int_ptr__true_ >()) ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int___::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const std_unique_ptr_int__std_default_delete_int__   ) , ) ;
;
;
{ let mut node : *mut std___cpp2rust_hash_node_std_unique_ptr_int__std_default_delete_int___ = std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_::__find_97_class_std_unique_ptr_int_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int___::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const std_unique_ptr_int__std_default_delete_int__   ) , code , ) ;
;
;
if ! ( node ).is_null() { __return .write ( ( { let mut __v: std___cpp2rust_hash_iterator_std_unique_ptr_int__std_default_delete_int____true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_unique_ptr_int__std_default_delete_int____true_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ) ;
__v }  ,  false  ) ) ;
return ;
;
} } __return .write ( (   { let __object = this ; let _node: *mut std___cpp2rust_hash_node_std_unique_ptr_int__std_default_delete_int___  = std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_::__new_83_class_std_unique_ptr_int_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( value ) , ) ; std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_::__attach ( LvalueRef::bind(__object) , _node , code , std::ptr::null_mut() , ) }    ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub unsafe fn count ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__ >>, ) -> usize { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_  ; let key =  key.as_ptr() as *const std_unique_ptr_int__std_default_delete_int__  ; return std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_::__count_96_class_std_unique_ptr_int_ ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_hash_node_std_unique_ptr_int__std_default_delete_int___ , ) { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_  ; __cpp2rust_delete_74 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_  ; swap((& mut ( * this ) . head_ ).bind_lvalue(), (& mut ( * other ) . head_ ).bind_lvalue()) ;
swap((& mut ( * this ) . buckets_ ).bind_lvalue(), (& mut ( * other ) . buckets_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . max_load_factor_ ).bind_lvalue(), (& mut ( * other ) . max_load_factor_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . hash_ ).bind_lvalue(), (& mut ( * other ) . hash_ ).bind_lvalue()) ;
swap((& mut ( * this ) . equal_ ).bind_lvalue(), (& mut ( * other ) . equal_ ).bind_lvalue()) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_  ; if   { let _a: *const CxxAllocator<std_unique_ptr_int__std_default_delete_int__>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<std_unique_ptr_int__std_default_delete_int__>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_76 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   { std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} else { { let mut position : std___cpp2rust_hash_iterator_std_unique_ptr_int__std_default_delete_int____true_ = std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_::begin_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_97: std___cpp2rust_hash_iterator_std_unique_ptr_int__std_default_delete_int____true_ = ZeroInitialization::zero_init());! (   { let _a: *const std___cpp2rust_hash_iterator_std_unique_ptr_int__std_default_delete_int____true_  = & position ; temporary!(__tmp_97 = std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_::end_24 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_eq_204 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_97 ) , ) }   ) } { 'for_body: { { let mut __v: (std___cpp2rust_hash_iterator_std_unique_ptr_int__std_default_delete_int____true_, bool)  = ZeroInitialization::zero_init();   { let __object = this ; let _node: *mut std___cpp2rust_hash_node_std_unique_ptr_int__std_default_delete_int___  = std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_::__new_83_class_std_unique_ptr_int_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * (&raw const ( * ((std___cpp2rust_hash_iterator_std_unique_ptr_int__std_default_delete_int____true_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *const std_unique_ptr_int__std_default_delete_int__ ) )  as *mut std_unique_ptr_int__std_default_delete_int__) ) ) , ) ; std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_::__insert_node ( LvalueRef::bind(__object) , &raw mut __v , _node , ) }   ;
} ;
} std___cpp2rust_hash_iterator_std_unique_ptr_int__std_default_delete_int____true_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} } unsafe fn __key ( mut link : *const std___cpp2rust_hash_link , ) -> LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__ >> { return LvalueRef ::bind (  (std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int___::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_unique_ptr_int__std_default_delete_int___, __base) as *const std___cpp2rust_hash_node_std_unique_ptr_int__std_default_delete_int___ ) ) . value ) , ) ).as_ptr() as *const std_unique_ptr_int__std_default_delete_int__   ) ;
} unsafe fn __bucket ( this: LvalueRef<Const<Self>> , mut link : *const std___cpp2rust_hash_link , ) -> usize { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_  ; return ( ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_unique_ptr_int__std_default_delete_int___, __base) as *const std___cpp2rust_hash_node_std_unique_ptr_int__std_default_delete_int___ ) ) . code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
} unsafe fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_  ; let mut count : usize = __cpp2rust_next_bucket_count_201 ( n , ) ;
;
;
if   ( n ) != ( 0_usize )   { ( * this ) . next_resize_ =   (   (   count as f64   ) * (   ( * this ) . max_load_factor_ as f64   )   ) as usize   ;
} return count ;
} unsafe fn __grow ( this: LvalueRef<Self> , mut n : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_  ; if   ( ( ( * this ) . size_ ) . wrapping_add ( n ) ) <= ( ( * this ) . next_resize_ )   { ;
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
} ( { let __object = this ; let _count: usize  = std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_::__next_bucket_count ( LvalueRef::bind(this ) , count , ) ; std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_::__rehash ( LvalueRef::bind(__object) , _count , ) } ) ;
} else { ( * this ) . next_resize_ =   (   (   ( * this ) . bucket_count_ as f64   ) * (   ( * this ) . max_load_factor_ as f64   )   ) as usize   ;
} } unsafe fn __attach ( this: LvalueRef<Self> , mut node : *mut std___cpp2rust_hash_node_std_unique_ptr_int__std_default_delete_int___ , mut code : usize , mut hint : *mut std___cpp2rust_hash_link , ) -> std___cpp2rust_hash_iterator_std_unique_ptr_int__std_default_delete_int____true_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_  ; { std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_::__grow ( LvalueRef::bind(this ) , 1_usize , ) ;
( * node ) . code = code ;
  { let _bucket: usize  = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ; std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_::__link_first ( LvalueRef::bind(this ) ,  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   , _bucket , ) }   ;
} ( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_hash_iterator_std_unique_ptr_int__std_default_delete_int____true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_unique_ptr_int__std_default_delete_int____true_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ) ;
__v } ;
} unsafe fn __link_first ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_hash_link , mut bucket : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_  ; if ! ( (   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   ).is_null() ) { ( * link ) . next = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next = link ;
;
return ;
;
} ( * link ) . next = ( * ( * this ) . head_ ) . next ;
( * ( * this ) . head_ ) . next = link ;
if ! ( ( ( * link ) . next ).is_null() ) { ( * ( * this ) . buckets_ . offset ( ( std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( ( * link ) . next ) .cast_const() , ) ) as isize ) ) = link ;
} ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = ( * this ) . head_ ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_hash_iterator_std_unique_ptr_int__std_default_delete_int____true_, bool) , mut node : *mut std___cpp2rust_hash_node_std_unique_ptr_int__std_default_delete_int___ , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_  ; let mut code : usize = std___unique_ptr_hash_int__std_default_delete_int___int_ptr__true_ :: operator_call ( LvalueRef::bind(&raw const (*(&raw const ( * this ) . hash_ . __base ).cast_mut().cast::<std___unique_ptr_hash_int__std_default_delete_int___int_ptr__true_ >()) ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int___::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const std_unique_ptr_int__std_default_delete_int__   ) , ) ;
;
;
{ { let mut found : *mut std___cpp2rust_hash_node_std_unique_ptr_int__std_default_delete_int___ = std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_::__find_97_class_std_unique_ptr_int_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int___::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const std_unique_ptr_int__std_default_delete_int__   ) , code , ) ;
;
;
if ! ( found ).is_null() { std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ( { let mut __v: std___cpp2rust_hash_iterator_std_unique_ptr_int__std_default_delete_int____true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_unique_ptr_int__std_default_delete_int____true_::constructor_2(&raw mut __v,  base_ptr!(found , __base) as *mut std___cpp2rust_hash_link   ) ;
__v }  ,  false  ) ) ;
return ;
;
} } __return .write ( ( std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_::__attach ( LvalueRef::bind(this ) , node , code , std::ptr::null_mut() , )  ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_  ; let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_::__reset_buckets ( LvalueRef::bind(this ) , count , ) ;
let mut previous : *mut std___cpp2rust_hash_link = std::ptr::null_mut() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
let mut bucket : usize = std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( link ) .cast_const() , ) ;
;
;
{ std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_::__link_first ( LvalueRef::bind(this ) , link , bucket , ) ;
} previous = link ;
previous_bucket = bucket ;
link = next ;
} } unsafe fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_  ; if (   ( count ) != ( ( * this ) . bucket_count_ )   ) || ( ( ( * this ) . buckets_ ).is_null() ) { { let __p = ( * this ) . buckets_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std___cpp2rust_hash_link >()))) } } ;
( * this ) . buckets_ = Box::leak((0..checked_array_size_205 ( count , ) ).map(|_| std::ptr::null_mut()).collect::<Box<[*mut std___cpp2rust_hash_link ]>>()) .as_mut_ptr() ;
( * this ) . bucket_count_ = count ;
} { let mut i : usize = 0_usize ;
;
;
'loop_: while   ( i ) < ( count )   { 'for_body: { ( * ( * this ) . buckets_ . offset ( ( i ) as isize ) ) = std::ptr::null_mut() ;
} i .prefix_inc() ;
} } } unsafe fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_  ; ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
( * this ) . size_ = 0_usize ;
std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_::__reset_buckets ( LvalueRef::bind(this ) , count , ) ;
} unsafe fn __destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_  ; let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) ,  derived_ptr!(link , std___cpp2rust_hash_node_std_unique_ptr_int__std_default_delete_int___, __base) as *mut std___cpp2rust_hash_node_std_unique_ptr_int__std_default_delete_int___   , ) ;
link = next ;
} ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
} unsafe fn __new_83_class_std_unique_ptr_int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<std_unique_ptr_int__std_default_delete_int__ >, ) -> *mut std___cpp2rust_hash_node_std_unique_ptr_int__std_default_delete_int___ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_  ; let args =  args.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__  ; return __cpp2rust_new_node_73 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __count_96_class_std_unique_ptr_int_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__ >>, ) -> usize { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_  ; let key =  key.as_ptr() as *const std_unique_ptr_int__std_default_delete_int__  ; let mut link : *mut std___cpp2rust_hash_link =  base_ptr!(  { let __object = this ; let _key: *const std_unique_ptr_int__std_default_delete_int__  = key ; let _code: usize  = std___unique_ptr_hash_int__std_default_delete_int___int_ptr__true_ :: operator_call ( LvalueRef::bind(&raw const (*(&raw const ( * this ) . hash_ . __base ).cast_mut().cast::<std___unique_ptr_hash_int__std_default_delete_int___int_ptr__true_ >()) ) , LvalueRef ::bind ( key ) , ) ; std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_::__find_97_class_std_unique_ptr_int_ ( LvalueRef::bind(__object) , LvalueRef ::bind ( _key ) , _code , ) }   , __base) as *mut std___cpp2rust_hash_link   ;
;
;
let mut count : usize = 0_usize ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && ( std_equal_to_std_unique_ptr_int__std_default_delete_int___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . equal_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const std_unique_ptr_int__std_default_delete_int__   ) , ) ) { count .prefix_inc() ;
link = ( * link ) . next ;
} return count ;
} unsafe fn __find_97_class_std_unique_ptr_int_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__ >>, mut code : usize , ) -> *mut std___cpp2rust_hash_node_std_unique_ptr_int__std_default_delete_int___ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_  ; let key =  key.as_ptr() as *const std_unique_ptr_int__std_default_delete_int__  ; let mut bucket : usize = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
;
;
if (   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   ).is_null() { return std::ptr::null_mut() ;
} let mut link : *mut std___cpp2rust_hash_link = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && (   ( std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_::__bucket ( LvalueRef::bind(this ) , ( link ) .cast_const() , ) ) == ( bucket )   ) { let mut node : *mut std___cpp2rust_hash_node_std_unique_ptr_int__std_default_delete_int___ =  derived_ptr!(link , std___cpp2rust_hash_node_std_unique_ptr_int__std_default_delete_int___, __base) as *mut std___cpp2rust_hash_node_std_unique_ptr_int__std_default_delete_int___   ;
;
;
if (   ( ( * node ) . code ) == ( code )   ) && ( std_equal_to_std_unique_ptr_int__std_default_delete_int___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . equal_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const std_unique_ptr_int__std_default_delete_int__   ) , ) ) { return node ;
} link = ( * link ) . next ;
} return std::ptr::null_mut() ;
} }
impl Destructible for std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_  ; std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_::__destroy ( LvalueRef::bind(this ) , ) ;
{ let __p = ( * this ) . buckets_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std___cpp2rust_hash_link >()))) } } ;
{ let __p = ( * this ) . head_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl MoveAssignable for std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_  ; if   ( this ) != (   other   )   { std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_::clear ( LvalueRef::bind(this ) , ) ;
if   { let _a: *const CxxAllocator<std_unique_ptr_int__std_default_delete_int__>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<std_unique_ptr_int__std_default_delete_int__>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_77 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   {   { let _allocator: *mut CxxAllocator<std_unique_ptr_int__std_default_delete_int__>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<std_unique_ptr_int__std_default_delete_int__>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_78 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} else { std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} } return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
static mut small_202: std::cell::LazyCell<[u32; 14]> = std::cell::LazyCell::new(|| unsafe {
    [
        1_u32, 2_u32, 2_u32, 3_u32, 5_u32, 5_u32, 7_u32, 7_u32, 11_u32, 11_u32, 11_u32, 11_u32,
        13_u32, 13_u32,
    ]
});
static mut primes_203: std::cell::LazyCell<[u32; 239]> = std::cell::LazyCell::new(|| unsafe {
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
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_placeholder_1_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_placeholder_2_ {
    __empty: EmptyObject,
}
pub static mut _1_206: std::cell::LazyCell<std___cpp2rust_placeholder_1_> =
    std::cell::LazyCell::new(|| unsafe { <std___cpp2rust_placeholder_1_>::default() });
pub static mut _2_207: std::cell::LazyCell<std___cpp2rust_placeholder_2_> =
    std::cell::LazyCell::new(|| unsafe { <std___cpp2rust_placeholder_2_>::default() });
impl std___cpp2rust_bind_long__long__ptr__int__int__int___std___cpp2rust_placeholder_2___int__std___cpp2rust_placeholder_1__ { pub unsafe fn constructor_1_1(this: *mut Self, mut _a0: std___cpp2rust_elements_tag , f: Option<unsafe fn(i32 ,i32 ,i32 ,) -> i64 > , bound_2: LvalueRef<Const<std___cpp2rust_placeholder_2_ >>, bound_3: RvalueRef<i32 >, bound_4: LvalueRef<Const<std___cpp2rust_placeholder_1_ >>, ) { let bound_2 =  bound_2.as_ptr() as *const std___cpp2rust_placeholder_2_  ; let bound_3 =  bound_3.as_ptr() as *mut i32  ; let bound_4 =  bound_4.as_ptr() as *const std___cpp2rust_placeholder_1_  ; (&raw mut (*this).f_).write(f ); std_tuple_std___cpp2rust_placeholder_2___int__std___cpp2rust_placeholder_1__::constructor_3_1(&raw mut (*this).bound_, LvalueRef::bind(bound_2 ), RvalueRef::bind(bound_3 ), LvalueRef::bind(bound_4 )) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Copy,
    Clone,
    VaArg,
    CppRecord,
    Destructible,
    TriviallyDestructible,
    CopyAssignable,
    MoveAssignable,
)]
pub struct std___cpp2rust_bind_long__long__ptr__int__int__int___std___cpp2rust_placeholder_2___int__std___cpp2rust_placeholder_1__
{
    pub __base: EmptyBase<std___cpp2rust_bind_result_long__long__ptr__int__int__int___void_>,
    f_: Option<unsafe fn(i32, i32, i32) -> i64>,
    bound_: std_tuple_std___cpp2rust_placeholder_2___int__std___cpp2rust_placeholder_1__,
}
impl std___cpp2rust_bind_long__long__ptr__int__int__int___std___cpp2rust_placeholder_2___int__std___cpp2rust_placeholder_1__ { pub unsafe fn operator_call_2_int_int ( this: LvalueRef<Self> , args_0: RvalueRef<i32 >, args_1: RvalueRef<i32 >, ) -> i64 { let this =  this.as_ptr() as *mut std___cpp2rust_bind_long__long__ptr__int__int__int___std___cpp2rust_placeholder_2___int__std___cpp2rust_placeholder_1__  ; let args_0 =  args_0.as_ptr() as *mut i32  ; let args_1 =  args_1.as_ptr() as *mut i32  ; return   { let _args_2: *mut i32  = args_0 ; let _args_3: *mut i32  = args_1 ; std___cpp2rust_bind_long__long__ptr__int__int__int___std___cpp2rust_placeholder_2___int__std___cpp2rust_placeholder_1__::__call_4_class_std___cpp2rust_bind_long__long__ptr__int__int__int___struct_std___cpp2rust_placeholder_2___int__struct_std___cpp2rust_placeholder_1____0_1_2_int_int ( LvalueRef ::bind ( & mut ( * this ) ) , <std___cpp2rust_indices_0__1__2_ >::default() , RvalueRef ::bind ( _args_2 ) , RvalueRef ::bind ( _args_3 ) , ) }   ;
} unsafe fn __call_4_class_std___cpp2rust_bind_long__long__ptr__int__int__int___struct_std___cpp2rust_placeholder_2___int__struct_std___cpp2rust_placeholder_1____0_1_2_int_int ( self_: LvalueRef<std___cpp2rust_bind_long__long__ptr__int__int__int___std___cpp2rust_placeholder_2___int__std___cpp2rust_placeholder_1__ >, mut _a1 : std___cpp2rust_indices_0__1__2_ , args_2: RvalueRef<i32 >, args_3: RvalueRef<i32 >, ) -> i64 { let self_ =  self_.as_ptr() as *mut std___cpp2rust_bind_long__long__ptr__int__int__int___std___cpp2rust_placeholder_2___int__std___cpp2rust_placeholder_1__  ; let args_2 =  args_2.as_ptr() as *mut i32  ; let args_3 =  args_3.as_ptr() as *mut i32  ; let bound : *mut std_tuple_std___cpp2rust_placeholder_2___int__std___cpp2rust_placeholder_1__ = & mut ( * self_ ) . bound_ ;
;
;
{ return   { let _args_1: *mut i32  =  (  { let _args_1: *mut i32  = args_2 ; let _args_2: *mut i32  = args_3 ; std___cpp2rust_bound_std___cpp2rust_placeholder_2___void_::get_1_struct_std___cpp2rust_placeholder_2__int_int ( LvalueRef ::bind (  (get_44 ( LvalueRef ::bind ( bound ) , ) ).as_ptr() as *mut std___cpp2rust_placeholder_2_   ) , RvalueRef ::bind ( _args_1 ) , RvalueRef ::bind ( _args_2 ) , ) }   ).as_ptr() as *mut i32   ; let _args_2: *mut i32  =  (  { let _arg1: *mut i32  = args_2 ; let _arg2: *mut i32  = args_3 ; std___cpp2rust_bound_int__void_::get_1_int_int_int ( LvalueRef ::bind (  (get_45 ( LvalueRef ::bind ( bound ) , ) ).as_ptr() as *mut i32   ) , RvalueRef ::bind ( _arg1 ) , RvalueRef ::bind ( _arg2 ) , ) }   ).as_ptr() as *mut i32   ; let _args_3: *mut i32  =  (  { let _args_1: *mut i32  = args_2 ; let _args_2: *mut i32  = args_3 ; std___cpp2rust_bound_std___cpp2rust_placeholder_1___void_::get_1_struct_std___cpp2rust_placeholder_1__int_int ( LvalueRef ::bind (  (get_46 ( LvalueRef ::bind ( bound ) , ) ).as_ptr() as *mut std___cpp2rust_placeholder_1_   ) , RvalueRef ::bind ( _args_1 ) , RvalueRef ::bind ( _args_2 ) , ) }   ).as_ptr() as *mut i32   ; __invoke_11 ( LvalueRef ::bind ( & mut ( ( * self_ ) . f_ ) ) , RvalueRef ::bind ( _args_1 ) , LvalueRef ::bind ( _args_2 ) , RvalueRef ::bind ( _args_3 ) , ) }   ;
} panic!("ub: non-void function does not return a value") } }
impl std___cpp2rust_bind_int__long__ptr__int__int__int___int__std___cpp2rust_placeholder_1___int_ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        f: Option<unsafe fn(i32, i32, i32) -> i64>,
        bound_2: RvalueRef<i32>,
        bound_3: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
        bound_4: RvalueRef<i32>,
    ) {
        let bound_2 = bound_2.as_ptr() as *mut i32;
        let bound_3 = bound_3.as_ptr() as *const std___cpp2rust_placeholder_1_;
        let bound_4 = bound_4.as_ptr() as *mut i32;
        (&raw mut (*this).f_).write(f);
        std_tuple_int__std___cpp2rust_placeholder_1___int_::constructor_3_1(
            &raw mut (*this).bound_,
            RvalueRef::bind(bound_2),
            LvalueRef::bind(bound_3),
            RvalueRef::bind(bound_4),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Copy,
    Clone,
    VaArg,
    CppRecord,
    Destructible,
    TriviallyDestructible,
    CopyAssignable,
    MoveAssignable,
)]
pub struct std___cpp2rust_bind_int__long__ptr__int__int__int___int__std___cpp2rust_placeholder_1___int_
{
    pub __base: EmptyBase<std___cpp2rust_bind_result_int__long__ptr__int__int__int___void_>,
    f_: Option<unsafe fn(i32, i32, i32) -> i64>,
    bound_: std_tuple_int__std___cpp2rust_placeholder_1___int_,
}
impl std___cpp2rust_bind_int__long__ptr__int__int__int___int__std___cpp2rust_placeholder_1___int_ {
    pub unsafe fn operator_call_2_int(this: LvalueRef<Self>, args: RvalueRef<i32>) -> i32 {
        let this =  this.as_ptr() as *mut std___cpp2rust_bind_int__long__ptr__int__int__int___int__std___cpp2rust_placeholder_1___int_  ;
        let args = args.as_ptr() as *mut i32;
        return std___cpp2rust_bind_int__long__ptr__int__int__int___int__std___cpp2rust_placeholder_1___int_::__call_4_class_std___cpp2rust_bind_int__long__ptr__int__int__int___int__struct_std___cpp2rust_placeholder_1___int__0_1_2_int ( LvalueRef ::bind ( & mut ( * this ) ) , <std___cpp2rust_indices_0__1__2_ >::default() , RvalueRef ::bind ( args ) , ) ;
    }
    unsafe fn __call_4_class_std___cpp2rust_bind_int__long__ptr__int__int__int___int__struct_std___cpp2rust_placeholder_1___int__0_1_2_int(
        self_: LvalueRef<std___cpp2rust_bind_int__long__ptr__int__int__int___int__std___cpp2rust_placeholder_1___int_ >,
        mut _a1: std___cpp2rust_indices_0__1__2_,
        args: RvalueRef<i32>,
    ) -> i32 {
        let self_ =  self_.as_ptr() as *mut std___cpp2rust_bind_int__long__ptr__int__int__int___int__std___cpp2rust_placeholder_1___int_  ;
        let args = args.as_ptr() as *mut i32;
        let bound: *mut std_tuple_int__std___cpp2rust_placeholder_1___int_ = &mut (*self_).bound_;
        {
            return ({
                let _args_1: *mut i32 = (std___cpp2rust_bound_int__void_::get_1_int_int(
                    LvalueRef::bind((get_47(LvalueRef::bind(bound))).as_ptr() as *mut i32),
                    RvalueRef::bind(args),
                ))
                .as_ptr() as *mut i32;
                let _args_2: *mut i32  =  (std___cpp2rust_bound_std___cpp2rust_placeholder_1___void_::get_1_struct_std___cpp2rust_placeholder_1__int ( LvalueRef ::bind (  (get_48 ( LvalueRef ::bind ( bound ) , ) ).as_ptr() as *mut std___cpp2rust_placeholder_1_   ) , RvalueRef ::bind ( args ) , ) ).as_ptr() as *mut i32   ;
                let _args_3: *mut i32 = (std___cpp2rust_bound_int__void_::get_1_int_int(
                    LvalueRef::bind((get_49(LvalueRef::bind(bound))).as_ptr() as *mut i32),
                    RvalueRef::bind(args),
                ))
                .as_ptr() as *mut i32;
                __invoke_12(
                    LvalueRef::bind(&mut ((*self_).f_)),
                    LvalueRef::bind(_args_1),
                    RvalueRef::bind(_args_2),
                    LvalueRef::bind(_args_3),
                )
            }) as i32;
        }
        panic!("ub: non-void function does not return a value")
    }
}
impl std___cpp2rust_bind_std___cpp2rust_deduced__Adder__std___cpp2rust_placeholder_1__ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        f: RvalueRef<Adder>,
        bound: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
    ) {
        let f = f.as_ptr() as *mut Adder;
        let bound = bound.as_ptr() as *const std___cpp2rust_placeholder_1_;
        (&raw mut (*this).f_).write(*f);
        std_tuple_std___cpp2rust_placeholder_1__::constructor_2_1(
            &raw mut (*this).bound_,
            LvalueRef::bind(bound),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Copy,
    Clone,
    VaArg,
    CppRecord,
    Destructible,
    TriviallyDestructible,
    CopyAssignable,
    MoveAssignable,
)]
pub struct std___cpp2rust_bind_std___cpp2rust_deduced__Adder__std___cpp2rust_placeholder_1__ {
    pub __base: EmptyBase<std___cpp2rust_bind_result_std___cpp2rust_deduced__Adder__void_>,
    f_: Adder,
    bound_: std_tuple_std___cpp2rust_placeholder_1__,
}
impl std___cpp2rust_bind_std___cpp2rust_deduced__Adder__std___cpp2rust_placeholder_1__ {
    pub unsafe fn operator_call_2_int(this: LvalueRef<Self>, args: RvalueRef<i32>) -> i32 {
        let this =  this.as_ptr() as *mut std___cpp2rust_bind_std___cpp2rust_deduced__Adder__std___cpp2rust_placeholder_1__  ;
        let args = args.as_ptr() as *mut i32;
        return std___cpp2rust_bind_std___cpp2rust_deduced__Adder__std___cpp2rust_placeholder_1__::__call_4_class_std___cpp2rust_bind_struct_std___cpp2rust_deduced__struct_Adder__struct_std___cpp2rust_placeholder_1____0_int ( LvalueRef ::bind ( & mut ( * this ) ) , <std___cpp2rust_indices_0_ >::default() , RvalueRef ::bind ( args ) , ) ;
    }
    pub unsafe fn operator_call_3_int_const_class_std___cpp2rust_bind_struct_std___cpp2rust_deduced__struct_Adder__struct_std___cpp2rust_placeholder_1___(
        this: LvalueRef<Const<Self>>,
        args: RvalueRef<i32>,
    ) -> i32 {
        let this =  this.as_ptr() as *const std___cpp2rust_bind_std___cpp2rust_deduced__Adder__std___cpp2rust_placeholder_1__  ;
        let args = args.as_ptr() as *mut i32;
        return std___cpp2rust_bind_std___cpp2rust_deduced__Adder__std___cpp2rust_placeholder_1__::__call_4_const_class_std___cpp2rust_bind_struct_std___cpp2rust_deduced__struct_Adder__struct_std___cpp2rust_placeholder_1____0_int ( LvalueRef ::bind ( & ( * this ) ) , <std___cpp2rust_indices_0_ >::default() , RvalueRef ::bind ( args ) , ) ;
    }
    unsafe fn __call_4_class_std___cpp2rust_bind_struct_std___cpp2rust_deduced__struct_Adder__struct_std___cpp2rust_placeholder_1____0_int(
        self_: LvalueRef<
            std___cpp2rust_bind_std___cpp2rust_deduced__Adder__std___cpp2rust_placeholder_1__,
        >,
        mut _a1: std___cpp2rust_indices_0_,
        args: RvalueRef<i32>,
    ) -> i32 {
        let self_ =  self_.as_ptr() as *mut std___cpp2rust_bind_std___cpp2rust_deduced__Adder__std___cpp2rust_placeholder_1__  ;
        let args = args.as_ptr() as *mut i32;
        let bound: *mut std_tuple_std___cpp2rust_placeholder_1__ = &mut (*self_).bound_;
        {
            return __invoke_13 ( LvalueRef ::bind ( & mut ( * self_ ) . f_ ) , RvalueRef ::bind (  (std___cpp2rust_bound_std___cpp2rust_placeholder_1___void_::get_1_struct_std___cpp2rust_placeholder_1__int ( LvalueRef ::bind (  (get_50 ( LvalueRef ::bind ( bound ) , ) ).as_ptr() as *mut std___cpp2rust_placeholder_1_   ) , RvalueRef ::bind ( args ) , ) ).as_ptr() as *mut i32   ) , ) ;
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __call_4_const_class_std___cpp2rust_bind_struct_std___cpp2rust_deduced__struct_Adder__struct_std___cpp2rust_placeholder_1____0_int(
        self_: LvalueRef<
            Const<
                std___cpp2rust_bind_std___cpp2rust_deduced__Adder__std___cpp2rust_placeholder_1__,
            >,
        >,
        mut _a1: std___cpp2rust_indices_0_,
        args: RvalueRef<i32>,
    ) -> i32 {
        let self_ =  self_.as_ptr() as *const std___cpp2rust_bind_std___cpp2rust_deduced__Adder__std___cpp2rust_placeholder_1__  ;
        let args = args.as_ptr() as *mut i32;
        let bound: *mut std_tuple_std___cpp2rust_placeholder_1__ =
            &mut (*(&raw const (*self_).bound_ as *mut std_tuple_std___cpp2rust_placeholder_1__));
        {
            return __invoke_14 ( LvalueRef ::bind ( & ( * self_ ) . f_ ) , RvalueRef ::bind (  (std___cpp2rust_bound_std___cpp2rust_placeholder_1___void_::get_1_const_struct_std___cpp2rust_placeholder_1__int ( LvalueRef ::bind (  (get_50 ( LvalueRef ::bind ( bound ) , ) ).as_ptr() as *mut std___cpp2rust_placeholder_1_   ) , RvalueRef ::bind ( args ) , ) ).as_ptr() as *mut i32   ) , ) ;
        }
        panic!("ub: non-void function does not return a value")
    }
}
impl std___cpp2rust_bind_void__long__ptr__int__int__int___int__int__int_ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        f: Option<unsafe fn(i32, i32, i32) -> i64>,
        bound_2: RvalueRef<i32>,
        bound_3: RvalueRef<i32>,
        bound_4: RvalueRef<i32>,
    ) {
        let bound_2 = bound_2.as_ptr() as *mut i32;
        let bound_3 = bound_3.as_ptr() as *mut i32;
        let bound_4 = bound_4.as_ptr() as *mut i32;
        (&raw mut (*this).f_).write(f);
        std_tuple_int__int__int_::constructor_3_1(
            &raw mut (*this).bound_,
            RvalueRef::bind(bound_2),
            RvalueRef::bind(bound_3),
            RvalueRef::bind(bound_4),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Copy,
    Clone,
    VaArg,
    CppRecord,
    Destructible,
    TriviallyDestructible,
    CopyAssignable,
    MoveAssignable,
)]
pub struct std___cpp2rust_bind_void__long__ptr__int__int__int___int__int__int_ {
    pub __base: EmptyBase<std___cpp2rust_bind_result_void__long__ptr__int__int__int___void_>,
    f_: Option<unsafe fn(i32, i32, i32) -> i64>,
    bound_: std_tuple_int__int__int_,
}
impl std___cpp2rust_bind_void__long__ptr__int__int__int___int__int__int_ {
    pub unsafe fn operator_call_2(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std___cpp2rust_bind_void__long__ptr__int__int__int___int__int__int_;
        std___cpp2rust_bind_void__long__ptr__int__int__int___int__int__int_::__call_4_class_std___cpp2rust_bind_void__long__ptr__int__int__int___int__int__int__0_1_2 ( LvalueRef ::bind ( & mut ( * this ) ) , <std___cpp2rust_indices_0__1__2_ >::default() , ) ;
        return;
    }
    unsafe fn __call_4_class_std___cpp2rust_bind_void__long__ptr__int__int__int___int__int__int__0_1_2(
        self_: LvalueRef<std___cpp2rust_bind_void__long__ptr__int__int__int___int__int__int_>,
        mut _a1: std___cpp2rust_indices_0__1__2_,
    ) {
        let self_ = self_.as_ptr()
            as *mut std___cpp2rust_bind_void__long__ptr__int__int__int___int__int__int_;
        let bound: *mut std_tuple_int__int__int_ = &mut (*self_).bound_;
        {
            {
                let _args_1: *mut i32 = (std___cpp2rust_bound_int__void_::get_1_int(
                    LvalueRef::bind((get_51(LvalueRef::bind(bound))).as_ptr() as *mut i32),
                ))
                .as_ptr() as *mut i32;
                let _args_2: *mut i32 = (std___cpp2rust_bound_int__void_::get_1_int(
                    LvalueRef::bind((get_52(LvalueRef::bind(bound))).as_ptr() as *mut i32),
                ))
                .as_ptr() as *mut i32;
                let _args_3: *mut i32 = (std___cpp2rust_bound_int__void_::get_1_int(
                    LvalueRef::bind((get_53(LvalueRef::bind(bound))).as_ptr() as *mut i32),
                ))
                .as_ptr() as *mut i32;
                __invoke_15(
                    LvalueRef::bind(&mut ((*self_).f_)),
                    LvalueRef::bind(_args_1),
                    LvalueRef::bind(_args_2),
                    LvalueRef::bind(_args_3),
                )
            };
        }
    }
}
impl std___cpp2rust_bind_std___cpp2rust_deduced__int__Member_ptr____const__std___cpp2rust_placeholder_1__ { pub unsafe fn constructor_1_1(this: *mut Self, mut _a0: std___cpp2rust_elements_tag , f: RvalueRef<MemberFunctionPointer< Option<unsafe fn(LvalueRef<Const<Member >>,) -> i32 > > >, bound: LvalueRef<Const<std___cpp2rust_placeholder_1_ >>, ) { let f =  f.as_ptr() as *mut MemberFunctionPointer< Option<unsafe fn(LvalueRef<Const<Member >>,) -> i32 > >  ; let bound =  bound.as_ptr() as *const std___cpp2rust_placeholder_1_  ; (&raw mut (*this).f_).write(  * f   ); std_tuple_std___cpp2rust_placeholder_1__::constructor_2_1(&raw mut (*this).bound_, LvalueRef::bind(bound )) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Copy,
    Clone,
    VaArg,
    CppRecord,
    Destructible,
    TriviallyDestructible,
    CopyAssignable,
    MoveAssignable,
)]
pub struct std___cpp2rust_bind_std___cpp2rust_deduced__int__Member_ptr____const__std___cpp2rust_placeholder_1__
{
    pub __base: EmptyBase<
        std___cpp2rust_bind_result_std___cpp2rust_deduced__int__Member_ptr____const__void_,
    >,
    f_: MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<Member>>) -> i32>>,
    bound_: std_tuple_std___cpp2rust_placeholder_1__,
}
impl std___cpp2rust_bind_std___cpp2rust_deduced__int__Member_ptr____const__std___cpp2rust_placeholder_1__ { pub unsafe fn operator_call_2_struct_Member_int ( this: LvalueRef<Self> , args_0: RvalueRef<Member >, args_1: RvalueRef<i32 >, ) -> i32 { let this =  this.as_ptr() as *mut std___cpp2rust_bind_std___cpp2rust_deduced__int__Member_ptr____const__std___cpp2rust_placeholder_1__  ; let args_0 =  args_0.as_ptr() as *mut Member  ; let args_1 =  args_1.as_ptr() as *mut i32  ; return std___cpp2rust_bind_std___cpp2rust_deduced__int__Member_ptr____const__std___cpp2rust_placeholder_1__::__call_4_class_std___cpp2rust_bind_struct_std___cpp2rust_deduced__int__Member_ptr__void__const__struct_std___cpp2rust_placeholder_1____0_struct_Member_int ( LvalueRef ::bind ( & mut ( * this ) ) , <std___cpp2rust_indices_0_ >::default() , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __call_4_class_std___cpp2rust_bind_struct_std___cpp2rust_deduced__int__Member_ptr__void__const__struct_std___cpp2rust_placeholder_1____0_struct_Member_int ( self_: LvalueRef<std___cpp2rust_bind_std___cpp2rust_deduced__int__Member_ptr____const__std___cpp2rust_placeholder_1__ >, mut _a1 : std___cpp2rust_indices_0_ , args_2: RvalueRef<Member >, args_3: RvalueRef<i32 >, ) -> i32 { let self_ =  self_.as_ptr() as *mut std___cpp2rust_bind_std___cpp2rust_deduced__int__Member_ptr____const__std___cpp2rust_placeholder_1__  ; let args_2 =  args_2.as_ptr() as *mut Member  ; let args_3 =  args_3.as_ptr() as *mut i32  ; let bound : *mut std_tuple_std___cpp2rust_placeholder_1__ = & mut ( * self_ ) . bound_ ;
;
;
{ return __invoke_16 ( LvalueRef ::bind ( & mut ( * self_ ) . f_ ) , RvalueRef ::bind (  (std___cpp2rust_bound_std___cpp2rust_placeholder_1___void_::get_1_struct_std___cpp2rust_placeholder_1__struct_Member_int ( LvalueRef ::bind (  (get_50 ( LvalueRef ::bind ( bound ) , ) ).as_ptr() as *mut std___cpp2rust_placeholder_1_   ) , RvalueRef ::bind ( args_2 ) , RvalueRef ::bind ( args_3 ) , ) ).as_ptr() as *mut Member   ) , ) ;
} panic!("ub: non-void function does not return a value") } }
impl std___cpp2rust_bind_std___cpp2rust_deduced__long__ptr__int__int__int___std___cpp2rust_bind_std___cpp2rust_deduced__int__Member_ptr____const__std___cpp2rust_placeholder_1____std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_2__ { pub unsafe fn constructor_1_1(this: *mut Self, mut _a0: std___cpp2rust_elements_tag , f: Option<unsafe fn(i32 ,i32 ,i32 ,) -> i64 > , bound_2: RvalueRef<std___cpp2rust_bind_std___cpp2rust_deduced__int__Member_ptr____const__std___cpp2rust_placeholder_1__ >, bound_3: LvalueRef<Const<std___cpp2rust_placeholder_2_ >>, bound_4: LvalueRef<Const<std___cpp2rust_placeholder_2_ >>, ) { let bound_2 =  bound_2.as_ptr() as *mut std___cpp2rust_bind_std___cpp2rust_deduced__int__Member_ptr____const__std___cpp2rust_placeholder_1__  ; let bound_3 =  bound_3.as_ptr() as *const std___cpp2rust_placeholder_2_  ; let bound_4 =  bound_4.as_ptr() as *const std___cpp2rust_placeholder_2_  ; (&raw mut (*this).f_).write(f ); std_tuple_std___cpp2rust_bind_std___cpp2rust_deduced__int__Member_ptr____const__std___cpp2rust_placeholder_1____std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_2__::constructor_3_1(&raw mut (*this).bound_, RvalueRef::bind(bound_2 ), LvalueRef::bind(bound_3 ), LvalueRef::bind(bound_4 )) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Copy,
    Clone,
    VaArg,
    CppRecord,
    Destructible,
    TriviallyDestructible,
    CopyAssignable,
    MoveAssignable,
)]
pub struct std___cpp2rust_bind_std___cpp2rust_deduced__long__ptr__int__int__int___std___cpp2rust_bind_std___cpp2rust_deduced__int__Member_ptr____const__std___cpp2rust_placeholder_1____std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_2__ { pub __base : EmptyBase< std___cpp2rust_bind_result_std___cpp2rust_deduced__long__ptr__int__int__int___void_ > , f_ : Option<unsafe fn(i32 ,i32 ,i32 ,) -> i64 > , bound_ : std_tuple_std___cpp2rust_bind_std___cpp2rust_deduced__int__Member_ptr____const__std___cpp2rust_placeholder_1____std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_2__ , }
impl std___cpp2rust_bind_std___cpp2rust_deduced__long__ptr__int__int__int___std___cpp2rust_bind_std___cpp2rust_deduced__int__Member_ptr____const__std___cpp2rust_placeholder_1____std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_2__ { pub unsafe fn operator_call_2_struct_Member_int ( this: LvalueRef<Self> , args_0: RvalueRef<Member >, args_1: RvalueRef<i32 >, ) -> i64 { let this =  this.as_ptr() as *mut std___cpp2rust_bind_std___cpp2rust_deduced__long__ptr__int__int__int___std___cpp2rust_bind_std___cpp2rust_deduced__int__Member_ptr____const__std___cpp2rust_placeholder_1____std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_2__  ; let args_0 =  args_0.as_ptr() as *mut Member  ; let args_1 =  args_1.as_ptr() as *mut i32  ; return std___cpp2rust_bind_std___cpp2rust_deduced__long__ptr__int__int__int___std___cpp2rust_bind_std___cpp2rust_deduced__int__Member_ptr____const__std___cpp2rust_placeholder_1____std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_2__::__call_4_class_std___cpp2rust_bind_struct_std___cpp2rust_deduced__long__ptr__int__int__int___class_std___cpp2rust_bind_struct_std___cpp2rust_deduced__int__Member_ptr__void__const__struct_std___cpp2rust_placeholder_1_____struct_std___cpp2rust_placeholder_2___struct_std___cpp2rust_placeholder_2____0_1_2_struct_Member_int ( LvalueRef ::bind ( & mut ( * this ) ) , <std___cpp2rust_indices_0__1__2_ >::default() , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __call_4_class_std___cpp2rust_bind_struct_std___cpp2rust_deduced__long__ptr__int__int__int___class_std___cpp2rust_bind_struct_std___cpp2rust_deduced__int__Member_ptr__void__const__struct_std___cpp2rust_placeholder_1_____struct_std___cpp2rust_placeholder_2___struct_std___cpp2rust_placeholder_2____0_1_2_struct_Member_int ( self_: LvalueRef<std___cpp2rust_bind_std___cpp2rust_deduced__long__ptr__int__int__int___std___cpp2rust_bind_std___cpp2rust_deduced__int__Member_ptr____const__std___cpp2rust_placeholder_1____std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_2__ >, mut _a1 : std___cpp2rust_indices_0__1__2_ , args_2: RvalueRef<Member >, args_3: RvalueRef<i32 >, ) -> i64 { let self_ =  self_.as_ptr() as *mut std___cpp2rust_bind_std___cpp2rust_deduced__long__ptr__int__int__int___std___cpp2rust_bind_std___cpp2rust_deduced__int__Member_ptr____const__std___cpp2rust_placeholder_1____std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_2__  ; let args_2 =  args_2.as_ptr() as *mut Member  ; let args_3 =  args_3.as_ptr() as *mut i32  ; let bound : *mut std_tuple_std___cpp2rust_bind_std___cpp2rust_deduced__int__Member_ptr____const__std___cpp2rust_placeholder_1____std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_2__ = & mut ( * self_ ) . bound_ ;
;
;
{ return { temporary!(__tmp_98: i32 = ZeroInitialization::zero_init());  { temporary!(__tmp_98 = std___cpp2rust_bound_std___cpp2rust_bind_std___cpp2rust_deduced__int__Member_ptr____const__std___cpp2rust_placeholder_1____void_::get_1_class_std___cpp2rust_bind_struct_std___cpp2rust_deduced__int__Member_ptr__void__const__struct_std___cpp2rust_placeholder_1____struct_Member_int ( LvalueRef ::bind (  (get_54 ( LvalueRef ::bind ( bound ) , ) ).as_ptr() as *mut std___cpp2rust_bind_std___cpp2rust_deduced__int__Member_ptr____const__std___cpp2rust_placeholder_1__   ) , RvalueRef ::bind ( args_2 ) , RvalueRef ::bind ( args_3 ) , ) ); let _args_2: *mut i32  =  (std___cpp2rust_bound_std___cpp2rust_placeholder_2___void_::get_1_struct_std___cpp2rust_placeholder_2__struct_Member_int ( LvalueRef ::bind (  (get_55 ( LvalueRef ::bind ( bound ) , ) ).as_ptr() as *mut std___cpp2rust_placeholder_2_   ) , RvalueRef ::bind ( args_2 ) , RvalueRef ::bind ( args_3 ) , ) ).as_ptr() as *mut i32   ; let _args_3: *mut i32  =  (std___cpp2rust_bound_std___cpp2rust_placeholder_2___void_::get_1_struct_std___cpp2rust_placeholder_2__struct_Member_int ( LvalueRef ::bind (  (get_56 ( LvalueRef ::bind ( bound ) , ) ).as_ptr() as *mut std___cpp2rust_placeholder_2_   ) , RvalueRef ::bind ( args_2 ) , RvalueRef ::bind ( args_3 ) , ) ).as_ptr() as *mut i32   ; __invoke_17 ( LvalueRef ::bind ( & mut ( ( * self_ ) . f_ ) ) , RvalueRef ::bind ( & mut __tmp_98 ) , RvalueRef ::bind ( _args_2 ) , RvalueRef ::bind ( _args_3 ) , ) }   } ;
} panic!("ub: non-void function does not return a value") } }
pub unsafe fn __cpp2rust_nth_argument_208(
    arg: RvalueRef<i32>,
    args: RvalueRef<i32>,
) -> RvalueRef<i32> {
    let arg = arg.as_ptr() as *mut i32;
    let args = args.as_ptr() as *mut i32;
    {
        return RvalueRef::bind(
            (__cpp2rust_nth_argument_209(RvalueRef::bind(args))).as_ptr() as *mut i32,
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_nth_argument_209(arg: RvalueRef<i32>) -> RvalueRef<i32> {
    let arg = arg.as_ptr() as *mut i32;
    {
        return RvalueRef::bind(arg);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_nth_argument_210(
    arg: RvalueRef<i32>,
    args: RvalueRef<i32>,
) -> RvalueRef<i32> {
    let arg = arg.as_ptr() as *mut i32;
    let args = args.as_ptr() as *mut i32;
    {
        return RvalueRef::bind(arg);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_nth_argument_211(
    arg: RvalueRef<Member>,
    args: RvalueRef<i32>,
) -> RvalueRef<Member> {
    let arg = arg.as_ptr() as *mut Member;
    let args = args.as_ptr() as *mut i32;
    {
        return RvalueRef::bind(arg);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_nth_argument_212(
    arg: RvalueRef<Member>,
    args: RvalueRef<i32>,
) -> RvalueRef<i32> {
    let arg = arg.as_ptr() as *mut Member;
    let args = args.as_ptr() as *mut i32;
    {
        return RvalueRef::bind(
            (__cpp2rust_nth_argument_209(RvalueRef::bind(args))).as_ptr() as *mut i32,
        );
    }
    panic!("ub: non-void function does not return a value")
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_2___result_std___cpp2rust_placeholder_2___int__int_
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_2___result_const_std___cpp2rust_placeholder_2___int__int_
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_2___result_std___cpp2rust_placeholder_2___Member__int_
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_2___result_const_std___cpp2rust_placeholder_2___Member__int_
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_2___void_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_bound_std___cpp2rust_placeholder_2___void_ {
    pub unsafe fn get_1_struct_std___cpp2rust_placeholder_2__int_int(
        _a0: LvalueRef<std___cpp2rust_placeholder_2_>,
        args_1: RvalueRef<i32>,
        args_2: RvalueRef<i32>,
    ) -> RvalueRef<i32> {
        let _a0 = _a0.as_ptr() as *mut std___cpp2rust_placeholder_2_;
        let args_1 = args_1.as_ptr() as *mut i32;
        let args_2 = args_2.as_ptr() as *mut i32;
        return RvalueRef::bind(
            ({
                let _arg: *mut i32 = args_1;
                let _args: *mut i32 = args_2;
                __cpp2rust_nth_argument_208(RvalueRef::bind(_arg), RvalueRef::bind(_args))
            })
            .as_ptr() as *mut i32,
        );
    }
    pub unsafe fn get_1_struct_std___cpp2rust_placeholder_2__struct_Member_int(
        _a0: LvalueRef<std___cpp2rust_placeholder_2_>,
        args_1: RvalueRef<Member>,
        args_2: RvalueRef<i32>,
    ) -> RvalueRef<i32> {
        let _a0 = _a0.as_ptr() as *mut std___cpp2rust_placeholder_2_;
        let args_1 = args_1.as_ptr() as *mut Member;
        let args_2 = args_2.as_ptr() as *mut i32;
        return RvalueRef::bind(
            (__cpp2rust_nth_argument_212(RvalueRef::bind(args_1), RvalueRef::bind(args_2))).as_ptr()
                as *mut i32,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_int__result_int__int__int_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_int__result_const_int__int__int_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_int__result_int__int_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_int__result_const_int__int_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_int__result_int_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_int__result_const_int_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_int__void_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_bound_int__void_ {
    pub unsafe fn get_1_int_int_int(
        bound: LvalueRef<i32>,
        _a1: RvalueRef<i32>,
        _a2: RvalueRef<i32>,
    ) -> LvalueRef<i32> {
        let bound = bound.as_ptr() as *mut i32;
        let _a1 = _a1.as_ptr() as *mut i32;
        let _a2 = _a2.as_ptr() as *mut i32;
        return LvalueRef::bind(bound);
    }
    pub unsafe fn get_1_int_int(bound: LvalueRef<i32>, _a1: RvalueRef<i32>) -> LvalueRef<i32> {
        let bound = bound.as_ptr() as *mut i32;
        let _a1 = _a1.as_ptr() as *mut i32;
        return LvalueRef::bind(bound);
    }
    pub unsafe fn get_1_int(bound: LvalueRef<i32>) -> LvalueRef<i32> {
        let bound = bound.as_ptr() as *mut i32;
        return LvalueRef::bind(bound);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_1___result_std___cpp2rust_placeholder_1___int__int_
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_1___result_const_std___cpp2rust_placeholder_1___int__int_
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_1___result_std___cpp2rust_placeholder_1___int_
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_1___result_const_std___cpp2rust_placeholder_1___int_
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_1___result_std___cpp2rust_placeholder_1___Member__int_
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_1___result_const_std___cpp2rust_placeholder_1___Member__int_
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_1___void_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_bound_std___cpp2rust_placeholder_1___void_ {
    pub unsafe fn get_1_struct_std___cpp2rust_placeholder_1__int_int(
        _a0: LvalueRef<std___cpp2rust_placeholder_1_>,
        args_1: RvalueRef<i32>,
        args_2: RvalueRef<i32>,
    ) -> RvalueRef<i32> {
        let _a0 = _a0.as_ptr() as *mut std___cpp2rust_placeholder_1_;
        let args_1 = args_1.as_ptr() as *mut i32;
        let args_2 = args_2.as_ptr() as *mut i32;
        return RvalueRef::bind(
            ({
                let _arg: *mut i32 = args_1;
                let _args: *mut i32 = args_2;
                __cpp2rust_nth_argument_210(RvalueRef::bind(_arg), RvalueRef::bind(_args))
            })
            .as_ptr() as *mut i32,
        );
    }
    pub unsafe fn get_1_struct_std___cpp2rust_placeholder_1__int(
        _a0: LvalueRef<std___cpp2rust_placeholder_1_>,
        args: RvalueRef<i32>,
    ) -> RvalueRef<i32> {
        let _a0 = _a0.as_ptr() as *mut std___cpp2rust_placeholder_1_;
        let args = args.as_ptr() as *mut i32;
        return RvalueRef::bind(
            (__cpp2rust_nth_argument_209(RvalueRef::bind(args))).as_ptr() as *mut i32,
        );
    }
    pub unsafe fn get_1_const_struct_std___cpp2rust_placeholder_1__int(
        _a0: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
        args: RvalueRef<i32>,
    ) -> RvalueRef<i32> {
        let _a0 = _a0.as_ptr() as *const std___cpp2rust_placeholder_1_;
        let args = args.as_ptr() as *mut i32;
        return RvalueRef::bind(
            (__cpp2rust_nth_argument_209(RvalueRef::bind(args))).as_ptr() as *mut i32,
        );
    }
    pub unsafe fn get_1_struct_std___cpp2rust_placeholder_1__struct_Member_int(
        _a0: LvalueRef<std___cpp2rust_placeholder_1_>,
        args_1: RvalueRef<Member>,
        args_2: RvalueRef<i32>,
    ) -> RvalueRef<Member> {
        let _a0 = _a0.as_ptr() as *mut std___cpp2rust_placeholder_1_;
        let args_1 = args_1.as_ptr() as *mut Member;
        let args_2 = args_2.as_ptr() as *mut i32;
        return RvalueRef::bind(
            (__cpp2rust_nth_argument_211(RvalueRef::bind(args_1), RvalueRef::bind(args_2))).as_ptr()
                as *mut Member,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_std___cpp2rust_bind_std___cpp2rust_deduced__int__Member_ptr____const__std___cpp2rust_placeholder_1____result_std___cpp2rust_bind_std___cpp2rust_deduced__int__Member_ptr____const__std___cpp2rust_placeholder_1____Member__int_
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_std___cpp2rust_bind_std___cpp2rust_deduced__int__Member_ptr____const__std___cpp2rust_placeholder_1____result_const_std___cpp2rust_bind_std___cpp2rust_deduced__int__Member_ptr____const__std___cpp2rust_placeholder_1____Member__int_
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_std___cpp2rust_bind_std___cpp2rust_deduced__int__Member_ptr____const__std___cpp2rust_placeholder_1____void_
{
    __empty: EmptyObject,
}
impl std___cpp2rust_bound_std___cpp2rust_bind_std___cpp2rust_deduced__int__Member_ptr____const__std___cpp2rust_placeholder_1____void_ { pub unsafe fn get_1_class_std___cpp2rust_bind_struct_std___cpp2rust_deduced__int__Member_ptr__void__const__struct_std___cpp2rust_placeholder_1____struct_Member_int ( bound: LvalueRef<std___cpp2rust_bind_std___cpp2rust_deduced__int__Member_ptr____const__std___cpp2rust_placeholder_1__ >, args_1: RvalueRef<Member >, args_2: RvalueRef<i32 >, ) -> i32 { let bound =  bound.as_ptr() as *mut std___cpp2rust_bind_std___cpp2rust_deduced__int__Member_ptr____const__std___cpp2rust_placeholder_1__  ; let args_1 =  args_1.as_ptr() as *mut Member  ; let args_2 =  args_2.as_ptr() as *mut i32  ; return std___cpp2rust_bind_std___cpp2rust_deduced__int__Member_ptr____const__std___cpp2rust_placeholder_1__ :: operator_call_2_struct_Member_int ( LvalueRef::bind(&raw mut ( * bound ) ) , RvalueRef ::bind ( args_1 ) , RvalueRef ::bind ( args_2 ) , ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_deduced {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bind_result_long__long__ptr__int__int__int___void_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bind_result_int__long__ptr__int__int__int___void_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bind_result_std___cpp2rust_deduced__Adder__void_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bind_result_void__long__ptr__int__int__int___void_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bind_result_std___cpp2rust_deduced__int__Member_ptr____const__void_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bind_result_std___cpp2rust_deduced__long__ptr__int__int__int___void_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_bind_long__long__ptr__int__int__int___std___cpp2rust_placeholder_2___int__std___cpp2rust_placeholder_1__ { }
impl std___cpp2rust_bind_int__long__ptr__int__int__int___int__std___cpp2rust_placeholder_1___int_ {}
impl std___cpp2rust_bind_std___cpp2rust_deduced__Adder__std___cpp2rust_placeholder_1__ {}
impl std___cpp2rust_bind_void__long__ptr__int__int__int___int__int__int_ {}
impl std___cpp2rust_bind_std___cpp2rust_deduced__int__Member_ptr____const__std___cpp2rust_placeholder_1__ { }
impl std___cpp2rust_bind_std___cpp2rust_deduced__long__ptr__int__int__int___std___cpp2rust_bind_std___cpp2rust_deduced__int__Member_ptr____const__std___cpp2rust_placeholder_1____std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_2__ { }
pub unsafe fn bind_213(
    f: RvalueRef<Adder>,
    args: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
) -> std___cpp2rust_bind_std___cpp2rust_deduced__Adder__std___cpp2rust_placeholder_1__ {
    let f = f.as_ptr() as *mut Adder;
    let args = args.as_ptr() as *const std___cpp2rust_placeholder_1_;
    return {
        let mut __v: std___cpp2rust_bind_std___cpp2rust_deduced__Adder__std___cpp2rust_placeholder_1__  = ZeroInitialization::zero_init();
        std___cpp2rust_bind_std___cpp2rust_deduced__Adder__std___cpp2rust_placeholder_1__::constructor_1_1(&raw mut __v, <std___cpp2rust_elements_tag >::default() , RvalueRef::bind(f ), LvalueRef::bind(args )) ;
        __v
    };
}pub unsafe fn bind_214 ( f: RvalueRef<MemberFunctionPointer< Option<unsafe fn(LvalueRef<Const<Member >>,) -> i32 > > >, args: LvalueRef<Const<std___cpp2rust_placeholder_1_ >>, ) -> std___cpp2rust_bind_std___cpp2rust_deduced__int__Member_ptr____const__std___cpp2rust_placeholder_1__{
    let f = f.as_ptr()
        as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<Member>>) -> i32>>;
    let args = args.as_ptr() as *const std___cpp2rust_placeholder_1_;
    return {
        let mut __v: std___cpp2rust_bind_std___cpp2rust_deduced__int__Member_ptr____const__std___cpp2rust_placeholder_1__  = ZeroInitialization::zero_init();
        std___cpp2rust_bind_std___cpp2rust_deduced__int__Member_ptr____const__std___cpp2rust_placeholder_1__::constructor_1_1(&raw mut __v, <std___cpp2rust_elements_tag >::default() , RvalueRef::bind(f ), LvalueRef::bind(args )) ;
        __v
    };
}pub unsafe fn bind_215 ( f : Option<unsafe fn(i32 ,i32 ,i32 ,) -> i64 > , args_1: RvalueRef<std___cpp2rust_bind_std___cpp2rust_deduced__int__Member_ptr____const__std___cpp2rust_placeholder_1__ >, args_2: LvalueRef<Const<std___cpp2rust_placeholder_2_ >>, args_3: LvalueRef<Const<std___cpp2rust_placeholder_2_ >>, ) -> std___cpp2rust_bind_std___cpp2rust_deduced__long__ptr__int__int__int___std___cpp2rust_bind_std___cpp2rust_deduced__int__Member_ptr____const__std___cpp2rust_placeholder_1____std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_2__{
    let args_1 =  args_1.as_ptr() as *mut std___cpp2rust_bind_std___cpp2rust_deduced__int__Member_ptr____const__std___cpp2rust_placeholder_1__  ;
    let args_2 = args_2.as_ptr() as *const std___cpp2rust_placeholder_2_;
    let args_3 = args_3.as_ptr() as *const std___cpp2rust_placeholder_2_;
    return {
        let mut __v: std___cpp2rust_bind_std___cpp2rust_deduced__long__ptr__int__int__int___std___cpp2rust_bind_std___cpp2rust_deduced__int__Member_ptr____const__std___cpp2rust_placeholder_1____std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_2__  = ZeroInitialization::zero_init();
        std___cpp2rust_bind_std___cpp2rust_deduced__long__ptr__int__int__int___std___cpp2rust_bind_std___cpp2rust_deduced__int__Member_ptr____const__std___cpp2rust_placeholder_1____std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_2__::constructor_1_1(&raw mut __v, <std___cpp2rust_elements_tag >::default() , f , RvalueRef::bind(args_1 ), LvalueRef::bind(args_2 ), LvalueRef::bind(args_3 )) ;
        __v
    };
}pub unsafe fn bind_216 ( f : Option<unsafe fn(i32 ,i32 ,i32 ,) -> i64 > , args_1: LvalueRef<Const<std___cpp2rust_placeholder_2_ >>, args_2: RvalueRef<i32 >, args_3: LvalueRef<Const<std___cpp2rust_placeholder_1_ >>, ) -> std___cpp2rust_bind_long__long__ptr__int__int__int___std___cpp2rust_placeholder_2___int__std___cpp2rust_placeholder_1__{
    let args_1 = args_1.as_ptr() as *const std___cpp2rust_placeholder_2_;
    let args_2 = args_2.as_ptr() as *mut i32;
    let args_3 = args_3.as_ptr() as *const std___cpp2rust_placeholder_1_;
    return {
        let mut __v: std___cpp2rust_bind_long__long__ptr__int__int__int___std___cpp2rust_placeholder_2___int__std___cpp2rust_placeholder_1__  = ZeroInitialization::zero_init();
        std___cpp2rust_bind_long__long__ptr__int__int__int___std___cpp2rust_placeholder_2___int__std___cpp2rust_placeholder_1__::constructor_1_1(&raw mut __v, <std___cpp2rust_elements_tag >::default() , f , LvalueRef::bind(args_1 ), RvalueRef::bind(args_2 ), LvalueRef::bind(args_3 )) ;
        __v
    };
}
pub unsafe fn bind_217(
    f: Option<unsafe fn(i32, i32, i32) -> i64>,
    args_1: RvalueRef<i32>,
    args_2: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
    args_3: RvalueRef<i32>,
) -> std___cpp2rust_bind_int__long__ptr__int__int__int___int__std___cpp2rust_placeholder_1___int_ {
    let args_1 = args_1.as_ptr() as *mut i32;
    let args_2 = args_2.as_ptr() as *const std___cpp2rust_placeholder_1_;
    let args_3 = args_3.as_ptr() as *mut i32;
    return {
        let mut __v: std___cpp2rust_bind_int__long__ptr__int__int__int___int__std___cpp2rust_placeholder_1___int_  = ZeroInitialization::zero_init();
        std___cpp2rust_bind_int__long__ptr__int__int__int___int__std___cpp2rust_placeholder_1___int_::constructor_1_1(&raw mut __v, <std___cpp2rust_elements_tag >::default() , f , RvalueRef::bind(args_1 ), LvalueRef::bind(args_2 ), RvalueRef::bind(args_3 )) ;
        __v
    };
}
pub unsafe fn bind_218(
    f: Option<unsafe fn(i32, i32, i32) -> i64>,
    args_1: RvalueRef<i32>,
    args_2: RvalueRef<i32>,
    args_3: RvalueRef<i32>,
) -> std___cpp2rust_bind_void__long__ptr__int__int__int___int__int__int_ {
    let args_1 = args_1.as_ptr() as *mut i32;
    let args_2 = args_2.as_ptr() as *mut i32;
    let args_3 = args_3.as_ptr() as *mut i32;
    return {
        let mut __v: std___cpp2rust_bind_void__long__ptr__int__int__int___int__int__int_ =
            ZeroInitialization::zero_init();
        std___cpp2rust_bind_void__long__ptr__int__int__int___int__int__int_::constructor_1_1(
            &raw mut __v,
            <std___cpp2rust_elements_tag>::default(),
            f,
            RvalueRef::bind(args_1),
            RvalueRef::bind(args_2),
            RvalueRef::bind(args_3),
        );
        __v
    };
}
impl std___cpp2rust_not_fn__lambda_at_binders_exceptions_tuples_cpp_38_25__ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        f: RvalueRef<FnPtr<fn(i32, i32) -> bool>>,
    ) {
        let f = f.as_ptr() as *mut FnPtr<fn(i32, i32) -> bool>;
        (&raw mut (*this).f_).write((*f).move_from());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_not_fn__lambda_at_binders_exceptions_tuples_cpp_38_25__ {
    f_: FnPtr<fn(i32, i32) -> bool>,
}
impl std___cpp2rust_not_fn__lambda_at_binders_exceptions_tuples_cpp_38_25__ {
    pub unsafe fn operator_call_2_int_int(
        this: LvalueRef<Self>,
        args_0: RvalueRef<i32>,
        args_1: RvalueRef<i32>,
    ) -> bool {
        let this = this.as_ptr()
            as *mut std___cpp2rust_not_fn__lambda_at_binders_exceptions_tuples_cpp_38_25__;
        let args_0 = args_0.as_ptr() as *mut i32;
        let args_1 = args_1.as_ptr() as *mut i32;
        return !({
            let _args_1: *mut i32 = args_0;
            let _args_2: *mut i32 = args_1;
            __invoke_18(
                LvalueRef::bind(&mut (*this).f_),
                RvalueRef::bind(_args_1),
                RvalueRef::bind(_args_2),
            )
        });
    }
    pub unsafe fn operator_call_3_int_int(
        this: LvalueRef<Const<Self>>,
        args_0: RvalueRef<i32>,
        args_1: RvalueRef<i32>,
    ) -> bool {
        let this = this.as_ptr()
            as *const std___cpp2rust_not_fn__lambda_at_binders_exceptions_tuples_cpp_38_25__;
        let args_0 = args_0.as_ptr() as *mut i32;
        let args_1 = args_1.as_ptr() as *mut i32;
        return !({
            let _args_1: *mut i32 = args_0;
            let _args_2: *mut i32 = args_1;
            __invoke_19(
                LvalueRef::bind(&(*this).f_),
                RvalueRef::bind(_args_1),
                RvalueRef::bind(_args_2),
            )
        });
    }
}
pub unsafe fn not_fn_219(
    f: RvalueRef<FnPtr<fn(i32, i32) -> bool>>,
) -> std___cpp2rust_not_fn__lambda_at_binders_exceptions_tuples_cpp_38_25__ {
    let f = f.as_ptr() as *mut FnPtr<fn(i32, i32) -> bool>;
    return {
        let mut __v: std___cpp2rust_not_fn__lambda_at_binders_exceptions_tuples_cpp_38_25__ =
            ZeroInitialization::zero_init();
        std___cpp2rust_not_fn__lambda_at_binders_exceptions_tuples_cpp_38_25__::constructor_1_1(
            &raw mut __v,
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind(f),
        );
        __v
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_stdio_buffer_char_ {
    pub __base: std_basic_streambuf_char__std_char_traits_char__,
    file_: *mut ::libc::FILE,
    last_: i32,
}
impl std___cpp2rust_stdio_buffer_char_ {
    const __VTABLE_0: std_basic_streambuf_char__std_char_traits_char___VTable =
        std_basic_streambuf_char__std_char_traits_char___VTable {
            __type: TypeInfo::of::<std___cpp2rust_stdio_buffer_char_>(
                c"St23__cpp2rust_stdio_bufferIcE",
            ),
            __cast: |__this, __type| unsafe {
                let __p = derived_ptr!(__this, std___cpp2rust_stdio_buffer_char_, __base)
                    as *mut std___cpp2rust_stdio_buffer_char_;
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_stdio_buffer_char_>() {
                    return __p.cast();
                }
                ::core::ptr::null_mut()
            },
            __delete: |__this| unsafe {
                let __p = derived_ptr!(__this, std___cpp2rust_stdio_buffer_char_, __base)
                    as *mut std___cpp2rust_stdio_buffer_char_;
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p));
            },
            __destroy: |__this| unsafe {
                let __p = derived_ptr!(__this, std___cpp2rust_stdio_buffer_char_, __base)
                    as *mut std___cpp2rust_stdio_buffer_char_;
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            imbue: |__this, __a0| unsafe {
                std_basic_streambuf_char__std_char_traits_char__::imbue(
                    LvalueRef::bind(
                        __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__
                    ),
                    __a0,
                )
            },
            setbuf: |__this, __a0, __a1| unsafe {
                std_basic_streambuf_char__std_char_traits_char__::setbuf(
                    LvalueRef::bind(
                        __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__
                    ),
                    __a0,
                    __a1,
                )
            },
            seekoff: |__this, __a0, __a1, __a2| unsafe {
                std_basic_streambuf_char__std_char_traits_char__::seekoff(
                    LvalueRef::bind(
                        __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__
                    ),
                    __a0,
                    __a1,
                    __a2,
                )
            },
            seekpos: |__this, __a0, __a1| unsafe {
                std_basic_streambuf_char__std_char_traits_char__::seekpos(
                    LvalueRef::bind(
                        __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__
                    ),
                    __a0,
                    __a1,
                )
            },
            sync: |__this| unsafe {
                std___cpp2rust_stdio_buffer_char_::sync(LvalueRef::bind(derived_ptr!(
                    __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__,
                    std___cpp2rust_stdio_buffer_char_,
                    __base
                )
                    as *mut std___cpp2rust_stdio_buffer_char_))
            },
            showmanyc: |__this| unsafe {
                std_basic_streambuf_char__std_char_traits_char__::showmanyc(LvalueRef::bind(
                    __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__,
                ))
            },
            xsgetn: |__this, __a0, __a1| unsafe {
                std___cpp2rust_stdio_buffer_char_::xsgetn(
                    LvalueRef::bind(derived_ptr!(
                        __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__,
                        std___cpp2rust_stdio_buffer_char_,
                        __base
                    )
                        as *mut std___cpp2rust_stdio_buffer_char_),
                    __a0,
                    __a1,
                )
            },
            underflow: |__this| unsafe {
                std___cpp2rust_stdio_buffer_char_::underflow(LvalueRef::bind(derived_ptr!(
                    __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__,
                    std___cpp2rust_stdio_buffer_char_,
                    __base
                )
                    as *mut std___cpp2rust_stdio_buffer_char_))
            },
            uflow: |__this| unsafe {
                std___cpp2rust_stdio_buffer_char_::uflow(LvalueRef::bind(derived_ptr!(
                    __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__,
                    std___cpp2rust_stdio_buffer_char_,
                    __base
                )
                    as *mut std___cpp2rust_stdio_buffer_char_))
            },
            pbackfail: |__this, __a0| unsafe {
                std___cpp2rust_stdio_buffer_char_::pbackfail(
                    LvalueRef::bind(derived_ptr!(
                        __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__,
                        std___cpp2rust_stdio_buffer_char_,
                        __base
                    )
                        as *mut std___cpp2rust_stdio_buffer_char_),
                    __a0,
                )
            },
            xsputn: |__this, __a0, __a1| unsafe {
                std___cpp2rust_stdio_buffer_char_::xsputn(
                    LvalueRef::bind(derived_ptr!(
                        __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__,
                        std___cpp2rust_stdio_buffer_char_,
                        __base
                    )
                        as *mut std___cpp2rust_stdio_buffer_char_),
                    __a0,
                    __a1,
                )
            },
            overflow: |__this, __a0| unsafe {
                std___cpp2rust_stdio_buffer_char_::overflow(
                    LvalueRef::bind(derived_ptr!(
                        __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__,
                        std___cpp2rust_stdio_buffer_char_,
                        __base
                    )
                        as *mut std___cpp2rust_stdio_buffer_char_),
                    __a0,
                )
            },
        };
    pub unsafe fn sync_virtual(this: LvalueRef<std___cpp2rust_stdio_buffer_char_>) -> i32 {
        std_basic_streambuf_char__std_char_traits_char__::sync_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *mut std___cpp2rust_stdio_buffer_char_,
            __base
        )
            as *mut std_basic_streambuf_char__std_char_traits_char__))
    }
    pub unsafe fn xsgetn_virtual(
        this: LvalueRef<std___cpp2rust_stdio_buffer_char_>,
        __a0: *mut libc::c_char,
        __a1: isize,
    ) -> isize {
        std_basic_streambuf_char__std_char_traits_char__::xsgetn_virtual(
            LvalueRef::bind(base_ptr!(
                this.as_ptr() as *mut std___cpp2rust_stdio_buffer_char_,
                __base
            )
                as *mut std_basic_streambuf_char__std_char_traits_char__),
            __a0,
            __a1,
        )
    }
    pub unsafe fn underflow_virtual(this: LvalueRef<std___cpp2rust_stdio_buffer_char_>) -> i32 {
        std_basic_streambuf_char__std_char_traits_char__::underflow_virtual(LvalueRef::bind(
            base_ptr!(
                this.as_ptr() as *mut std___cpp2rust_stdio_buffer_char_,
                __base
            ) as *mut std_basic_streambuf_char__std_char_traits_char__,
        ))
    }
    pub unsafe fn uflow_virtual(this: LvalueRef<std___cpp2rust_stdio_buffer_char_>) -> i32 {
        std_basic_streambuf_char__std_char_traits_char__::uflow_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *mut std___cpp2rust_stdio_buffer_char_,
            __base
        )
            as *mut std_basic_streambuf_char__std_char_traits_char__))
    }
    pub unsafe fn pbackfail_virtual(
        this: LvalueRef<std___cpp2rust_stdio_buffer_char_>,
        __a0: i32,
    ) -> i32 {
        std_basic_streambuf_char__std_char_traits_char__::pbackfail_virtual(
            LvalueRef::bind(base_ptr!(
                this.as_ptr() as *mut std___cpp2rust_stdio_buffer_char_,
                __base
            )
                as *mut std_basic_streambuf_char__std_char_traits_char__),
            __a0,
        )
    }
    pub unsafe fn xsputn_virtual(
        this: LvalueRef<std___cpp2rust_stdio_buffer_char_>,
        __a0: *const libc::c_char,
        __a1: isize,
    ) -> isize {
        std_basic_streambuf_char__std_char_traits_char__::xsputn_virtual(
            LvalueRef::bind(base_ptr!(
                this.as_ptr() as *mut std___cpp2rust_stdio_buffer_char_,
                __base
            )
                as *mut std_basic_streambuf_char__std_char_traits_char__),
            __a0,
            __a1,
        )
    }
    pub unsafe fn overflow_virtual(
        this: LvalueRef<std___cpp2rust_stdio_buffer_char_>,
        __a0: i32,
    ) -> i32 {
        std_basic_streambuf_char__std_char_traits_char__::overflow_virtual(
            LvalueRef::bind(base_ptr!(
                this.as_ptr() as *mut std___cpp2rust_stdio_buffer_char_,
                __base
            )
                as *mut std_basic_streambuf_char__std_char_traits_char__),
            __a0,
        )
    }
}
impl std___cpp2rust_stdio_buffer_char_ {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_stdio_buffer_char_) {
        let __p = base_ptr!(__p, __base) as *mut std_basic_streambuf_char__std_char_traits_char__;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_stdio_buffer_char_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_stdio_buffer_char_>) {
        let __p = this.as_ptr() as *mut std___cpp2rust_stdio_buffer_char_;
        let __p = base_ptr!(__p, __base) as *mut std_basic_streambuf_char__std_char_traits_char__;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_stdio_buffer_char_ {
    pub unsafe fn constructor_1(this: *mut Self, mut file: *mut ::libc::FILE) {
        std_basic_streambuf_char__std_char_traits_char__::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std___cpp2rust_stdio_buffer_char_::__VTABLE_0));
        (&raw mut (*this).file_).write(file);
        (&raw mut (*this).last_).write(-1_i32);
    }
    unsafe fn sync(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut std___cpp2rust_stdio_buffer_char_;
        return if (libc::fflush((*this).file_)) == (0) {
            0
        } else {
            -1_i32
        };
    }
    unsafe fn xsgetn(this: LvalueRef<Self>, mut chars: *mut libc::c_char, mut n: isize) -> isize {
        let this = this.as_ptr() as *mut std___cpp2rust_stdio_buffer_char_;
        let mut read: isize = (c_fread(
            chars as *mut ::libc::c_void,
            1_usize,
            n as usize,
            (*this).file_,
        )) as isize;
        (*this).last_ = if (read) > (0_isize) {
            ((*chars.offset(((read) - (1_isize)) as isize)) as u8) as i32
        } else {
            -1_i32
        };
        return read;
    }
    unsafe fn underflow(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut std___cpp2rust_stdio_buffer_char_;
        let mut c: i32 = libc::fgetc((*this).file_);
        return if (c) == (-1_i32) {
            -1_i32
        } else {
            libc::ungetc(c, (*this).file_)
        };
    }
    unsafe fn uflow(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut std___cpp2rust_stdio_buffer_char_;
        (*this).last_ = libc::fgetc((*this).file_);
        return (*this).last_;
    }
    unsafe fn pbackfail(this: LvalueRef<Self>, mut c: i32) -> i32 {
        let this = this.as_ptr() as *mut std___cpp2rust_stdio_buffer_char_;
        let mut back: i32 = if (c) == (-1_i32) { (*this).last_ } else { c };
        (*this).last_ = -1_i32;
        return if (back) == (-1_i32) {
            -1_i32
        } else {
            libc::ungetc(back, (*this).file_)
        };
    }
    unsafe fn xsputn(this: LvalueRef<Self>, mut chars: *const libc::c_char, mut n: isize) -> isize {
        let this = this.as_ptr() as *mut std___cpp2rust_stdio_buffer_char_;
        return (c_fwrite(
            chars as *const ::libc::c_void,
            1_usize,
            n as usize,
            (*this).file_,
        )) as isize;
    }
    unsafe fn overflow(this: LvalueRef<Self>, mut c: i32) -> i32 {
        let this = this.as_ptr() as *mut std___cpp2rust_stdio_buffer_char_;
        if (c) == (-1_i32) {
            return if (libc::fflush((*this).file_)) == (0) {
                0
            } else {
                -1_i32
            };
        }
        return libc::fputc(c, (*this).file_);
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_stdio_buffer_char_>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___cpp2rust_stdio_buffer_char_;
        std_basic_streambuf_char__std_char_traits_char__::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std___cpp2rust_stdio_buffer_char_::__VTABLE_0));
        (&raw mut (*this).file_).write((*_a0).file_);
        (&raw mut (*this).last_).write((*_a0).last_);
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_stdio_buffer_char_>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std___cpp2rust_stdio_buffer_char_;
        std_basic_streambuf_char__std_char_traits_char__::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std___cpp2rust_stdio_buffer_char_::__VTABLE_0));
        (&raw mut (*this).file_).write((*_a0).file_);
        (&raw mut (*this).last_).write((*_a0).last_);
    }
}
pub static mut __cpp2rust_cout_buffer_220: std::cell::LazyCell<
    Box<std___cpp2rust_stdio_buffer_char_>,
> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: Box<std___cpp2rust_stdio_buffer_char_> = {
            let mut __v: Box<std___cpp2rust_stdio_buffer_char_> =
                Box::new(ZeroInitialization::zero_init());
            std___cpp2rust_stdio_buffer_char_::constructor_1(&raw mut *__v, c_stdout());
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                &mut **std::cell::LazyCell::force_mut(&mut *&raw mut __cpp2rust_cout_buffer_220),
            ))
        });
        __static
    }
});
pub static mut cout_222: std::cell::LazyCell<Box<std_basic_ostream_char__std_char_traits_char__>> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: Box<std_basic_ostream_char__std_char_traits_char__> = {
                let mut __v: Box<std_basic_ostream_char__std_char_traits_char__> =
                    Box::new(ZeroInitialization::zero_init());
                std_basic_ostream_char__std_char_traits_char__::constructor_1(
                    &raw mut *__v,
                    &mut (*&mut **std::cell::LazyCell::force_mut(
                        &mut *&raw mut __cpp2rust_cout_buffer_220,
                    ))
                        .__base
                        as *mut std_basic_streambuf_char__std_char_traits_char__,
                );
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    &mut **std::cell::LazyCell::force_mut(&mut *&raw mut cout_222),
                ))
            });
            __static
        }
    });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_int_ {
    __empty: EmptyObject,
}
impl std_default_delete_int_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut i32) {
        let this = this.as_ptr() as *const std_default_delete_int_;
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((::std::mem::size_of::<i32>()) > (0_usize), "sizeof(T) > 0");;
        {
            let __p = p;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
impl std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub unsafe fn constructor_4_1(
        this: *mut Self,
        mut p: *mut i32,
        _a1: LvalueRef<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>,
        mut _a2: TrueType,
    ) {
        let _a1 =
            _a1.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_;
        (&raw mut (*this).pointer_).write(p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub pointer_: *mut i32,
}
impl std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut i32) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut i32) {
        let this =
            this.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_;
        let mut deleter: std_default_delete_int_ = <std_default_delete_int_>::default();
        std_default_delete_int_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
    pub unsafe fn __reset(this: LvalueRef<Self>, mut p: *mut i32) {
        let this =
            this.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_;
        let mut old: *mut i32 = (*this).pointer_;
        (*this).pointer_ = p;
        if !((old).is_null()) {
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__destroy(
                LvalueRef::bind(this),
                old,
            );
        }
    }
    pub unsafe fn __assign_8_int_ptr_struct_std_default_delete_int__1(
        this: LvalueRef<Self>,
        mut p: *mut i32,
        _a1: LvalueRef<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>,
    ) {
        let this =
            this.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_;
        let _a1 =
            _a1.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_;
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__reset(
            LvalueRef::bind(this),
            p,
        );
    }
}
impl Default for std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    fn default() -> Self {
        unsafe {
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
                pointer_: std::ptr::null_mut(),
            }
        }
    }
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub unsafe fn construct_1(this: *mut Self) {
        (&raw mut (*this).data_)
            .write(<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>::default());
    }
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub unsafe fn constructor_2_2(this: *mut Self, mut _a0: *mut ::libc::c_void) {
        (&raw mut (*this).data_)
            .write(<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>::default());
    }
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub unsafe fn constructor_3_3(this: *mut Self, mut p: *mut i32) {
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_unique_ptr_int__std_default_delete_int__ {
    data_: std___unique_ptr_data_int_ptr__std_default_delete_int___true_,
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        other: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let other = other.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::constructor_4_1(
            &raw mut (*this).data_,
            std_unique_ptr_int__std_default_delete_int__::release(LvalueRef::bind(
                &raw mut (*other),
            )),
            LvalueRef::bind(&mut (*other).data_),
            TrueType,
        );
    }
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> *mut i32 {
        let this = this.as_ptr() as *const std_unique_ptr_int__std_default_delete_int__;
        return (*this).data_.pointer_;
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_unique_ptr_int__std_default_delete_int__;
        return !(((*this).data_.pointer_).is_null());
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut i32 {
        let this = this.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        let mut p: *mut i32 = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible for std_unique_ptr_int__std_default_delete_int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        if !(((*this).data_.pointer_).is_null()) {
            {
                let _p: *mut i32 = (*this).data_.pointer_;
                std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            };
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl MoveAssignable for std_unique_ptr_int__std_default_delete_int__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        let other = other.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        {
            let __object = &raw mut (*this).data_;
            let _p: *mut i32 = std_unique_ptr_int__std_default_delete_int__::release(
                LvalueRef::bind(&raw mut (*other)),
            );
            let _arg1: *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_ =
                &mut (*other).data_;
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__assign_8_int_ptr_struct_std_default_delete_int__1 ( LvalueRef::bind(__object) , _p , LvalueRef ::bind ( _arg1 ) , )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
pub unsafe fn operator_eq_7(
    a: LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
    b: LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
) -> bool {
    let a = a.as_ptr() as *const std_unique_ptr_int__std_default_delete_int__;
    let b = b.as_ptr() as *const std_unique_ptr_int__std_default_delete_int__;
    return (std_unique_ptr_int__std_default_delete_int__::get(LvalueRef::bind(&raw const (*a))))
        == (std_unique_ptr_int__std_default_delete_int__::get(LvalueRef::bind(&raw const (*b))));
}
pub unsafe fn operator_eq_223(
    p: LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
    mut _a1: *mut ::libc::c_void,
) -> bool {
    let p = p.as_ptr() as *const std_unique_ptr_int__std_default_delete_int__;
    return !(std_unique_ptr_int__std_default_delete_int__::to_bool(LvalueRef::bind(
        &raw const (*p),
    )));
}
pub unsafe fn operator_cmp_224(
    a: LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
    b: LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
) -> libcc2rs::StrongOrdering {
    let a = a.as_ptr() as *const std_unique_ptr_int__std_default_delete_int__;
    let b = b.as_ptr() as *const std_unique_ptr_int__std_default_delete_int__;
    return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
        &(std_unique_ptr_int__std_default_delete_int__::get(LvalueRef::bind(&raw const (*a)))),
        &(std_unique_ptr_int__std_default_delete_int__::get(LvalueRef::bind(&raw const (*b)))),
    ));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___unique_ptr_hash_int__std_default_delete_int___int_ptr__true_ {
    __empty: EmptyObject,
}
impl std___unique_ptr_hash_int__std_default_delete_int___int_ptr__true_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        p: LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
    ) -> usize {
        let this = this.as_ptr()
            as *const std___unique_ptr_hash_int__std_default_delete_int___int_ptr__true_;
        let p = p.as_ptr() as *const std_unique_ptr_int__std_default_delete_int__;
        return {
            temporary!(__tmp_99: std_hash_int_ptr_ = ZeroInitialization::zero_init());
            std_hash_int_ptr_::operator_call(
                LvalueRef::bind(&(*(temporary!(__tmp_99 = <std_hash_int_ptr_>::default())))),
                std_unique_ptr_int__std_default_delete_int__::get(LvalueRef::bind(&raw const (*p))),
            )
        };
    }
}
pub unsafe fn make_unique_225(
    __return: *mut std_unique_ptr_int__std_default_delete_int__,
    args: RvalueRef<i32>,
) {
    let args = args.as_ptr() as *mut i32;
    std_unique_ptr_int__std_default_delete_int__::constructor_3_3(
        __return,
        Box::leak(Box::new(*args)) as *mut i32,
    );
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_shared_ptr_intarrarr_ {
    pointer_: *mut i32,
    block_: *mut std___control_block,
}
impl std_shared_ptr_intarrarr_ {
    pub unsafe fn use_count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.as_ptr() as *const std_shared_ptr_intarrarr_;
        return if ((*this).block_).is_null() {
            0_i64
        } else {
            ::libcc2rs::atomic_load_unsafe(&mut (*(*this).block_).uses as *mut i64)
        };
    }
    pub unsafe fn constructor_17(
        this: *mut Self,
        mut _a0: TrueType,
        mut p: *mut i32,
        mut block: *mut std___control_block,
    ) {
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).block_).write(block);
        std_shared_ptr_intarrarr_::__share_this_44_int(LvalueRef::bind(this), p);
    }
    pub unsafe fn operator_index_32_int(
        this: LvalueRef<Const<Self>>,
        mut i: isize,
    ) -> LvalueRef<i32> {
        let this = this.as_ptr() as *const std_shared_ptr_intarrarr_;
        return LvalueRef::bind(&mut (*(*this).pointer_.offset((i) as isize)));
    }
    unsafe fn __share_43_int_struct_std_integral_constant__Bool__true_(
        this: LvalueRef<Self>,
        mut _a0: *mut i32,
        mut _a1: TrueType,
        mut _a2: i64,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_intarrarr_;
    }
    unsafe fn __share_this_44_int(this: LvalueRef<Self>, mut p: *mut i32) {
        let this = this.as_ptr() as *mut std_shared_ptr_intarrarr_;
        std_shared_ptr_intarrarr_::__share_43_int_struct_std_integral_constant__Bool__true_(
            LvalueRef::bind(this),
            p,
            TrueType,
            0_i64,
        );
    }
}
impl Destructible for std_shared_ptr_intarrarr_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_shared_ptr_intarrarr_;
        std___control_block::release((*this).block_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char__arr2arr_
{
    pointer_: *mut Vec<libc::c_char>,
    block_: *mut std___control_block,
}
impl std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char__arr2arr_ {
    pub unsafe fn constructor_17(
        this: *mut Self,
        mut _a0: TrueType,
        mut p: *mut Vec<libc::c_char>,
        mut block: *mut std___control_block,
    ) {
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).block_).write(block);
        std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char__arr2arr_::__share_this_44_class_std_basic_string_char_ ( LvalueRef::bind(this ) , p , ) ;
    }
    pub unsafe fn operator_index_32_class_std_basic_string_char_(
        this: LvalueRef<Const<Self>>,
        mut i: isize,
    ) -> LvalueRef<Vec<libc::c_char>> {
        let this =  this.as_ptr() as *const std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char__arr2arr_  ;
        return LvalueRef::bind(&mut (*(*this).pointer_.offset((i) as isize)));
    }
    unsafe fn __share_43_class_std_basic_string_char__struct_std_integral_constant__Bool__true_(
        this: LvalueRef<Self>,
        mut _a0: *mut Vec<libc::c_char>,
        mut _a1: TrueType,
        mut _a2: i64,
    ) {
        let this =  this.as_ptr() as *mut std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char__arr2arr_  ;
    }
    unsafe fn __share_this_44_class_std_basic_string_char_(
        this: LvalueRef<Self>,
        mut p: *mut Vec<libc::c_char>,
    ) {
        let this =  this.as_ptr() as *mut std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char__arr2arr_  ;
        std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char__arr2arr_::__share_43_class_std_basic_string_char__struct_std_integral_constant__Bool__true_ ( LvalueRef::bind(this ) , p , TrueType , 0_i64 , ) ;
    }
}
impl Destructible
    for std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char__arr2arr_
{
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this =  this.as_ptr() as *mut std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char__arr2arr_  ;
        std___control_block::release((*this).block_);
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std___control_block {
    pub __vptr: VPtr<std___control_block_VTable>,
    pub uses: i64,
    pub weak_uses: i64,
}
pub struct std___control_block_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std___control_block, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std___control_block),
    pub __destroy: unsafe fn(*mut std___control_block),
    pub dispose: unsafe fn(LvalueRef<std___control_block>),
    pub deleter: unsafe fn(
        LvalueRef<std___control_block>,
        LvalueRef<Const<std_type_info>>,
    ) -> *mut ::libc::c_void,
}
impl std___control_block {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___control_block>(c"St15__control_block"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        dispose: |__this| pure_virtual_call(),
        deleter: |__this, __a0| unsafe {
            std___control_block::deleter(
                LvalueRef::bind(__this.as_ptr() as *mut std___control_block),
                __a0,
            )
        },
    };
    pub unsafe fn dispose_virtual(this: LvalueRef<std___control_block>) {
        let __f = (*(this.as_ptr() as *mut std___control_block))
            .__vptr
            .get()
            .dispose;
        __f(this)
    }
    pub unsafe fn deleter_virtual(
        this: LvalueRef<std___control_block>,
        __a0: LvalueRef<Const<std_type_info>>,
    ) -> *mut ::libc::c_void {
        let __f = (*(this.as_ptr() as *mut std___control_block))
            .__vptr
            .get()
            .deleter;
        __f(this, __a0)
    }
}
impl std___control_block {
    unsafe fn delete_virtual(__p: *mut std___control_block) {
        let __p = __p as *mut std___control_block;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___control_block {
    unsafe fn destroy_virtual(this: LvalueRef<std___control_block>) {
        let __p = this.as_ptr() as *mut std___control_block;
        let __p = __p as *mut std___control_block;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___control_block {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std___control_block::__VTABLE_0));
        (&raw mut (*this).uses).write(1_i64);
        (&raw mut (*this).weak_uses).write(1_i64);
    }
    pub unsafe fn deleter(
        this: LvalueRef<Self>,
        _a0: LvalueRef<Const<std_type_info>>,
    ) -> *mut ::libc::c_void {
        let this = this.as_ptr() as *mut std___control_block;
        let _a0 = _a0.as_ptr() as *const std_type_info;
        return std::ptr::null_mut();
    }
    pub unsafe fn acquire(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            {
                let __p = &mut (*block).uses as *mut i64;
                let __a = 1_i64;
                ::libcc2rs::atomic_update_unsafe(__p, |__v: i64| __v.wrapping_add(__a));
            };
        }
    }
    pub unsafe fn acquire_used(mut block: *mut std___control_block) -> bool {
        if (block).is_null() {
            return false;
        }
        let mut uses: i64 = ::libcc2rs::atomic_load_unsafe(&mut (*block).uses as *mut i64);
        'loop_: while (uses) != (0_i64) {
            if ::libcc2rs::atomic_compare_exchange_unsafe(
                &mut (*block).uses as *mut i64,
                &mut uses as *mut i64,
                (uses) + (1_i64),
            ) {
                return true;
            }
        }
        return false;
    }
    pub unsafe fn release(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            if ({
                let __p = &mut (*block).uses as *mut i64;
                let __a = 1_i64;
                ::libcc2rs::atomic_update_unsafe(__p, |__v: i64| __v.wrapping_sub(__a)).1
            }) == (0_i64)
            {
                std___control_block::dispose_virtual(LvalueRef::bind(&raw mut (*block)));
                std___control_block::release_weak(block);
            }
        }
    }
    pub unsafe fn acquire_weak(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            {
                let __p = &mut (*block).weak_uses as *mut i64;
                let __a = 1_i64;
                ::libcc2rs::atomic_update_unsafe(__p, |__v: i64| __v.wrapping_add(__a));
            };
        }
    }
    pub unsafe fn release_weak(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            if ({
                let __p = &mut (*block).weak_uses as *mut i64;
                let __a = 1_i64;
                ::libcc2rs::atomic_update_unsafe(__p, |__v: i64| __v.wrapping_sub(__a)).1
            }) == (0_i64)
            {
                {
                    let __p = block;
                    if !__p.is_null() {
                        let __p = __p as *mut std___control_block;
                        let __f = (*__p).__vptr.get().__delete;
                        __f(__p);
                    }
                };
            }
        }
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___control_block>>) {
        let _a0 = _a0.as_ptr() as *const std___control_block;
        (&raw mut (*this).__vptr).write(VPtr::new(&std___control_block::__VTABLE_0));
        (&raw mut (*this).uses).write((*_a0).uses);
        (&raw mut (*this).weak_uses).write((*_a0).weak_uses);
    }
}
impl Destructible for std___control_block {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___control_block;
        (&raw mut (*this).__vptr).write(VPtr::new(&std___control_block::__VTABLE_0));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
pub unsafe fn __destroy_shared_226(allocator: LvalueRef<CxxAllocator<i32>>, mut p: *mut i32) {
    let _noexcept = ::libcc2rs::NoExcept::new();
    let allocator = allocator.as_ptr() as *mut CxxAllocator<i32>;
    {
        {
            allocator_traits_destroy_227(LvalueRef::bind(allocator), p);
        }
    }
}
pub unsafe fn __destroy_shared_228(
    allocator: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut p: *mut Vec<libc::c_char>,
) {
    let _noexcept = ::libcc2rs::NoExcept::new();
    let allocator = allocator.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    {
        {
            allocator_traits_destroy_229(LvalueRef::bind(allocator), p);
        }
    }
}
pub unsafe fn __construct_shared_230(
    allocator: LvalueRef<CxxAllocator<i32>>,
    mut p: *mut i32,
    args: LvalueRef<Const<i32>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<i32>;
    let args = args.as_ptr() as *const i32;
    {
        allocator_traits_construct_231(LvalueRef::bind(allocator), p, LvalueRef::bind(args));
    }
}
pub unsafe fn __construct_shared_232(
    allocator: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut p: *mut Vec<libc::c_char>,
    args: LvalueRef<Const<Vec<libc::c_char>>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    let args = args.as_ptr() as *const Vec<libc::c_char>;
    {
        allocator_traits_construct_233(LvalueRef::bind(allocator), p, LvalueRef::bind(args));
    }
}
impl std___allocated_block_int__std_allocator_int___std___value_initialize_ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
        mut size: usize,
        args: LvalueRef<Const<i32>>,
    ) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
        let args = args.as_ptr() as *const i32;
        std___control_block::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___allocated_block_int__std_allocator_int___std___value_initialize_::__VTABLE_0,
        ));
        (&raw mut (*this).allocator_).write(Default::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
            }
        });
        (&raw mut (*this).pointer_).write(allocator_traits_allocate_234(
            LvalueRef::bind(&mut (*this).allocator_),
            (size).wrapping_mul(1 as usize),
        ));
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).capacity_).write(size);
        match ::libcc2rs::catch::<()>(&["..."], || unsafe {
            'loop_: while ((*this).size_) < (size) {
                'for_body: {
                    {
                        let _allocator: *mut CxxAllocator<i32> = &mut (*this).allocator_;
                        let _p: *mut i32  = std___allocated_block_int__std_allocator_int___std___value_initialize_::get ( LvalueRef::bind(( this ) .cast_const() ) , ) . offset ( ( ( * this ) . size_ ) as isize ) ;
                        __construct_shared_230(
                            LvalueRef::bind(_allocator),
                            _p,
                            LvalueRef::bind(args),
                        )
                    };
                }
                (*this).size_.prefix_inc();
            }
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                std___allocated_block_int__std_allocator_int___std___value_initialize_::clear(
                    LvalueRef::bind(this),
                );
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
    }
}
static mut units_235: std::cell::LazyCell<usize> = std::cell::LazyCell::new(|| unsafe {
    (::std::mem::size_of::<i32>() as usize).wrapping_div(::std::mem::size_of::<i32>() as usize)
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___allocated_block_int__std_allocator_int___std___value_initialize_ {
    pub __base: std___control_block,
    allocator_: CxxAllocator<i32>,
    pointer_: *mut i32,
    size_: usize,
    capacity_: usize,
}
impl std___allocated_block_int__std_allocator_int___std___value_initialize_ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<
            std___allocated_block_int__std_allocator_int___std___value_initialize_,
        >(c"St17__allocated_blockIiSaIiESt18__value_initializeE"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(
                __this,
                std___allocated_block_int__std_allocator_int___std___value_initialize_,
                __base
            )
                as *mut std___allocated_block_int__std_allocator_int___std___value_initialize_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<
                    std___allocated_block_int__std_allocator_int___std___value_initialize_,
                >()
            {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(
                __this,
                std___allocated_block_int__std_allocator_int___std___value_initialize_,
                __base
            )
                as *mut std___allocated_block_int__std_allocator_int___std___value_initialize_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(
                __this,
                std___allocated_block_int__std_allocator_int___std___value_initialize_,
                __base
            )
                as *mut std___allocated_block_int__std_allocator_int___std___value_initialize_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| unsafe {
            std___allocated_block_int__std_allocator_int___std___value_initialize_::dispose(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std___control_block  , std___allocated_block_int__std_allocator_int___std___value_initialize_, __base) as *mut std___allocated_block_int__std_allocator_int___std___value_initialize_  ), )
        },
        deleter: |__this, __a0| unsafe {
            std___control_block::deleter(
                LvalueRef::bind(__this.as_ptr() as *mut std___control_block),
                __a0,
            )
        },
    };
    pub unsafe fn dispose_virtual(
        this: LvalueRef<std___allocated_block_int__std_allocator_int___std___value_initialize_>,
    ) {
        std___control_block::dispose_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr()
                as *mut std___allocated_block_int__std_allocator_int___std___value_initialize_,
            __base
        ) as *mut std___control_block))
    }
}
impl std___allocated_block_int__std_allocator_int___std___value_initialize_ {
    unsafe fn delete_virtual(
        __p: *mut std___allocated_block_int__std_allocator_int___std___value_initialize_,
    ) {
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___allocated_block_int__std_allocator_int___std___value_initialize_ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std___allocated_block_int__std_allocator_int___std___value_initialize_>,
    ) {
        let __p = this.as_ptr()
            as *mut std___allocated_block_int__std_allocator_int___std___value_initialize_;
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___allocated_block_int__std_allocator_int___std___value_initialize_ {
    pub unsafe fn dispose(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std___allocated_block_int__std_allocator_int___std___value_initialize_;
        std___allocated_block_int__std_allocator_int___std___value_initialize_::clear(
            LvalueRef::bind(this),
        );
    }
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> *mut i32 {
        let this = this.as_ptr()
            as *const std___allocated_block_int__std_allocator_int___std___value_initialize_;
        {
            return std___allocated_block_int__std_allocator_int___std___value_initialize_::__address_5_int ( ( * this ) . pointer_ , ) ;
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn clear(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr()
            as *mut std___allocated_block_int__std_allocator_int___std___value_initialize_;
        'loop_: while ((*this).size_) > (0_usize) {
            (*this).size_.prefix_dec();
            {
                let _allocator: *mut CxxAllocator<i32> = &mut (*this).allocator_;
                let _p: *mut i32 =
                    std___allocated_block_int__std_allocator_int___std___value_initialize_::get(
                        LvalueRef::bind((this).cast_const()),
                    )
                    .offset(((*this).size_) as isize);
                __destroy_shared_226(LvalueRef::bind(_allocator), _p)
            };
        }
        ({
            let _allocator: *mut CxxAllocator<i32> = &mut (*this).allocator_;
            let _pointer: *mut i32 = (*this).pointer_;
            let _size: usize = ((*this).capacity_).wrapping_mul(1 as usize);
            allocator_traits_deallocate_236(LvalueRef::bind(_allocator), _pointer, _size)
        });
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<
            Const<std___allocated_block_int__std_allocator_int___std___value_initialize_>,
        >,
    ) {
        let _a0 = _a0.as_ptr()
            as *const std___allocated_block_int__std_allocator_int___std___value_initialize_;
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___allocated_block_int__std_allocator_int___std___value_initialize_::__VTABLE_0,
        ));
        (&raw mut (*this).allocator_).write(Default::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
            }
        });
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
        (&raw mut (*this).size_).write((*_a0).size_);
        (&raw mut (*this).capacity_).write((*_a0).capacity_);
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std___allocated_block_int__std_allocator_int___std___value_initialize_>,
    ) {
        let _a0 = _a0.as_ptr()
            as *mut std___allocated_block_int__std_allocator_int___std___value_initialize_;
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___allocated_block_int__std_allocator_int___std___value_initialize_::__VTABLE_0,
        ));
        (&raw mut (*this).allocator_).write(Default::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
            }
        });
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
        (&raw mut (*this).size_).write((*_a0).size_);
        (&raw mut (*this).capacity_).write((*_a0).capacity_);
    }
    unsafe fn __address_5_int(mut pointer: *mut i32) -> *mut i32 {
        return pointer;
    }
}
impl std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_ { pub unsafe fn constructor_1_1(this: *mut Self, allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>> >>, mut size: usize , args: LvalueRef<Const<Vec<libc::c_char> >>, ) { let allocator =  allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>  ; let args =  args.as_ptr() as *const Vec<libc::c_char>  ; std___control_block::constructor_1(&raw mut (*this).__base) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_::__VTABLE_0)); (&raw mut (*this).allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); (&raw mut (*this).pointer_).write(allocator_traits_allocate_237 ( LvalueRef ::bind ( & mut ( * this ) . allocator_ ) , ( size ) . wrapping_mul (  1 as usize   ) , ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).capacity_).write(size ); match ::libcc2rs::catch::<()>(&["...", ], || unsafe { 'loop_: while   ( ( * this ) . size_ ) < ( size )   { 'for_body: {   { let _allocator: *mut CxxAllocator<Vec<libc::c_char>>  = & mut ( * this ) . allocator_ ; let _p: *mut Vec<libc::c_char>  = std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_::get ( LvalueRef::bind(( this ) .cast_const() ) , ) . offset ( ( ( * this ) . size_ ) as isize ) ; __construct_shared_232 ( LvalueRef ::bind ( _allocator ) , _p , LvalueRef ::bind ( args ) , ) }   ;
} ( * this ) . size_ .prefix_inc() ;
} ; ::libcc2rs::Flow::Next }) { Ok(::libcc2rs::Flow::Next) => {} Err(__caught) => { { std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_::clear ( LvalueRef::bind(this ) , ) ;
::libcc2rs::rethrow() ;
} } _ => unreachable!(), } ;
} }
static mut units_238: std::cell::LazyCell<usize> = std::cell::LazyCell::new(|| unsafe {
    (::std::mem::size_of::<Vec<libc::c_char>>() as usize)
        .wrapping_div(::std::mem::size_of::<Vec<libc::c_char>>() as usize)
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_
{
    pub __base: std___control_block,
    allocator_: CxxAllocator<Vec<libc::c_char>>,
    pointer_: *mut Vec<libc::c_char>,
    size_: usize,
    capacity_: usize,
}
impl std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_ { const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {__type: TypeInfo::of::<std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_>(c"St17__allocated_blockINSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEESaIS5_ESt18__value_initializeE"),__cast: |__this, __type| unsafe { let __p =  derived_ptr!(__this, std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_, __base) as *mut std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_  ; if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_>() { return __p.cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p =  derived_ptr!(__this, std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_, __base) as *mut std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)); ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p =  derived_ptr!(__this, std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_, __base) as *mut std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },dispose: |__this, | unsafe { std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_::dispose(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std___control_block  , std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_, __base) as *mut std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_  ), ) },deleter: |__this, __a0,| unsafe { std___control_block::deleter(LvalueRef::bind( __this.as_ptr() as *mut std___control_block  ), __a0,) },}; pub unsafe fn dispose_virtual(this: LvalueRef<std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_>, ) { std___control_block::dispose_virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *mut std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_  , __base) as *mut std___control_block  ), ) } }
impl std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_ { unsafe fn delete_virtual(__p: *mut std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_ ) { let __p =  base_ptr!(__p, __base) as *mut std___control_block  ; let __f = (*__p).__vptr.get().__delete; __f(__p); } }
impl std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_ { unsafe fn destroy_virtual(this: LvalueRef<std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_>) { let __p =  this.as_ptr() as *mut std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_  ; let __p =  base_ptr!(__p, __base) as *mut std___control_block  ; let __f = (*__p).__vptr.get().__destroy; __f(__p); } }
impl std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_ { pub unsafe fn dispose ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_  ; std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_::clear ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn get ( this: LvalueRef<Const<Self>> , ) -> *mut Vec<libc::c_char> { let this =  this.as_ptr() as *const std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_  ; { return std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_::__address_5_class_std_basic_string_char_ ( ( * this ) . pointer_ , ) ;
} panic!("ub: non-void function does not return a value") } unsafe fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_  ; 'loop_: while   ( ( * this ) . size_ ) > ( 0_usize )   { ( * this ) . size_ .prefix_dec() ;
  { let _allocator: *mut CxxAllocator<Vec<libc::c_char>>  = & mut ( * this ) . allocator_ ; let _p: *mut Vec<libc::c_char>  = std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_::get ( LvalueRef::bind(( this ) .cast_const() ) , ) . offset ( ( ( * this ) . size_ ) as isize ) ; __destroy_shared_228 ( LvalueRef ::bind ( _allocator ) , _p , ) }   ;
} ( { let _allocator: *mut CxxAllocator<Vec<libc::c_char>>  = & mut ( * this ) . allocator_ ; let _pointer: *mut Vec<libc::c_char>  = ( * this ) . pointer_ ; let _size: usize  = ( ( * this ) . capacity_ ) . wrapping_mul (  1 as usize   ) ; allocator_traits_deallocate_239 ( LvalueRef ::bind ( _allocator ) , _pointer , _size , ) } ) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_ >>, ) { let _a0 =  _a0.as_ptr() as *const std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_  ; std___control_block::constructor_3(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_::__VTABLE_0)); (&raw mut (*this).allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); (&raw mut (*this).pointer_).write(( * _a0 ) . pointer_ ); (&raw mut (*this).size_).write(( * _a0 ) . size_ ); (&raw mut (*this).capacity_).write(( * _a0 ) . capacity_ ); } pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_ >, ) { let _a0 =  _a0.as_ptr() as *mut std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_  ; std___control_block::constructor_3(&raw mut (*this).__base, LvalueRef::bind(& mut ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_::__VTABLE_0)); (&raw mut (*this).allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); (&raw mut (*this).pointer_).write(( * _a0 ) . pointer_ ); (&raw mut (*this).size_).write(( * _a0 ) . size_ ); (&raw mut (*this).capacity_).write(( * _a0 ) . capacity_ ); } unsafe fn __address_5_class_std_basic_string_char_ ( mut pointer : *mut Vec<libc::c_char> , ) -> *mut Vec<libc::c_char> { return pointer ;
} }
pub unsafe fn __allocate_shared_array_240(
    __return: *mut std_shared_ptr_intarrarr_,
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    mut size: usize,
    args: LvalueRef<Const<i32>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    let args = args.as_ptr() as *const i32;
    let mut block: *mut std___allocated_block_int__std_allocator_int___std___value_initialize_ = {
        temporary!(__tmp_100: CxxAllocator<i32> = ZeroInitialization::zero_init());
        {
            let __p: *mut std___allocated_block_int__std_allocator_int___std___value_initialize_  = Box::leak(Box::new(<std___allocated_block_int__std_allocator_int___std___value_initialize_ >::zero_init()));
            std___allocated_block_int__std_allocator_int___std___value_initialize_::constructor_1_1(
                __p,
                LvalueRef::bind(temporary!(__tmp_100 = Default::default())),
                size,
                LvalueRef::bind(args),
            );
            __p
        }
    };
    std_shared_ptr_intarrarr_::constructor_17(
        __return,
        TrueType,
        std___allocated_block_int__std_allocator_int___std___value_initialize_::get(
            LvalueRef::bind(&raw const (*(block).cast_const())),
        ),
        base_ptr!(block, __base) as *mut std___control_block,
    );
    return;
}
pub unsafe fn __allocate_shared_array_241(
    __return: *mut std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char__arr2arr_,
    allocator: LvalueRef<Const<CxxAllocator<()>>>,
    mut size: usize,
    args: LvalueRef<Const<Vec<libc::c_char>>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<()>;
    let args = args.as_ptr() as *const Vec<libc::c_char>;
    let mut block : *mut std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_ = { temporary!(__tmp_101: CxxAllocator<Vec<libc::c_char>> = ZeroInitialization::zero_init());{ let __p: *mut std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_  = Box::leak(Box::new(<std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_ >::zero_init())); std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_::constructor_1_1(__p, LvalueRef::bind(temporary!(__tmp_101 = Default::default() ) ), size , LvalueRef::bind(args )) ;
__p } } ;
    std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char__arr2arr_::constructor_17(__return, TrueType , std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_::get ( LvalueRef::bind(&raw const ( * ( block ) .cast_const() ) ) , ) ,  base_ptr!(block , __base) as *mut std___control_block   ) ;
    return;
}
pub unsafe fn make_shared_242(
    __return: *mut std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char__arr2arr_,
    value: LvalueRef<Const<Vec<libc::c_char>>>,
) {
    let value = value.as_ptr() as *const Vec<libc::c_char>;
    {
        temporary!(__tmp_102: CxxAllocator<()> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_102 = CxxAllocator::zero_init());
            __allocate_shared_array_241(
                __return,
                LvalueRef::bind(&mut __tmp_102),
                2 as usize,
                LvalueRef::bind(value),
            )
        }
    };
    return;
}
pub unsafe fn allocate_shared_243(
    __return: *mut std_shared_ptr_intarrarr_,
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    mut size: usize,
    value: LvalueRef<Const<i32>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    let value = value.as_ptr() as *const i32;
    __allocate_shared_array_240(
        __return,
        LvalueRef::bind(allocator),
        size,
        LvalueRef::bind(value),
    );
    return;
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
pub struct std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__ {
    pub __base: std_basic_streambuf_char__std_char_traits_char__,
    mode_: std__Ios_Openmode,
    buffer_: *mut libc::c_char,
    size_: usize,
    data_: CxxVector<libc::c_char>,
    allocator_: CxxAllocator<libc::c_char>,
}
impl std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__ {
    const __VTABLE_0: std_basic_streambuf_char__std_char_traits_char___VTable =
        std_basic_streambuf_char__std_char_traits_char___VTable {
            __type: TypeInfo::of::<
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__,
            >(c"NSt7__cxx1115basic_stringbufIcSt11char_traitsIcESaIcEEE"),
            __cast: |__this, __type| unsafe {
                let __p = derived_ptr!(
                    __this,
                    std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__,
                    __base
                )
                    as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__;
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                if __type
                    == ::std::any::TypeId::of::<
                        std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__,
                    >()
                {
                    return __p.cast();
                }
                ::core::ptr::null_mut()
            },
            __delete: |__this| unsafe {
                let __p = derived_ptr!(
                    __this,
                    std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__,
                    __base
                )
                    as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__;
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p));
            },
            __destroy: |__this| unsafe {
                let __p = derived_ptr!(
                    __this,
                    std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__,
                    __base
                )
                    as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__;
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            imbue: |__this, __a0| unsafe {
                std_basic_streambuf_char__std_char_traits_char__::imbue(
                    LvalueRef::bind(
                        __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__
                    ),
                    __a0,
                )
            },
            setbuf: |__this, __a0, __a1| unsafe {
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::setbuf(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__  , std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__, __base) as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__  ), __a0,__a1,)
            },
            seekoff: |__this, __a0, __a1, __a2| unsafe {
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::seekoff(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__  , std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__, __base) as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__  ), __a0,__a1,__a2,)
            },
            seekpos: |__this, __a0, __a1| unsafe {
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::seekpos(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__  , std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__, __base) as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__  ), __a0,__a1,)
            },
            sync: |__this| unsafe {
                std_basic_streambuf_char__std_char_traits_char__::sync(LvalueRef::bind(
                    __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__,
                ))
            },
            showmanyc: |__this| unsafe {
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::showmanyc(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__  , std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__, __base) as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__  ), )
            },
            xsgetn: |__this, __a0, __a1| unsafe {
                std_basic_streambuf_char__std_char_traits_char__::xsgetn(
                    LvalueRef::bind(
                        __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__
                    ),
                    __a0,
                    __a1,
                )
            },
            underflow: |__this| unsafe {
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::underflow(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__  , std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__, __base) as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__  ), )
            },
            uflow: |__this| unsafe {
                std_basic_streambuf_char__std_char_traits_char__::uflow(LvalueRef::bind(
                    __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__,
                ))
            },
            pbackfail: |__this, __a0| unsafe {
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::pbackfail(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__  , std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__, __base) as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__  ), __a0,)
            },
            xsputn: |__this, __a0, __a1| unsafe {
                std_basic_streambuf_char__std_char_traits_char__::xsputn(
                    LvalueRef::bind(
                        __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__
                    ),
                    __a0,
                    __a1,
                )
            },
            overflow: |__this, __a0| unsafe {
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::overflow(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__  , std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__, __base) as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__  ), __a0,)
            },
        };
    pub unsafe fn underflow_virtual(
        this: LvalueRef<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__>,
    ) -> i32 {
        std_basic_streambuf_char__std_char_traits_char__::underflow_virtual(LvalueRef::bind(
            base_ptr!(
                this.as_ptr()
                    as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__,
                __base
            ) as *mut std_basic_streambuf_char__std_char_traits_char__,
        ))
    }
    pub unsafe fn showmanyc_virtual(
        this: LvalueRef<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__>,
    ) -> isize {
        std_basic_streambuf_char__std_char_traits_char__::showmanyc_virtual(LvalueRef::bind(
            base_ptr!(
                this.as_ptr()
                    as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__,
                __base
            ) as *mut std_basic_streambuf_char__std_char_traits_char__,
        ))
    }
    pub unsafe fn pbackfail_virtual(
        this: LvalueRef<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__>,
        __a0: i32,
    ) -> i32 {
        std_basic_streambuf_char__std_char_traits_char__::pbackfail_virtual(
            LvalueRef::bind(base_ptr!(
                this.as_ptr()
                    as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__,
                __base
            )
                as *mut std_basic_streambuf_char__std_char_traits_char__),
            __a0,
        )
    }
    pub unsafe fn overflow_virtual(
        this: LvalueRef<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__>,
        __a0: i32,
    ) -> i32 {
        std_basic_streambuf_char__std_char_traits_char__::overflow_virtual(
            LvalueRef::bind(base_ptr!(
                this.as_ptr()
                    as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__,
                __base
            )
                as *mut std_basic_streambuf_char__std_char_traits_char__),
            __a0,
        )
    }
    pub unsafe fn setbuf_virtual(
        this: LvalueRef<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__>,
        __a0: *mut libc::c_char,
        __a1: isize,
    ) -> *mut std_basic_streambuf_char__std_char_traits_char__ {
        std_basic_streambuf_char__std_char_traits_char__::setbuf_virtual(
            LvalueRef::bind(base_ptr!(
                this.as_ptr()
                    as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__,
                __base
            )
                as *mut std_basic_streambuf_char__std_char_traits_char__),
            __a0,
            __a1,
        )
    }
    pub unsafe fn seekoff_virtual(
        this: LvalueRef<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__>,
        __a0: i64,
        __a1: std__Ios_Seekdir,
        __a2: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        std_basic_streambuf_char__std_char_traits_char__::seekoff_virtual(
            LvalueRef::bind(base_ptr!(
                this.as_ptr()
                    as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__,
                __base
            )
                as *mut std_basic_streambuf_char__std_char_traits_char__),
            __a0,
            __a1,
            __a2,
        )
    }
    pub unsafe fn seekpos_virtual(
        this: LvalueRef<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__>,
        __a0: std_fpos___mbstate_t_,
        __a1: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        std_basic_streambuf_char__std_char_traits_char__::seekpos_virtual(
            LvalueRef::bind(base_ptr!(
                this.as_ptr()
                    as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__,
                __base
            )
                as *mut std_basic_streambuf_char__std_char_traits_char__),
            __a0,
            __a1,
        )
    }
}
impl std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__ {
    unsafe fn delete_virtual(
        __p: *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__,
    ) {
        let __p = base_ptr!(__p, __base) as *mut std_basic_streambuf_char__std_char_traits_char__;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__>,
    ) {
        let __p = this.as_ptr()
            as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__;
        let __p = base_ptr!(__p, __base) as *mut std_basic_streambuf_char__std_char_traits_char__;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__ {
    pub unsafe fn constructor_3(
        this: *mut Self,
        text: LvalueRef<Const<Vec<libc::c_char>>>,
        mut mode: std__Ios_Openmode,
    ) {
        let text = text.as_ptr() as *const Vec<libc::c_char>;
        std_basic_streambuf_char__std_char_traits_char__::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__VTABLE_0,
        ));
        (&raw mut (*this).mode_).write(mode);
        (&raw mut (*this).buffer_).write(std::ptr::null_mut());
        (&raw mut (*this).size_).write(0_usize);
        Constructor::construct(&raw mut (*this).data_, ());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).data_));
            }
        });
        basic_string_get_allocator_244(&raw mut (*this).allocator_, LvalueRef::bind(text));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
            }
        });
        {
            let _chars: *const libc::c_char = (*text).as_ptr();
            let _n: usize = (*text).len() - 1;
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__set(
                LvalueRef::bind(this),
                _chars,
                _n,
            )
        };
    }
    unsafe fn underflow(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr()
            as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__;
        if !(std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__has(
            LvalueRef::bind((this).cast_const()),
            8 as std__Ios_Openmode,
        )) {
            return char_traits_eof_161() as i32;
        }
        std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__update(
            LvalueRef::bind(this),
        );
        if (std_basic_streambuf_char__std_char_traits_char__::gptr(LvalueRef::bind(
            &raw const (*this).__base,
        ))) == (std_basic_streambuf_char__std_char_traits_char__::egptr(LvalueRef::bind(
            &raw const (*this).__base,
        ))) {
            return char_traits_eof_161() as i32;
        }
        return char_traits_to_int_type_163(LvalueRef::bind(
            &(*std_basic_streambuf_char__std_char_traits_char__::gptr(LvalueRef::bind(
                &raw const (*this).__base,
            ))),
        )) as i32;
    }
    unsafe fn showmanyc(this: LvalueRef<Self>) -> isize {
        let this = this.as_ptr()
            as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__;
        if !(std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__has(
            LvalueRef::bind((this).cast_const()),
            8 as std__Ios_Openmode,
        )) {
            return -1_i32 as isize;
        }
        std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__update(
            LvalueRef::bind(this),
        );
        return ((std_basic_streambuf_char__std_char_traits_char__::egptr(LvalueRef::bind(
            &raw const (*this).__base,
        )) as usize)
            .wrapping_sub(
                std_basic_streambuf_char__std_char_traits_char__::gptr(LvalueRef::bind(
                    &raw const (*this).__base,
                )) as usize,
            )
            .cast_signed()
            / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64 as isize;
    }
    unsafe fn pbackfail(this: LvalueRef<Self>, mut c: i32) -> i32 {
        let this = this.as_ptr()
            as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__;
        if (std_basic_streambuf_char__std_char_traits_char__::eback(LvalueRef::bind(
            &raw const (*this).__base,
        ))) == (std_basic_streambuf_char__std_char_traits_char__::gptr(LvalueRef::bind(
            &raw const (*this).__base,
        ))) {
            return char_traits_eof_161() as i32;
        }
        if {
            temporary!(__tmp_103: i32 = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_103 = char_traits_eof_161() as i32);
                char_traits_eq_int_type_162(LvalueRef::bind(&c), LvalueRef::bind(&mut __tmp_103))
            }
        } {
            std_basic_streambuf_char__std_char_traits_char__::gbump(
                LvalueRef::bind(&raw mut (*this).__base),
                -1_i32,
            );
            return char_traits_not_eof_245(LvalueRef::bind(&c)) as i32;
        }
        let mut same: bool = {
            temporary!(__tmp_104: libc::c_char = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_104 = char_traits_to_char_type_165(LvalueRef::bind(&c),) as libc::c_char
                );
                char_traits_eq_197(
                    LvalueRef::bind(&mut __tmp_104),
                    LvalueRef::bind(
                        &(*std_basic_streambuf_char__std_char_traits_char__::gptr(
                            LvalueRef::bind(&raw const (*this).__base),
                        )
                        .offset((-1_i32) as isize)),
                    ),
                )
            }
        };
        if (!(same))
            && (!(std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__has(
                LvalueRef::bind((this).cast_const()),
                16 as std__Ios_Openmode,
            )))
        {
            return char_traits_eof_161() as i32;
        }
        std_basic_streambuf_char__std_char_traits_char__::gbump(
            LvalueRef::bind(&raw mut (*this).__base),
            -1_i32,
        );
        if !(same) {
            (*std_basic_streambuf_char__std_char_traits_char__::gptr(LvalueRef::bind(
                &raw const (*this).__base,
            ))) = char_traits_to_char_type_165(LvalueRef::bind(&c)) as libc::c_char;
        }
        return c;
    }
    unsafe fn overflow(this: LvalueRef<Self>, mut c: i32) -> i32 {
        let this = this.as_ptr()
            as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__;
        if !(std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__has(
            LvalueRef::bind((this).cast_const()),
            16 as std__Ios_Openmode,
        )) {
            return char_traits_eof_161() as i32;
        }
        if {
            temporary!(__tmp_105: i32 = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_105 = char_traits_eof_161() as i32);
                char_traits_eq_int_type_162(LvalueRef::bind(&c), LvalueRef::bind(&mut __tmp_105))
            }
        } {
            return char_traits_not_eof_245(LvalueRef::bind(&c)) as i32;
        }
        let mut grows: bool = (std_basic_streambuf_char__std_char_traits_char__::pptr(
            LvalueRef::bind(&raw const (*this).__base),
        )) == (std_basic_streambuf_char__std_char_traits_char__::epptr(
            LvalueRef::bind(&raw const (*this).__base),
        ));
        if grows {
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__update(
                LvalueRef::bind(this),
            );
            let mut read: usize = {
                let _begin: *const libc::c_char =
                    (std_basic_streambuf_char__std_char_traits_char__::eback(LvalueRef::bind(
                        &raw const (*this).__base,
                    )))
                    .cast_const();
                let _next: *const libc::c_char =
                    (std_basic_streambuf_char__std_char_traits_char__::gptr(LvalueRef::bind(
                        &raw const (*this).__base,
                    )))
                    .cast_const();
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__offset(
                    _begin, _next,
                )
            };
            let mut written: usize = {
                let _begin: *const libc::c_char =
                    (std_basic_streambuf_char__std_char_traits_char__::pbase(LvalueRef::bind(
                        &raw const (*this).__base,
                    )))
                    .cast_const();
                let _next: *const libc::c_char =
                    (std_basic_streambuf_char__std_char_traits_char__::pptr(LvalueRef::bind(
                        &raw const (*this).__base,
                    )))
                    .cast_const();
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__offset(
                    _begin, _next,
                )
            };
            if !(((*this).buffer_).is_null()) {
                {
                    temporary!(__tmp_106: *mut libc::c_char = ZeroInitialization::zero_init());
                    CxxVector::assign_iterators(
                        (&mut (*this).data_).bind_lvalue(),
                        (temporary!(__tmp_106 = (*this).buffer_)).bind_parameter_object(),
                        (&mut ((*this).buffer_.offset(((*this).size_) as isize)))
                            .bind_parameter_object(),
                    )
                };
                (*this).buffer_ = std::ptr::null_mut();
            }
            ({
                let _self_: *mut CxxVector<libc::c_char> = &mut (*this).data_;
                let _n: usize = if (((*this).data_).size()) < (256_usize) {
                    512_usize
                } else {
                    (2_usize).wrapping_mul(((*this).data_).size())
                };
                throwing_vector_resize_246(LvalueRef::bind(_self_), _n)
            });
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__set_pointers(
                LvalueRef::bind(this),
                read,
                written,
            );
        }
        (*std_basic_streambuf_char__std_char_traits_char__::pptr(LvalueRef::bind(
            &raw const (*this).__base,
        ))) = char_traits_to_char_type_165(LvalueRef::bind(&c)) as libc::c_char;
        std_basic_streambuf_char__std_char_traits_char__::pbump(
            LvalueRef::bind(&raw mut (*this).__base),
            1,
        );
        if grows {
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__update(
                LvalueRef::bind(this),
            );
        }
        return c;
    }
    unsafe fn setbuf(
        this: LvalueRef<Self>,
        mut chars: *mut libc::c_char,
        mut n: isize,
    ) -> *mut std_basic_streambuf_char__std_char_traits_char__ {
        let this = this.as_ptr()
            as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__;
        if (!((chars).is_null())) && ((n) >= (0_isize)) {
            (*this).buffer_ = chars;
            (*this).size_ = n as usize;
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__set_pointers(
                LvalueRef::bind(this),
                0_usize,
                0_usize,
            );
        }
        return &mut (*this).__base as *mut std_basic_streambuf_char__std_char_traits_char__;
    }
    unsafe fn seekoff(
        this: LvalueRef<Self>,
        mut offset: i64,
        mut from: std__Ios_Seekdir,
        mut which: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        let this = this.as_ptr()
            as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__;
        let mut reads: bool =
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__is(
                which,
                8 as std__Ios_Openmode,
            );
        let mut writes: bool =
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__is(
                which,
                16 as std__Ios_Openmode,
            );
        if (   ( ! ( reads ) ) && ( ! ( writes ) )   ) || (   ( reads ) && ( ! ( std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__has ( LvalueRef::bind(( this ) .cast_const() ) ,  8 as std__Ios_Openmode   , ) ) )   ) || (   ( writes ) && ( ! ( std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__has ( LvalueRef::bind(( this ) .cast_const() ) ,  16 as std__Ios_Openmode   , ) ) )   ) || (   ( reads ) && ( writes ) && (   (   from as i32   ) == (   (1 as std__Ios_Seekdir ) as i32   )   )   ) { return { let mut __v: std_fpos___mbstate_t_  = ZeroInitialization::zero_init(); std_fpos___mbstate_t_::constructor_2(&raw mut __v,   - 1_i32 as i64   ) ;
__v } ;
}
        std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__update(
            LvalueRef::bind(this),
        );
        let mut base: i64 = 0_i64;
        if (from as i32) == ((2 as std__Ios_Seekdir) as i32) {
            base = (*this).size_ as i64;
        } else if (from as i32) == ((1 as std__Ios_Seekdir) as i32) {
            base = if reads {
                ((std_basic_streambuf_char__std_char_traits_char__::gptr(LvalueRef::bind(
                    &raw const (*this).__base,
                )) as usize)
                    .wrapping_sub(std_basic_streambuf_char__std_char_traits_char__::eback(
                        LvalueRef::bind(&raw const (*this).__base),
                    ) as usize)
                    .cast_signed()
                    / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64
            } else {
                ((std_basic_streambuf_char__std_char_traits_char__::pptr(LvalueRef::bind(
                    &raw const (*this).__base,
                )) as usize)
                    .wrapping_sub(std_basic_streambuf_char__std_char_traits_char__::pbase(
                        LvalueRef::bind(&raw const (*this).__base),
                    ) as usize)
                    .cast_signed()
                    / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64
            };
        }
        let mut target: i64 = (base) + (offset);
        if ((target) < (0_i64)) || ((target) > ((*this).size_ as i64)) {
            return {
                let mut __v: std_fpos___mbstate_t_ = ZeroInitialization::zero_init();
                std_fpos___mbstate_t_::constructor_2(&raw mut __v, -1_i32 as i64);
                __v
            };
        }
        let mut read: usize = {
            let _begin: *const libc::c_char =
                (std_basic_streambuf_char__std_char_traits_char__::eback(LvalueRef::bind(
                    &raw const (*this).__base,
                )))
                .cast_const();
            let _next: *const libc::c_char =
                (std_basic_streambuf_char__std_char_traits_char__::gptr(LvalueRef::bind(
                    &raw const (*this).__base,
                )))
                .cast_const();
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__offset(
                _begin, _next,
            )
        };
        let mut written: usize = {
            let _begin: *const libc::c_char =
                (std_basic_streambuf_char__std_char_traits_char__::pbase(LvalueRef::bind(
                    &raw const (*this).__base,
                )))
                .cast_const();
            let _next: *const libc::c_char =
                (std_basic_streambuf_char__std_char_traits_char__::pptr(LvalueRef::bind(
                    &raw const (*this).__base,
                )))
                .cast_const();
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__offset(
                _begin, _next,
            )
        };
        {
            let _read: usize = if reads { target as usize } else { read };
            let _written: usize = if writes { target as usize } else { written };
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__set_pointers(
                LvalueRef::bind(this),
                _read,
                _written,
            )
        };
        return {
            let mut __v: std_fpos___mbstate_t_ = ZeroInitialization::zero_init();
            std_fpos___mbstate_t_::constructor_2(&raw mut __v, target);
            __v
        };
    }
    unsafe fn seekpos(
        this: LvalueRef<Self>,
        mut position: std_fpos___mbstate_t_,
        mut which: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        let this = this.as_ptr()
            as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__;
        return std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::seekoff_virtual ( LvalueRef::bind(this ) , std_fpos___mbstate_t_::to_i64 ( LvalueRef::bind(&raw const position ) , ) ,  0 as std__Ios_Seekdir   , which , ) ;
    }
    unsafe fn __is(mut mode: std__Ios_Openmode, mut bit: std__Ios_Openmode) -> bool {
        return (({
            let _a: std__Ios_Openmode = mode;
            operator_bitand_120(_a, bit)
        }) as i32)
            != (((0) as std__Ios_Openmode) as i32);
    }
    unsafe fn __has(this: LvalueRef<Const<Self>>, mut bit: std__Ios_Openmode) -> bool {
        let this = this.as_ptr()
            as *const std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__;
        return std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__is(
            (*this).mode_,
            bit,
        );
    }
    unsafe fn __offset(mut begin: *const libc::c_char, mut next: *const libc::c_char) -> usize {
        return (((next as usize).wrapping_sub(begin as usize).cast_signed()
            / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64) as usize;
    }
    unsafe fn __end(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr()
            as *const std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__;
        let mut written: usize = {
            let _begin: *const libc::c_char =
                (std_basic_streambuf_char__std_char_traits_char__::pbase(LvalueRef::bind(
                    &raw const (*this).__base,
                )))
                .cast_const();
            let _next: *const libc::c_char =
                (std_basic_streambuf_char__std_char_traits_char__::pptr(LvalueRef::bind(
                    &raw const (*this).__base,
                )))
                .cast_const();
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__offset(
                _begin, _next,
            )
        };
        return if (written) > ((*this).size_) {
            written
        } else {
            (*this).size_
        };
    }
    unsafe fn __update(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__;
        let mut end: usize =
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__end(
                LvalueRef::bind((this).cast_const()),
            );
        if (end) != ((*this).size_) {
            (*this).size_ = end;
        }
        if std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__has(
            LvalueRef::bind((this).cast_const()),
            8 as std__Ios_Openmode,
        ) {
            let mut read: usize = {
                let _begin: *const libc::c_char =
                    (std_basic_streambuf_char__std_char_traits_char__::eback(LvalueRef::bind(
                        &raw const (*this).__base,
                    )))
                    .cast_const();
                let _next: *const libc::c_char =
                    (std_basic_streambuf_char__std_char_traits_char__::gptr(LvalueRef::bind(
                        &raw const (*this).__base,
                    )))
                    .cast_const();
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__offset(
                    _begin, _next,
                )
            };
            let mut data: *mut libc::c_char =
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__data_36(
                    LvalueRef::bind(this),
                );
            {
                let _begin: *mut libc::c_char = data;
                let _next: *mut libc::c_char = data.offset((read) as isize);
                let _end: *mut libc::c_char = data.offset(((*this).size_) as isize);
                std_basic_streambuf_char__std_char_traits_char__::setg(
                    LvalueRef::bind(&raw mut (*this).__base),
                    _begin,
                    _next,
                    _end,
                )
            };
        }
    }
    unsafe fn __data_36(this: LvalueRef<Self>) -> *mut libc::c_char {
        let this = this.as_ptr()
            as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__;
        return if !(((*this).buffer_).is_null()) {
            (*this).buffer_
        } else {
            ((*this).data_).data()
        };
    }
    unsafe fn __set_pointers(this: LvalueRef<Self>, mut read: usize, mut written: usize) {
        let this = this.as_ptr()
            as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__;
        let mut data: *mut libc::c_char =
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__data_36(
                LvalueRef::bind(this),
            );
        if std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__has(
            LvalueRef::bind((this).cast_const()),
            8 as std__Ios_Openmode,
        ) {
            {
                let _begin: *mut libc::c_char = data;
                let _next: *mut libc::c_char = data.offset((read) as isize);
                let _end: *mut libc::c_char = data.offset(((*this).size_) as isize);
                std_basic_streambuf_char__std_char_traits_char__::setg(
                    LvalueRef::bind(&raw mut (*this).__base),
                    _begin,
                    _next,
                    _end,
                )
            };
        }
        if std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__has(
            LvalueRef::bind((this).cast_const()),
            16 as std__Ios_Openmode,
        ) {
            {
                let _begin: *mut libc::c_char = data;
                let _end: *mut libc::c_char = data.offset(
                    (if !(((*this).buffer_).is_null()) {
                        (*this).size_
                    } else {
                        ((*this).data_).size()
                    }) as isize,
                );
                std_basic_streambuf_char__std_char_traits_char__::setp(
                    LvalueRef::bind(&raw mut (*this).__base),
                    _begin,
                    _end,
                )
            };
            'loop_: while (written) > (0_usize) {
                let mut count: i32 = if (written) > (((1) << (30)) as usize) {
                    (1) << (30)
                } else {
                    written as i32
                };
                std_basic_streambuf_char__std_char_traits_char__::pbump(
                    LvalueRef::bind(&raw mut (*this).__base),
                    count,
                );
                written = (written).wrapping_sub(count as usize);
            }
        }
    }
    unsafe fn __set(this: LvalueRef<Self>, mut chars: *const libc::c_char, mut n: usize) {
        let this = this.as_ptr()
            as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__;
        object!(data, CxxVector<libc::c_char>, |data| {
            temporary!(__tmp_107: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_107 = CxxAllocator::zero_init());
                throwing_vector_construct_190(
                    data,
                    if (n) < (1_usize) { 1_usize } else { n },
                    LvalueRef::bind(&mut __tmp_107),
                )
            }
        });
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (n) {
                'for_body: {
                    (*(data).element(i)) = *chars.offset((i) as isize);
                }
                i.prefix_inc();
            }
        }
        Swappable::swap(
            (&mut (*this).data_).bind_lvalue(),
            (&mut data).bind_lvalue(),
        );
        (*this).buffer_ = std::ptr::null_mut();
        (*this).size_ = n;
        {
            let __object = this;
            let _written: usize =
                if std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__is(
                    (*this).mode_,
                    {
                        let _a: std__Ios_Openmode = 2 as std__Ios_Openmode;
                        operator_bitor_121(_a, 1 as std__Ios_Openmode)
                    },
                ) {
                    n
                } else {
                    0_usize
                };
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__set_pointers(
                LvalueRef::bind(__object),
                0_usize,
                _written,
            )
        };
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_basic_stringstream_char__std_char_traits_char___std_allocator_char__ {
    pub __vbase_ptr: *mut std_basic_ios_char__std_char_traits_char__,
    pub __vbase: VirtualBase<std_basic_ios_char__std_char_traits_char__>,
    pub __base: std_basic_iostream_char__std_char_traits_char__,
    buffer_: std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__,
}
impl std_basic_stringstream_char__std_char_traits_char___std_allocator_char__ {
    const __VTABLE_0: std_ios_base_VTable = std_ios_base_VTable {
        __type: TypeInfo::of::<
            std_basic_stringstream_char__std_char_traits_char___std_allocator_char__,
        >(c"NSt7__cxx1118basic_stringstreamIcSt11char_traitsIcESaIcEEE"),
        __cast: |__this, __type| unsafe {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner(
                (derived_ptr!(__this, std_basic_ios_char__std_char_traits_char__, __base)
                    as *mut std_basic_ios_char__std_char_traits_char__) as *mut _,
            )
                as *mut std_basic_stringstream_char__std_char_traits_char___std_allocator_char__;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<
                    std_basic_stringstream_char__std_char_traits_char___std_allocator_char__,
                >()
            {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_basic_iostream_char__std_char_traits_char__>()
            {
                return (base_ptr!(__p, __base)
                    as *mut std_basic_iostream_char__std_char_traits_char__)
                    .cast();
            }
            if __type == ::std::any::TypeId::of::<std_basic_istream_char__std_char_traits_char__>()
            {
                return (base_ptr!(__p, __base.__base)
                    as *mut std_basic_istream_char__std_char_traits_char__)
                    .cast();
            }
            if __type == ::std::any::TypeId::of::<std_basic_ios_char__std_char_traits_char__>() {
                return (virtual_base_ptr!(__p, __vbase_ptr)
                    as *mut std_basic_ios_char__std_char_traits_char__)
                    .cast();
            }
            if __type == ::std::any::TypeId::of::<std_basic_ostream_char__std_char_traits_char__>()
            {
                return (base_ptr!(__p, __base.__base_1)
                    as *mut std_basic_ostream_char__std_char_traits_char__)
                    .cast();
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_iostream_char__std_char_traits_char__,
                    std_basic_stringstream_char__std_char_traits_char___std_allocator_char__,
                )>()
            {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_istream_char__std_char_traits_char__,
                    std_basic_stringstream_char__std_char_traits_char___std_allocator_char__,
                )>()
            {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_istream_char__std_char_traits_char__,
                    std_basic_iostream_char__std_char_traits_char__,
                )>()
            {
                return (base_ptr!(__p, __base)
                    as *mut std_basic_iostream_char__std_char_traits_char__)
                    .cast();
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_istream_char__std_char_traits_char__,
                    std_basic_ostream_char__std_char_traits_char__,
                )>()
            {
                return (base_ptr!(__p, __base.__base_1)
                    as *mut std_basic_ostream_char__std_char_traits_char__)
                    .cast();
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_ostream_char__std_char_traits_char__,
                    std_basic_stringstream_char__std_char_traits_char___std_allocator_char__,
                )>()
            {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_ostream_char__std_char_traits_char__,
                    std_basic_iostream_char__std_char_traits_char__,
                )>()
            {
                return (base_ptr!(__p, __base)
                    as *mut std_basic_iostream_char__std_char_traits_char__)
                    .cast();
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_ostream_char__std_char_traits_char__,
                    std_basic_istream_char__std_char_traits_char__,
                )>()
            {
                return (base_ptr!(__p, __base.__base)
                    as *mut std_basic_istream_char__std_char_traits_char__)
                    .cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner(
                (derived_ptr!(__this, std_basic_ios_char__std_char_traits_char__, __base)
                    as *mut std_basic_ios_char__std_char_traits_char__) as *mut _,
            )
                as *mut std_basic_stringstream_char__std_char_traits_char___std_allocator_char__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner(
                (derived_ptr!(__this, std_basic_ios_char__std_char_traits_char__, __base)
                    as *mut std_basic_ios_char__std_char_traits_char__) as *mut _,
            )
                as *mut std_basic_stringstream_char__std_char_traits_char___std_allocator_char__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl std_basic_stringstream_char__std_char_traits_char___std_allocator_char__ {
    unsafe fn delete_virtual(
        __p: *mut std_basic_stringstream_char__std_char_traits_char___std_allocator_char__,
    ) {
        let __p = base_ptr!(virtual_base_ptr!(__p, __vbase_ptr), __base) as *mut std_ios_base;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_basic_stringstream_char__std_char_traits_char___std_allocator_char__ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std_basic_stringstream_char__std_char_traits_char___std_allocator_char__>,
    ) {
        let __p = this.as_ptr()
            as *mut std_basic_stringstream_char__std_char_traits_char___std_allocator_char__;
        let __p = base_ptr!(virtual_base_ptr!(__p, __vbase_ptr), __base) as *mut std_ios_base;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_basic_stringstream_char__std_char_traits_char___std_allocator_char__ {
    pub unsafe fn constructor_3(
        this: *mut Self,
        text: LvalueRef<Const<Vec<libc::c_char>>>,
        mut mode: std__Ios_Openmode,
    ) {
        Self::constructor_3_base(this, true, text, mode)
    }
    pub unsafe fn constructor_3_base(
        this: *mut Self,
        __complete: bool,
        text: LvalueRef<Const<Vec<libc::c_char>>>,
        mut mode: std__Ios_Openmode,
    ) {
        let text = text.as_ptr() as *const Vec<libc::c_char>;
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            std_basic_ios_char__std_char_traits_char__::constructor_2((*this).__vbase_ptr);
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
            }
        });
        (&raw mut (*(&raw mut (*this).__base)).__vbase_ptr).write((*this).__vbase_ptr);
        std_basic_iostream_char__std_char_traits_char__::constructor_2_base(
            &raw mut (*this).__base,
            false,
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__base.__vptr).write(VPtr::new(
            &std_basic_stringstream_char__std_char_traits_char___std_allocator_char__::__VTABLE_0,
        ));
        std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::constructor_3(
            &raw mut (*this).buffer_,
            LvalueRef::bind(text),
            {
                let _a: std__Ios_Openmode = mode;
                operator_bitor_121(_a, (0) as std__Ios_Openmode)
            },
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).buffer_));
            }
        });
        {
            let _buffer: *mut std_basic_streambuf_char__std_char_traits_char__ =
                &mut (*this).buffer_.__base
                    as *mut std_basic_streambuf_char__std_char_traits_char__;
            std_basic_ios_char__std_char_traits_char__::init(
                LvalueRef::bind(&raw mut (*(*this).__vbase_ptr)),
                _buffer,
            )
        };
    }
}
impl Destructible for std_basic_stringstream_char__std_char_traits_char___std_allocator_char__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_basic_stringstream_char__std_char_traits_char___std_allocator_char__;
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__base.__vptr).write(VPtr::new(
            &std_basic_stringstream_char__std_char_traits_char___std_allocator_char__::__VTABLE_0,
        ));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).buffer_));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std_unordered_set_std_unique_ptr_int__std_default_delete_int____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int____ { pub __base : std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_ , }
impl std_unordered_set_std_unique_ptr_int__std_default_delete_int____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int____ { pub unsafe fn constructor_1(this: *mut Self, ) { { temporary!(__tmp_108: std_hash_std_unique_ptr_int__std_default_delete_int___ = ZeroInitialization::zero_init());temporary!(__tmp_109: std_equal_to_std_unique_ptr_int__std_default_delete_int___ = ZeroInitialization::zero_init());temporary!(__tmp_110: CxxAllocator<std_unique_ptr_int__std_default_delete_int__> = ZeroInitialization::zero_init());std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_::constructor_1(&raw mut (*this).__base, 0_usize , LvalueRef::bind(temporary!(__tmp_108 = <std_hash_std_unique_ptr_int__std_default_delete_int___ >::default() ) ), LvalueRef::bind(temporary!(__tmp_109 = <std_equal_to_std_unique_ptr_int__std_default_delete_int___ >::default() ) ), LvalueRef::bind(temporary!(__tmp_110 = CxxAllocator::zero_init() ) )) } ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_unordered_set_std_unique_ptr_int__std_default_delete_int____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int____ >, ) { let _a0 =  _a0.as_ptr() as *mut std_unordered_set_std_unique_ptr_int__std_default_delete_int____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int____  ; std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_::constructor_15(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_bad_variant_access {
    pub __base: std_exception,
}
impl std_bad_variant_access {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_variant_access>(c"St18bad_variant_access"),
        __cast: |__this, __type| unsafe {
            let __p =
                derived_ptr!(__this, std_bad_variant_access, __base) as *mut std_bad_variant_access;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_bad_variant_access>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p =
                derived_ptr!(__this, std_bad_variant_access, __base) as *mut std_bad_variant_access;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p =
                derived_ptr!(__this, std_bad_variant_access, __base) as *mut std_bad_variant_access;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_bad_variant_access::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_bad_variant_access,
                __base
            )
                as *const std_bad_variant_access))
        },
    };
    pub unsafe fn what_virtual(
        this: LvalueRef<Const<std_bad_variant_access>>,
    ) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std_bad_variant_access,
            __base
        ) as *const std_exception))
    }
}
impl std_bad_variant_access {
    unsafe fn delete_virtual(__p: *mut std_bad_variant_access) {
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_bad_variant_access {
    unsafe fn destroy_virtual(this: LvalueRef<std_bad_variant_access>) {
        let __p = this.as_ptr() as *mut std_bad_variant_access;
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_bad_variant_access {
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_bad_variant_access;
        return c"std::get: wrong index for variant".as_ptr();
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_bad_variant_access>>) {
        let _a0 = _a0.as_ptr() as *const std_bad_variant_access;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_variant_access::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std_bad_variant_access>) {
        let _a0 = _a0.as_ptr() as *mut std_bad_variant_access;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_variant_access::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_exception::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_variant_access::__VTABLE_0));
    }
}
pub static mut variant_npos_247: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 as usize });
impl std_variant_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_4_1(this: *mut Self, value: *const [libc::c_char; 4]) {
        std___cpp2rust_variant_storage_false__int__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_2_1(&raw mut (*this).__base,  *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_9)  , value ) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
static mut __trivial_248: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (false) });
static mut __copies_251: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut __moves_254: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut __copy_assigns_257: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((true) && (true)) });
static mut __move_assigns_260: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((true) && (true)) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible)]
pub struct std_variant_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub __base : std___cpp2rust_variant_storage_false__int__std_basic_string_char__std_char_traits_char___std_allocator_char___ , }
impl std_variant_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn valueless_by_exception(this: LvalueRef<Const<Self>>) -> bool {
        let this =  this.as_ptr() as *const std_variant_int__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        return ((*this).__base.__index as i32) == (((18446744073709551615 as usize) as u8) as i32);
    }
    pub unsafe fn index(this: LvalueRef<Const<Self>>) -> usize {
        let this =  this.as_ptr() as *const std_variant_int__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        return if std_variant_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::valueless_by_exception ( LvalueRef::bind(this ) , ) {  18446744073709551615 as usize   } else {   ( * this ) . __base . __index as usize   } ;
    }
}
pub static mut __cpp2rust_is_trivial_alternative_250: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) && (false) && (false) && (false) && (false) });
pub static mut __cpp2rust_is_trivial_alternative_249: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && (true) && (true) });
impl std___cpp2rust_union_false__int__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub unsafe fn construct_1(this: *mut Self, mut _a0 : std_in_place_index_t_1_ , args : *const [ libc::c_char ; 4] , ) { this.write(unsafe { std::mem::zeroed() }); std___cpp2rust_union_false__std_basic_string_char__std_char_traits_char___std_allocator_char___::construct_1((&raw const (*this).rest).cast_mut().cast::<std___cpp2rust_union_false__std_basic_string_char__std_char_traits_char___std_allocator_char___ >(),  *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_8)  , args ) ;
} }
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub union std___cpp2rust_union_false__int__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub none : libc::c_char , pub first : i32 , pub rest : ::std::mem::ManuallyDrop< std___cpp2rust_union_false__std_basic_string_char__std_char_traits_char___std_allocator_char___ > , }
impl std___cpp2rust_union_false__int__std_basic_string_char__std_char_traits_char___std_allocator_char___ { }
impl Destructible for std___cpp2rust_union_false__int__std_basic_string_char__std_char_traits_char___std_allocator_char___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_union_false__int__std_basic_string_char__std_char_traits_char___std_allocator_char___  ; } }
impl
    std___cpp2rust_union_false__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    pub unsafe fn construct_1(
        this: *mut Self,
        mut _a0: std_in_place_index_t_0_,
        args: *const [libc::c_char; 4],
    ) {
        this.write(std___cpp2rust_union_false__std_basic_string_char__std_char_traits_char___std_allocator_char___ { first : ::std::mem::ManuallyDrop::new ( { let mut __tmp_111 = { ( * args ) .as_ptr()  }; std::slice::from_raw_parts( __tmp_111  , (0..).take_while(|&i| *(__tmp_111 ).add(i) != 0).count() + 1).to_vec() } ) } );
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub union std___cpp2rust_union_false__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    pub none: libc::c_char,
    pub first: ::std::mem::ManuallyDrop<Vec<libc::c_char>>,
    pub rest: std___cpp2rust_union_false_,
}
impl
    std___cpp2rust_union_false__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
}
impl Destructible for std___cpp2rust_union_false__std_basic_string_char__std_char_traits_char___std_allocator_char___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_union_false__std_basic_string_char__std_char_traits_char___std_allocator_char___  ; } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union std___cpp2rust_union_false_ {
    __empty: u8,
}
pub unsafe fn __cpp2rust_alternative_273(
    all: LvalueRef<std___cpp2rust_union_false__int__std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
) -> LvalueRef<i32> {
    let all =  all.as_ptr() as *mut std___cpp2rust_union_false__int__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
    {
        return LvalueRef::bind(&mut (*all).first);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_274(
    all: LvalueRef<std___cpp2rust_union_false__int__std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
) -> LvalueRef<Vec<libc::c_char>> {
    let all =  all.as_ptr() as *mut std___cpp2rust_union_false__int__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
    {
        return LvalueRef ::bind (  (__cpp2rust_alternative_275 ( LvalueRef ::bind ( & mut (*(&raw const ( * all ) . rest ).cast_mut().cast::<std___cpp2rust_union_false__std_basic_string_char__std_char_traits_char___std_allocator_char___ >()) ) , ) ).as_ptr() as *mut Vec<libc::c_char>   ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_275(
    all: LvalueRef<std___cpp2rust_union_false__std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
) -> LvalueRef<Vec<libc::c_char>> {
    let all =  all.as_ptr() as *mut std___cpp2rust_union_false__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
    {
        return LvalueRef::bind(
            &mut (*(&raw const (*all).first)
                .cast_mut()
                .cast::<Vec<libc::c_char>>()),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_276(
    all: LvalueRef<Const<std___cpp2rust_union_false__int__std_basic_string_char__std_char_traits_char___std_allocator_char___ >>,
) -> LvalueRef<Const<i32>> {
    let all =  all.as_ptr() as *const std___cpp2rust_union_false__int__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
    {
        return LvalueRef::bind(&(*all).first);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_277(
    all: LvalueRef<Const<std___cpp2rust_union_false__int__std_basic_string_char__std_char_traits_char___std_allocator_char___ >>,
) -> LvalueRef<Const<Vec<libc::c_char>>> {
    let all =  all.as_ptr() as *const std___cpp2rust_union_false__int__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
    {
        return LvalueRef ::bind (  (__cpp2rust_alternative_278 ( LvalueRef ::bind ( & (*(&raw const ( * all ) . rest ).cast_mut().cast::<std___cpp2rust_union_false__std_basic_string_char__std_char_traits_char___std_allocator_char___ >()) ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_278(
    all: LvalueRef<Const<std___cpp2rust_union_false__std_basic_string_char__std_char_traits_char___std_allocator_char___ >>,
) -> LvalueRef<Const<Vec<libc::c_char>>> {
    let all =  all.as_ptr() as *const std___cpp2rust_union_false__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
    {
        return LvalueRef::bind(
            &(*(&raw const (*all).first)
                .cast_mut()
                .cast::<Vec<libc::c_char>>()),
        );
    }
    panic!("ub: non-void function does not return a value")
}
impl std___cpp2rust_variant_storage_false__int__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub unsafe fn constructor_2_1(this: *mut Self, mut index: std_in_place_index_t_1_ , args: *const [ libc::c_char ; 4] , ) { std___cpp2rust_union_false__int__std_basic_string_char__std_char_traits_char___std_allocator_char___::construct_1(&raw mut (*this).__all, index , args ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__all));
 } }); (&raw mut (*this).__index).write(  1_u64 as u8   ); } }
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std___cpp2rust_variant_storage_false__int__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub __all : std___cpp2rust_union_false__int__std_basic_string_char__std_char_traits_char___std_allocator_char___ , pub __index : u8 , }
impl std___cpp2rust_variant_storage_false__int__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub unsafe fn __reset ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_variant_storage_false__int__std_basic_string_char__std_char_traits_char___std_allocator_char___  ; std___cpp2rust_variant_storage_false__int__std_basic_string_char__std_char_traits_char___std_allocator_char___::__destroy_7_0 ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn __destroy_7_0 ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_variant_storage_false__int__std_basic_string_char__std_char_traits_char___std_allocator_char___  ; { if   (   ( * this ) . __index as u64   ) == ( 0_u64 )   { ;
;
( * this ) . __index =   (18446744073709551615 as usize ) as u8   ;
_ =  (__cpp2rust_alternative_273 ( LvalueRef ::bind ( & mut ( * this ) . __all ) , ) ).as_ptr() as *mut i32   ;
} else { std___cpp2rust_variant_storage_false__int__std_basic_string_char__std_char_traits_char___std_allocator_char___::__destroy_7_1 ( LvalueRef::bind(this ) , ) ;
} } } pub unsafe fn __destroy_7_1 ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_variant_storage_false__int__std_basic_string_char__std_char_traits_char___std_allocator_char___  ; { if   (   ( * this ) . __index as u64   ) == ( 1_u64 )   { ;
;
( * this ) . __index =   (18446744073709551615 as usize ) as u8   ;
Destructible::destroy(ReferenceBinding::bind_lvalue( (__cpp2rust_alternative_274 ( LvalueRef ::bind ( & mut ( * this ) . __all ) , ) ).as_ptr() as *mut Vec<libc::c_char>   )) ;
} else { std___cpp2rust_variant_storage_false__int__std_basic_string_char__std_char_traits_char___std_allocator_char___::__destroy_7_2 ( LvalueRef::bind(this ) , ) ;
} } } pub unsafe fn __destroy_7_2 ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_variant_storage_false__int__std_basic_string_char__std_char_traits_char___std_allocator_char___  ; { } } }
impl Destructible for std___cpp2rust_variant_storage_false__int__std_basic_string_char__std_char_traits_char___std_allocator_char___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std___cpp2rust_variant_storage_false__int__std_basic_string_char__std_char_traits_char___std_allocator_char___  ; std___cpp2rust_variant_storage_false__int__std_basic_string_char__std_char_traits_char___std_allocator_char___::__reset ( LvalueRef::bind(this ) , ) ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__all));
} }
impl std_variant_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ {}
pub unsafe fn get_279(
    v: LvalueRef<
        Const<std_variant_int__std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    >,
) -> LvalueRef<Const<i32>> {
    let v =  v.as_ptr() as *const std_variant_int__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
    if (std_variant_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::index(
        LvalueRef::bind(&raw const (*v)),
    )) != (0_u64 as usize)
    {
        throwing___throw_bad_variant_access_280();
    }
    return LvalueRef::bind(
        (__cpp2rust_alternative_276(LvalueRef::bind(&(*v).__base.__all))).as_ptr() as *const i32,
    );
}
pub unsafe fn get_281(
    v: LvalueRef<
        Const<std_variant_int__std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    >,
) -> LvalueRef<Const<Vec<libc::c_char>>> {
    let v =  v.as_ptr() as *const std_variant_int__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
    if (std_variant_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::index(
        LvalueRef::bind(&raw const (*v)),
    )) != (1_u64 as usize)
    {
        throwing___throw_bad_variant_access_280();
    }
    return LvalueRef::bind(
        (__cpp2rust_alternative_277(LvalueRef::bind(&(*v).__base.__all))).as_ptr()
            as *const Vec<libc::c_char>,
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_variant_hash_true__int__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    __empty: EmptyObject,
}
impl std___cpp2rust_variant_hash_true__int__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub unsafe fn operator_call ( this: LvalueRef<Const<Self>> , v: LvalueRef<Const<std_variant_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ >>, ) -> usize { let this =  this.as_ptr() as *const std___cpp2rust_variant_hash_true__int__std_basic_string_char__std_char_traits_char___std_allocator_char___  ; let v =  v.as_ptr() as *const std_variant_int__std_basic_string_char__std_char_traits_char___std_allocator_char___  ; return if std_variant_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::valueless_by_exception ( LvalueRef::bind(&raw const ( * v ) ) , ) {  18446744073709551615 as usize   } else { std___cpp2rust_variant_hash_true__int__std_basic_string_char__std_char_traits_char___std_allocator_char___::__hash_2_0 ( LvalueRef ::bind ( v ) , ) } ;
} unsafe fn __hash_2_0 ( v: LvalueRef<Const<std_variant_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ >>, ) -> usize { let v =  v.as_ptr() as *const std_variant_int__std_basic_string_char__std_char_traits_char___std_allocator_char___  ; { if   ( std_variant_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::index ( LvalueRef::bind(&raw const ( * v ) ) , ) ) != (   0_u64 as usize   )   { return std___cpp2rust_variant_hash_true__int__std_basic_string_char__std_char_traits_char___std_allocator_char___::__hash_2_1 ( LvalueRef ::bind ( v ) , ) ;
} } return   { temporary!(__tmp_112: std_hash_int_ = ZeroInitialization::zero_init());(   0_u64 as u64   ) . wrapping_add (   std_hash_int_ :: operator_call ( LvalueRef::bind(& ( * (temporary!(__tmp_112 = <std_hash_int_ >::default() ) ) ) ) ,   * ((get_279 ( LvalueRef ::bind ( v ) , ) ).as_ptr() as *const i32 )   , ) as u64   ) } as usize   ;
} unsafe fn __hash_2_1 ( v: LvalueRef<Const<std_variant_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ >>, ) -> usize { let v =  v.as_ptr() as *const std_variant_int__std_basic_string_char__std_char_traits_char___std_allocator_char___  ; { } return   (   1_u64 as u64   ) . wrapping_add (   StringHash::hash( &( * ((get_281 ( LvalueRef ::bind ( v ) , ) ).as_ptr() as *const Vec<libc::c_char> ) )  ) as u64   ) as usize   ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Adder {
    pub n: i32,
}
impl Adder {
    pub unsafe fn operator_call_1(this: LvalueRef<Self>, mut a: i32) -> i32 {
        let this = this.as_ptr() as *mut Adder;
        return (a) + ((*this).n.postfix_inc());
    }
    pub unsafe fn operator_call_2(this: LvalueRef<Const<Self>>, mut a: i32) -> i32 {
        let this = this.as_ptr() as *const Adder;
        return (a) - ((*this).n);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Member {
    pub value: i32,
}
impl Member {
    pub unsafe fn twice(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const Member;
        return ((*this).value) * (2);
    }
}
pub unsafe fn three_282(mut a: i32, mut b: i32, mut c: i32) -> i64 {
    return ((((a) * (100)) + ((b) * (10))) + (c)) as i64;
}
pub unsafe fn binders_283() {
    let mut f : std___cpp2rust_bind_long__long__ptr__int__int__int___std___cpp2rust_placeholder_2___int__std___cpp2rust_placeholder_1__ = { temporary!(__tmp_113: i32 = ZeroInitialization::zero_init());  { temporary!(__tmp_113 = 5 ); bind_216 ( Some(three_282 as unsafe fn(i32 ,i32 ,i32 ,) -> i64 ) , LvalueRef ::bind ( & (*std::cell::LazyCell::force_mut(&mut *&raw mut _2_207)) ) , RvalueRef ::bind ( & mut __tmp_113 ) , LvalueRef ::bind ( & (*std::cell::LazyCell::force_mut(&mut *&raw mut _1_206)) ) , ) }   } ;
    {
        temporary!(__tmp_114: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_115: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_117: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_118: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_116: std___cpp2rust_bind_int__long__ptr__int__int__int___int__std___cpp2rust_placeholder_1___int_ = ZeroInitialization::zero_init());
        temporary!(__tmp_119: i32 = ZeroInitialization::zero_init());
        {
            let _out: *mut std_basic_ostream_char__std_char_traits_char__  = & mut ( * ((std_basic_ostream_char__std_char_traits_char__ :: operator_shl_9 ( LvalueRef::bind(&raw mut ( * ((  { let _out: *mut std_basic_ostream_char__std_char_traits_char__  = & mut ( * ((std_basic_ostream_char__std_char_traits_char__ :: operator_shl_11 ( LvalueRef::bind(&raw mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut cout_222)) ) ,   { temporary!(__tmp_114 = 1 ); temporary!(__tmp_115 = 2 ); std___cpp2rust_bind_long__long__ptr__int__int__int___std___cpp2rust_placeholder_2___int__std___cpp2rust_placeholder_1__ :: operator_call_2_int_int ( LvalueRef::bind(&raw mut f ) , RvalueRef ::bind ( & mut __tmp_114 ) , RvalueRef ::bind ( & mut __tmp_115 ) , ) }   , ) ).as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__ ) ) ; operator_shl_191 ( LvalueRef ::bind ( _out ) ,   ' ' as libc::c_char   , ) }   ).as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__ ) ) ) ,   { let __object = &mut ( * (temporary!(__tmp_116 =   { temporary!(__tmp_117 = 1 ); temporary!(__tmp_118 = 3 ); bind_217 ( Some(three_282 as unsafe fn(i32 ,i32 ,i32 ,) -> i64 ) , RvalueRef ::bind ( & mut __tmp_117 ) , LvalueRef ::bind ( & (*std::cell::LazyCell::force_mut(&mut *&raw mut _1_206)) ) , RvalueRef ::bind ( & mut __tmp_118 ) , ) }   ) ) ) ; temporary!(__tmp_119 = 7 ); std___cpp2rust_bind_int__long__ptr__int__int__int___int__std___cpp2rust_placeholder_1___int_ :: operator_call_2_int ( LvalueRef::bind(__object) , RvalueRef ::bind ( & mut __tmp_119 ) , ) }   , ) ).as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__ ) ) ;
            operator_shl_191(LvalueRef::bind(_out), '\n' as libc::c_char)
        }
    };
    let mut g: std___cpp2rust_bind_std___cpp2rust_deduced__Adder__std___cpp2rust_placeholder_1__ = {
        temporary!(__tmp_120: Adder = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_120 = Adder { n: 10 });
            bind_213(
                RvalueRef::bind(&mut __tmp_120),
                LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut _1_206))),
            )
        }
    };
    let h: std___cpp2rust_bind_std___cpp2rust_deduced__Adder__std___cpp2rust_placeholder_1__ = g;
    {
        temporary!(__tmp_121: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_122: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_123: i32 = ZeroInitialization::zero_init());
        {
            let _out: *mut std_basic_ostream_char__std_char_traits_char__  = & mut ( * ((std_basic_ostream_char__std_char_traits_char__ :: operator_shl_9 ( LvalueRef::bind(&raw mut ( * ((  { let __object = &raw mut ( * ((std_basic_ostream_char__std_char_traits_char__ :: operator_shl_9 ( LvalueRef::bind(&raw mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut cout_222)) ) ,   { temporary!(__tmp_121 = 1 ); std___cpp2rust_bind_std___cpp2rust_deduced__Adder__std___cpp2rust_placeholder_1__ :: operator_call_2_int ( LvalueRef::bind(&raw mut g ) , RvalueRef ::bind ( & mut __tmp_121 ) , ) }   , ) ).as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__ ) ) ; let _value: i32  =   { temporary!(__tmp_122 = 1 ); std___cpp2rust_bind_std___cpp2rust_deduced__Adder__std___cpp2rust_placeholder_1__ :: operator_call_2_int ( LvalueRef::bind(&raw mut g ) , RvalueRef ::bind ( & mut __tmp_122 ) , ) }   ; std_basic_ostream_char__std_char_traits_char__ :: operator_shl_9 ( LvalueRef::bind(__object) , _value , ) }   ).as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__ ) ) ) ,   { temporary!(__tmp_123 = 1 ); std___cpp2rust_bind_std___cpp2rust_deduced__Adder__std___cpp2rust_placeholder_1__ :: operator_call_3_int_const_class_std___cpp2rust_bind_struct_std___cpp2rust_deduced__struct_Adder__struct_std___cpp2rust_placeholder_1___ ( LvalueRef::bind(&raw const h ) , RvalueRef ::bind ( & mut __tmp_123 ) , ) }   , ) ).as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__ ) ) ;
            operator_shl_191(LvalueRef::bind(_out), '\n' as libc::c_char)
        }
    };
    {
        temporary!(__tmp_125: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_126: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_127: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_124: std___cpp2rust_bind_void__long__ptr__int__int__int___int__int__int_ = ZeroInitialization::zero_init());
        std___cpp2rust_bind_void__long__ptr__int__int__int___int__int__int_::operator_call_2(
            LvalueRef::bind(
                &mut (*(temporary!(
                    __tmp_124 = {
                        temporary!(__tmp_125 = 1);
                        temporary!(__tmp_126 = 2);
                        temporary!(__tmp_127 = 3);
                        bind_218(
                            Some(three_282 as unsafe fn(i32, i32, i32) -> i64),
                            RvalueRef::bind(&mut __tmp_125),
                            RvalueRef::bind(&mut __tmp_126),
                            RvalueRef::bind(&mut __tmp_127),
                        )
                    }
                ))),
            ),
        )
    };
    let mut nested : std___cpp2rust_bind_std___cpp2rust_deduced__long__ptr__int__int__int___std___cpp2rust_bind_std___cpp2rust_deduced__int__Member_ptr____const__std___cpp2rust_placeholder_1____std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_2__ = { temporary!(__tmp_129: MemberFunctionPointer< Option<unsafe fn(LvalueRef<Const<Member >>,) -> i32 > > = ZeroInitialization::zero_init());temporary!(__tmp_128: std___cpp2rust_bind_std___cpp2rust_deduced__int__Member_ptr____const__std___cpp2rust_placeholder_1__ = ZeroInitialization::zero_init());  { temporary!(__tmp_128 =   { temporary!(__tmp_129 = MemberFunctionPointer::new ( Some(Member::twice as unsafe fn(LvalueRef<Const<Member >>,) -> i32 ) ) ); bind_214 ( RvalueRef ::bind ( & mut __tmp_129 ) , LvalueRef ::bind ( & (*std::cell::LazyCell::force_mut(&mut *&raw mut _1_206)) ) , ) }   ); let _args_2: *const std___cpp2rust_placeholder_2_  = & (*std::cell::LazyCell::force_mut(&mut *&raw mut _2_207)) ; let _args_3: *const std___cpp2rust_placeholder_2_  = & (*std::cell::LazyCell::force_mut(&mut *&raw mut _2_207)) ; bind_215 ( Some(three_282 as unsafe fn(i32 ,i32 ,i32 ,) -> i64 ) , RvalueRef ::bind ( & mut __tmp_128 ) , LvalueRef ::bind ( _args_2 ) , LvalueRef ::bind ( _args_3 ) , ) }   } ;
    {
        temporary!(__tmp_130: Member = ZeroInitialization::zero_init());
        temporary!(__tmp_131: i32 = ZeroInitialization::zero_init());
        {
            let _out: *mut std_basic_ostream_char__std_char_traits_char__  = & mut ( * ((std_basic_ostream_char__std_char_traits_char__ :: operator_shl_11 ( LvalueRef::bind(&raw mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut cout_222)) ) ,   { temporary!(__tmp_130 = Member { value : 4 , } ); temporary!(__tmp_131 = 6 ); std___cpp2rust_bind_std___cpp2rust_deduced__long__ptr__int__int__int___std___cpp2rust_bind_std___cpp2rust_deduced__int__Member_ptr____const__std___cpp2rust_placeholder_1____std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_2__ :: operator_call_2_struct_Member_int ( LvalueRef::bind(&raw mut nested ) , RvalueRef ::bind ( & mut __tmp_130 ) , RvalueRef ::bind ( & mut __tmp_131 ) , ) }   , ) ).as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__ ) ) ;
            operator_shl_191(LvalueRef::bind(_out), '\n' as libc::c_char)
        }
    };
    let mut no: std___cpp2rust_not_fn__lambda_at_binders_exceptions_tuples_cpp_38_25__ = {
        temporary!(__tmp_132: FnPtr<fn(i32 ,i32 ,) -> bool > = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_132 = FnPtr::<fn(i32, i32) -> bool>::new(|mut a: i32, mut b: i32| -> bool {
                    unsafe {
                        return (a) < (b);
                    }
                })
            );
            not_fn_219(RvalueRef::bind(&mut __tmp_132))
        }
    };
    {
        temporary!(__tmp_133: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_134: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_135: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_136: i32 = ZeroInitialization::zero_init());
        {
            let _out: *mut std_basic_ostream_char__std_char_traits_char__  = & mut ( * ((  { let __object = &raw mut ( * ((std_basic_ostream_char__std_char_traits_char__ :: operator_shl_6 ( LvalueRef::bind(&raw mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut cout_222)) ) ,   { temporary!(__tmp_133 = 1 ); temporary!(__tmp_134 = 2 ); std___cpp2rust_not_fn__lambda_at_binders_exceptions_tuples_cpp_38_25__ :: operator_call_2_int_int ( LvalueRef::bind(&raw mut no ) , RvalueRef ::bind ( & mut __tmp_133 ) , RvalueRef ::bind ( & mut __tmp_134 ) , ) }   , ) ).as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__ ) ) ; let _value: bool  =   { temporary!(__tmp_135 = 2 ); temporary!(__tmp_136 = 1 ); std___cpp2rust_not_fn__lambda_at_binders_exceptions_tuples_cpp_38_25__ :: operator_call_3_int_int ( LvalueRef::bind(&raw const no ) , RvalueRef ::bind ( & mut __tmp_135 ) , RvalueRef ::bind ( & mut __tmp_136 ) , ) }   ; std_basic_ostream_char__std_char_traits_char__ :: operator_shl_6 ( LvalueRef::bind(__object) , _value , ) }   ).as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__ ) ) ;
            operator_shl_191(LvalueRef::bind(_out), '\n' as libc::c_char)
        }
    };
}
pub unsafe fn exceptions_284() {
    let mut p: ExceptionPtr = make_exception_ptr_285(3);
    let _dtor_p = DestroyGuard::new(&raw mut p);
    let mut q: ExceptionPtr = {
        temporary!(__tmp_137: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_137 = std::slice::from_raw_parts(
                    c"text".as_ptr(),
                    (0..)
                        .take_while(|&i| *(c"text".as_ptr()).add(i) != 0)
                        .count()
                        + 1
                )
                .to_vec()
            );
            make_exception_ptr_286(ParameterObject::bind(&mut __tmp_137))
        }
    };
    let _dtor_q = DestroyGuard::new(&raw mut q);
    let mut r: ExceptionPtr = ::std::mem::take(&mut p);
    let _dtor_r = DestroyGuard::new(&raw mut r);
    {
        temporary!(__tmp_138: ExceptionPtr = ZeroInitialization::zero_init());
        temporary!(__tmp_139: ExceptionPtr = ZeroInitialization::zero_init());
        {
            let _out: *mut std_basic_ostream_char__std_char_traits_char__ = &mut (*(({
                let __object =
                    &raw mut (*((std_basic_ostream_char__std_char_traits_char__::operator_shl_6(
                        LvalueRef::bind(
                            &raw mut (*&mut **std::cell::LazyCell::force_mut(
                                &mut *&raw mut cout_222,
                            )),
                        ),
                        (p) == (*temporary!(__tmp_138 = ExceptionPtr::default())),
                    ))
                    .as_ptr()
                        as *mut std_basic_ostream_char__std_char_traits_char__));
                let _value: bool = !((r) == (*temporary!(__tmp_139 = ExceptionPtr::default())));
                std_basic_ostream_char__std_char_traits_char__::operator_shl_6(
                    LvalueRef::bind(__object),
                    _value,
                )
            })
            .as_ptr()
                as *mut std_basic_ostream_char__std_char_traits_char__));
            operator_shl_191(LvalueRef::bind(_out), '\n' as libc::c_char)
        }
    };
    swap((&mut r).bind_lvalue(), (&mut q).bind_lvalue());
    match ::libcc2rs::catch::<()>(
        &["NSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE"],
        || unsafe {
            libcc2rs::rethrow_exception(r.clone());
            ::libcc2rs::Flow::Next
        },
    ) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut Vec<libc::c_char>>(
                "NSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE",
            ) {
                let s: *const Vec<libc::c_char> = __thrown;
                {
                    let _out: *mut std_basic_ostream_char__std_char_traits_char__ = &mut (*(({
                        let _out: *mut std_basic_ostream_char__std_char_traits_char__ =
                            &mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut cout_222));
                        operator_shl_194(LvalueRef::bind(_out), LvalueRef::bind(s))
                    })
                    .as_ptr()
                        as *mut std_basic_ostream_char__std_char_traits_char__));
                    operator_shl_191(LvalueRef::bind(_out), '\n' as libc::c_char)
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["M6Memberi"], || unsafe {
        ::libcc2rs::throw_unsafe(
            Box::leak(Box::new(DataMemberPointer::from_offset(
                ::std::mem::offset_of!(Member, value) as isize,
            ))) as *mut DataMemberPointer,
            "int Member::*",
            [
                ("M6Memberi", |__p| Box::new(__p)),
                ("M6MemberKi", |__p| Box::new(__p)),
            ],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut DataMemberPointer>("M6Memberi") {
                let mut m: DataMemberPointer = *__thrown;
                {
                    temporary!(__tmp_140: Member = ZeroInitialization::zero_init());
                    {
                        let _out: *mut std_basic_ostream_char__std_char_traits_char__ =
                            &mut (*((std_basic_ostream_char__std_char_traits_char__::operator_shl_9(
                                LvalueRef::bind(
                                    &raw mut (*&mut **std::cell::LazyCell::force_mut(
                                        &mut *&raw mut cout_222,
                                    )),
                                ),
                                *(&mut (*(temporary!(__tmp_140 = Member { value: 8 })))
                                    as *mut Member)
                                    .wrapping_byte_offset((m).offset())
                                    .cast::<i32>(),
                            ))
                            .as_ptr()
                                as *mut std_basic_ostream_char__std_char_traits_char__));
                        operator_shl_191(LvalueRef::bind(_out), '\n' as libc::c_char)
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["M6MemberKFivE"], || unsafe {
        ::libcc2rs::throw_unsafe(
            Box::leak(Box::new(MemberFunctionPointer::new(Some(
                Member::twice as unsafe fn(LvalueRef<Const<Member>>) -> i32,
            ))))
                as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<Member>>) -> i32>>,
            "int (Member::*)() const",
            [("M6MemberKFivE", |__p| Box::new(__p))],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut MemberFunctionPointer<
                Option<unsafe fn(LvalueRef<Const<Member>>) -> i32>,
            >>("M6MemberKFivE")
            {
                let mut m: MemberFunctionPointer<
                    Option<unsafe fn(LvalueRef<Const<Member>>) -> i32>,
                > = *__thrown;
                {
                    temporary!(__tmp_141: Member = ZeroInitialization::zero_init());
                    {
                        let _out: *mut std_basic_ostream_char__std_char_traits_char__ =
                            &mut (*((std_basic_ostream_char__std_char_traits_char__::operator_shl_9(
                                LvalueRef::bind(
                                    &raw mut (*&mut **std::cell::LazyCell::force_mut(
                                        &mut *&raw mut cout_222,
                                    )),
                                ),
                                m.call(LvalueRef::bind(temporary!(
                                    __tmp_141 = Member { value: 8 }
                                ))),
                            ))
                            .as_ptr()
                                as *mut std_basic_ostream_char__std_char_traits_char__));
                        operator_shl_191(LvalueRef::bind(_out), '\n' as libc::c_char)
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["St9exception"], || unsafe {
        match ::libcc2rs::catch::<()>(&["..."], || unsafe {
            ::libcc2rs::throw_unsafe(
                Box::leak(Box::new(1)) as *mut i32,
                "int",
                [("i", |__p| Box::new(__p))],
            );
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                {
                    temporary!(__tmp_142: std_runtime_error = ZeroInitialization::zero_init());
                    {
                        temporary!(
                            __tmp_142,
                            std_runtime_error::constructor_2(&raw mut __tmp_142, c"outer".as_ptr())
                        );
                        throw_with_nested_2(RvalueRef::bind(&mut __tmp_142))
                    }
                };
            }
            _ => unreachable!(),
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_exception>("St9exception") {
                let e: *const std_exception = __thrown;
                {
                    let _out: *mut std_basic_ostream_char__std_char_traits_char__ =
                        &mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut cout_222));
                    operator_shl_192(
                        LvalueRef::bind(_out),
                        std_exception::what_virtual(LvalueRef::bind(&raw const (*e))),
                    )
                };
                match ::libcc2rs::catch::<()>(&["i"], || unsafe {
                    rethrow_if_nested_4(LvalueRef::bind(e));
                    ::libcc2rs::Flow::Next
                }) {
                    Ok(::libcc2rs::Flow::Next) => {}
                    Err(__caught) => {
                        if let Some(__thrown) = __caught.get::<*mut i32>("i") {
                            let mut i: i32 = *__thrown;
                            {
                                let _out: *mut std_basic_ostream_char__std_char_traits_char__  = & mut ( * ((std_basic_ostream_char__std_char_traits_char__ :: operator_shl_9 ( LvalueRef::bind(&raw mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut cout_222)) ) , i , ) ).as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__ ) ) ;
                                operator_shl_191(LvalueRef::bind(_out), '\n' as libc::c_char)
                            };
                        } else {
                            unreachable!()
                        }
                    }
                    _ => unreachable!(),
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    let mut old: Option<unsafe fn()> =
        libcc2rs::set_terminate::<Option<unsafe fn()>>(Some(|| unsafe {}));
    {
        let _out: *mut std_basic_ostream_char__std_char_traits_char__ =
            &mut (*((std_basic_ostream_char__std_char_traits_char__::operator_shl_6(
                LvalueRef::bind(
                    &raw mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut cout_222)),
                ),
                (libcc2rs::get_terminate::<Option<unsafe fn()>>()) != (old),
            ))
            .as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__));
        operator_shl_191(LvalueRef::bind(_out), '\n' as libc::c_char)
    };
    libcc2rs::set_terminate::<Option<unsafe fn()>>(old);
}
pub unsafe fn tuples_287() {
    object!(
        t,
        std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___,
        |t| {
            temporary!(__tmp_143: (i16, *const libc::c_char) = ZeroInitialization::zero_init());
            std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_9_1(t, RvalueRef::bind(temporary!(__tmp_143 = (   2 as i16    ,  c"two" .as_ptr()  ) ) ))
        }
    );
    {
        temporary!(__tmp_144: (i32, Vec<libc::c_char>) = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_144 = (
                    3,
                    std::slice::from_raw_parts(
                        c"three".as_ptr(),
                        (0..)
                            .take_while(|&i| *(c"three".as_ptr()).add(i) != 0)
                            .count()
                            + 1
                    )
                    .to_vec()
                )
            );
            std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_assign_24_int_class_std_basic_string_char__0 ( LvalueRef::bind(&raw mut t ) , RvalueRef ::bind ( & mut __tmp_144 ) , )
        }
    };
    {
        let _out: *mut std_basic_ostream_char__std_char_traits_char__ = &mut (*(({
            let _out: *mut std_basic_ostream_char__std_char_traits_char__ =
                &mut (*((std_basic_ostream_char__std_char_traits_char__::operator_shl_9(
                    LvalueRef::bind(
                        &raw mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut cout_222)),
                    ),
                    *((get_57(LvalueRef::bind(&mut t))).as_ptr() as *mut i32),
                ))
                .as_ptr()
                    as *mut std_basic_ostream_char__std_char_traits_char__));
            let _text: *const Vec<libc::c_char> =
                (get_58(LvalueRef::bind(&mut t))).as_ptr() as *mut Vec<libc::c_char>;
            operator_shl_194(LvalueRef::bind(_out), LvalueRef::bind(_text))
        })
        .as_ptr()
            as *mut std_basic_ostream_char__std_char_traits_char__));
        operator_shl_191(LvalueRef::bind(_out), '\n' as libc::c_char)
    };
    object!(u, std_tuple_long__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_6_1(LvalueRef::bind(& t )));
    {
        let _out: *mut std_basic_ostream_char__std_char_traits_char__  = & mut ( * ((  { let __object = &raw mut ( * ((  { let __object = &raw mut ( * ((std_basic_ostream_char__std_char_traits_char__ :: operator_shl_6 ( LvalueRef::bind(&raw mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut cout_222)) ) ,     { let _a: *const std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___  = & t ; operator_eq_66 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & u ) , ) }     , ) ).as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__ ) ) ; let _value: bool  =   libcc2rs::is_lt(   { let _a: *const std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___  = & t ; operator_cmp_72 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & u ) , ) }    )   ; std_basic_ostream_char__std_char_traits_char__ :: operator_shl_6 ( LvalueRef::bind(__object) , _value , ) }   ).as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__ ) ) ; let _value: bool  =   libcc2rs::is_eq(     { let _a: *const std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___  = & t ; operator_cmp_72 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & u ) , ) }      )   ; std_basic_ostream_char__std_char_traits_char__ :: operator_shl_6 ( LvalueRef::bind(__object) , _value , ) }   ).as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__ ) ) ;
        operator_shl_191(LvalueRef::bind(_out), '\n' as libc::c_char)
    };
    let mut a: i32 = 1;
    let mut b: i32 = 2;
    {
        temporary!(__tmp_145: std_tuple_int_ref__int_ref_ = ZeroInitialization::zero_init());
        temporary!(__tmp_146: std_tuple_int__int_ = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_146 = make_tuple_61(LvalueRef::bind(&mut b), LvalueRef::bind(&mut a),)
            );
            std_tuple_int_ref__int_ref_::operator_assign_22_int_int_0(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_145 = tie_62(LvalueRef::bind(&mut a), LvalueRef::bind(&mut b),)
                    ))),
                ),
                RvalueRef::bind(&mut __tmp_146),
            )
        }
    };
    {
        let _out: *mut std_basic_ostream_char__std_char_traits_char__  = & mut ( * ((std_basic_ostream_char__std_char_traits_char__ :: operator_shl_12 ( LvalueRef::bind(&raw mut ( * ((std_basic_ostream_char__std_char_traits_char__ :: operator_shl_9 ( LvalueRef::bind(&raw mut ( * ((std_basic_ostream_char__std_char_traits_char__ :: operator_shl_9 ( LvalueRef::bind(&raw mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut cout_222)) ) , a , ) ).as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__ ) ) ) , b , ) ).as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__ ) ) ) ,   (4 as usize ) as u64   , ) ).as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__ ) ) ;
        operator_shl_191(LvalueRef::bind(_out), '\n' as libc::c_char)
    };
}
pub unsafe fn pointers_288() {
    object!(a, std_unique_ptr_int__std_default_delete_int__, |a| {
        temporary!(__tmp_147: i32 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_147 = 1);
            make_unique_225(a, RvalueRef::bind(&mut __tmp_147))
        }
    });
    object!(
        n,
        std_unique_ptr_int__std_default_delete_int__::construct_1()
    );
    {
        let __chain0: *mut std_basic_ostream_char__std_char_traits_char__ = &mut (*(({
            let __object = &raw mut (*(({
                let __object =
                    &raw mut (*((std_basic_ostream_char__std_char_traits_char__::operator_shl_6(
                        LvalueRef::bind(
                            &raw mut (*&mut **std::cell::LazyCell::force_mut(
                                &mut *&raw mut cout_222,
                            )),
                        ),
                        !({
                            let _p: *const std_unique_ptr_int__std_default_delete_int__ = &a;
                            operator_eq_223(LvalueRef::bind(_p), std::ptr::null_mut())
                        }),
                    ))
                    .as_ptr()
                        as *mut std_basic_ostream_char__std_char_traits_char__));
                let _value: bool = {
                    let _p: *const std_unique_ptr_int__std_default_delete_int__ = &n;
                    operator_eq_223(LvalueRef::bind(_p), std::ptr::null_mut())
                };
                std_basic_ostream_char__std_char_traits_char__::operator_shl_6(
                    LvalueRef::bind(__object),
                    _value,
                )
            })
            .as_ptr()
                as *mut std_basic_ostream_char__std_char_traits_char__));
            let _value: bool = libcc2rs::is_lt({
                let _a: *const std_unique_ptr_int__std_default_delete_int__ = &n;
                operator_cmp_224(LvalueRef::bind(_a), LvalueRef::bind(&a))
            });
            std_basic_ostream_char__std_char_traits_char__::operator_shl_6(
                LvalueRef::bind(__object),
                _value,
            )
        })
        .as_ptr()
            as *mut std_basic_ostream_char__std_char_traits_char__));
        {
            let _out: *mut std_basic_ostream_char__std_char_traits_char__ =
                &mut (*((std_basic_ostream_char__std_char_traits_char__::operator_shl_6(
                    LvalueRef::bind(&raw mut (*__chain0)),
                    libcc2rs::is_gt({
                        let _a: *const std_unique_ptr_int__std_default_delete_int__ = &a;
                        operator_cmp_224(LvalueRef::bind(_a), LvalueRef::bind(&n))
                    }),
                ))
                .as_ptr()
                    as *mut std_basic_ostream_char__std_char_traits_char__));
            operator_shl_191(LvalueRef::bind(_out), '\n' as libc::c_char)
        };
    }
    object!(s, std_unordered_set_std_unique_ptr_int__std_default_delete_int____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int____::constructor_1());
    {
        let mut __v: (
            std___cpp2rust_hash_iterator_std_unique_ptr_int__std_default_delete_int____true_,
            bool,
        ) = ZeroInitialization::zero_init();
        std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_::insert_42 ( LvalueRef::bind(&raw mut s . __base ) , &raw mut __v , RvalueRef ::bind ( & mut a ) , ) ;
    };
    {
        temporary!(__tmp_148: std_unique_ptr_int__std_default_delete_int__ = ZeroInitialization::zero_init());
        {
            let _out: *mut std_basic_ostream_char__std_char_traits_char__  = & mut ( * ((  { let __object = &raw mut ( * ((std_basic_ostream_char__std_char_traits_char__ :: operator_shl_12 ( LvalueRef::bind(&raw mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut cout_222)) ) ,   std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_::size ( LvalueRef::bind(&raw const s . __base ) , ) as u64   , ) ).as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__ ) ) ; let _value: u64  =   ( { let __object = &raw const s . __base ; temporary!(__tmp_148, std_unique_ptr_int__std_default_delete_int__::constructor_2_2(&raw mut __tmp_148, std::ptr::null_mut() ) ); std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_::count ( LvalueRef::bind(__object) , LvalueRef ::bind ( & mut __tmp_148 ) , ) } ) as u64   ; std_basic_ostream_char__std_char_traits_char__ :: operator_shl_12 ( LvalueRef::bind(__object) , _value , ) }   ).as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__ ) ) ;
            operator_shl_191(LvalueRef::bind(_out), '\n' as libc::c_char)
        }
    };
    object!(arr, std_shared_ptr_intarrarr_, |arr| {
        temporary!(__tmp_149: CxxAllocator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_150: i32 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_149 = CxxAllocator::zero_init());
            temporary!(__tmp_150 = 7);
            allocate_shared_243(
                arr,
                LvalueRef::bind(&mut __tmp_149),
                3_usize,
                LvalueRef::bind(&mut __tmp_150),
            )
        }
    });
    object!(
        fixed,
        std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char__arr2arr_,
        |fixed| {
            temporary!(__tmp_151: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_151 = std::slice::from_raw_parts(
                        c"x".as_ptr(),
                        (0..).take_while(|&i| *(c"x".as_ptr()).add(i) != 0).count() + 1
                    )
                    .to_vec()
                );
                make_shared_242(fixed, LvalueRef::bind(&mut __tmp_151))
            }
        }
    );
    {
        let _out: *mut std_basic_ostream_char__std_char_traits_char__  = & mut ( * ((  { let __object = &raw mut ( * ((  { let _out: *mut std_basic_ostream_char__std_char_traits_char__  = & mut ( * ((std_basic_ostream_char__std_char_traits_char__ :: operator_shl_9 ( LvalueRef::bind(&raw mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut cout_222)) ) ,   * ((std_shared_ptr_intarrarr_ :: operator_index_32_int ( LvalueRef::bind(&raw const arr ) , 2_isize , ) ).as_ptr() as *mut i32 )   , ) ).as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__ ) ) ; operator_shl_194 ( LvalueRef ::bind ( _out ) , LvalueRef ::bind ( & ( * ((std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char__arr2arr_ :: operator_index_32_class_std_basic_string_char_ ( LvalueRef::bind(&raw const fixed ) , 1_isize , ) ).as_ptr() as *mut Vec<libc::c_char> ) ) ) , ) }   ).as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__ ) ) ; let _value: i64  = std_shared_ptr_intarrarr_::use_count ( LvalueRef::bind(&raw const arr ) , ) ; std_basic_ostream_char__std_char_traits_char__ :: operator_shl_11 ( LvalueRef::bind(__object) , _value , ) }   ).as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__ ) ) ;
        operator_shl_191(LvalueRef::bind(_out), '\n' as libc::c_char)
    };
}
pub unsafe fn others_289() {
    object!(
        s,
        std_basic_stringstream_char__std_char_traits_char___std_allocator_char__,
        |s| {
            temporary!(__tmp_152: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_basic_stringstream_char__std_char_traits_char___std_allocator_char__::constructor_3(
                s,
                LvalueRef::bind(temporary!(
                    __tmp_152 = std::slice::from_raw_parts(
                        c"10110x".as_ptr(),
                        (0..)
                            .take_while(|&i| *(c"10110x".as_ptr()).add(i) != 0)
                            .count()
                            + 1
                    )
                    .to_vec()
                )),
                {
                    let _a: std__Ios_Openmode = 8 as std__Ios_Openmode;
                    operator_bitor_121(_a, 16 as std__Ios_Openmode)
                },
            )
        }
    );
    let mut bits: std_bitset_4_ = <std_bitset_4_>::default();
    {
        let _is: *mut std_basic_istream_char__std_char_traits_char__ = &mut s.__base.__base;
        operator_shr_200(LvalueRef::bind(_is), LvalueRef::bind(&mut bits))
    };
    {
        let __chain0: *mut std_basic_ostream_char__std_char_traits_char__ = &mut (*(({
            let _out: *mut std_basic_ostream_char__std_char_traits_char__ = &mut (*(({
                let _out: *mut std_basic_ostream_char__std_char_traits_char__ = &mut (*(({
                    let _os: *mut std_basic_ostream_char__std_char_traits_char__ =
                        &mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut cout_222));
                    operator_shl_199(LvalueRef::bind(_os), LvalueRef::bind(&bits))
                })
                .as_ptr()
                    as *mut std_basic_ostream_char__std_char_traits_char__));
                operator_shl_191(LvalueRef::bind(_out), ' ' as libc::c_char)
            })
            .as_ptr()
                as *mut std_basic_ostream_char__std_char_traits_char__));
            operator_shl_191(
                LvalueRef::bind(_out),
                std_basic_istream_char__std_char_traits_char__::peek(LvalueRef::bind(
                    &raw mut s.__base.__base,
                )) as libc::c_char,
            )
        })
        .as_ptr()
            as *mut std_basic_ostream_char__std_char_traits_char__));
        {
            temporary!(__tmp_153: std_bitset_4_ = ZeroInitialization::zero_init());
            temporary!(__tmp_154: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                let _out: *mut std_basic_ostream_char__std_char_traits_char__  = & mut ( * ((  { let _out: *mut std_basic_ostream_char__std_char_traits_char__  = & mut ( * ((  { let _os: *mut std_basic_ostream_char__std_char_traits_char__  = __chain0 ; temporary!(__tmp_153 =   std_bitset_4_ :: operator_shr ( LvalueRef::bind(&raw const bits ) , 1_usize , )   ); operator_shl_199 ( LvalueRef ::bind ( _os ) , LvalueRef ::bind ( & mut __tmp_153 ) , ) }   ).as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__ ) ) ; temporary!(__tmp_154, std_bitset_4_::to_string_30_char_struct_std_char_traits_char__class_std_allocator_char_ ( LvalueRef::bind(&raw const bits ) , &raw mut __tmp_154 ,   '.' as libc::c_char   ,   '#' as libc::c_char   , ) ); operator_shl_194 ( LvalueRef ::bind ( _out ) , LvalueRef ::bind ( & mut __tmp_154 ) , ) }   ).as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__ ) ) ;
                operator_shl_191(LvalueRef::bind(_out), '\n' as libc::c_char)
            }
        };
    }
    let mut order: libcc2rs::PartialOrdering =
        libcc2rs::PartialOrdering::from(std::cmp::PartialOrd::partial_cmp(&(1.5_f64), &(2.5_f64)));
    {
        let __chain0: *mut std_basic_ostream_char__std_char_traits_char__ = &mut (*(({
            let __object = &raw mut (*(({
                let __object =
                    &raw mut (*((std_basic_ostream_char__std_char_traits_char__::operator_shl_6(
                        LvalueRef::bind(
                            &raw mut (*&mut **std::cell::LazyCell::force_mut(
                                &mut *&raw mut cout_222,
                            )),
                        ),
                        libcc2rs::is_lt(order),
                    ))
                    .as_ptr()
                        as *mut std_basic_ostream_char__std_char_traits_char__));
                let _value: bool = libcc2rs::is_gt(order);
                std_basic_ostream_char__std_char_traits_char__::operator_shl_6(
                    LvalueRef::bind(__object),
                    _value,
                )
            })
            .as_ptr()
                as *mut std_basic_ostream_char__std_char_traits_char__));
            let _value: bool = libcc2rs::is_gt((order).reverse());
            std_basic_ostream_char__std_char_traits_char__::operator_shl_6(
                LvalueRef::bind(__object),
                _value,
            )
        })
        .as_ptr()
            as *mut std_basic_ostream_char__std_char_traits_char__));
        {
            let _out: *mut std_basic_ostream_char__std_char_traits_char__ =
                &mut (*((std_basic_ostream_char__std_char_traits_char__::operator_shl_6(
                    LvalueRef::bind(&raw mut (*__chain0)),
                    libcc2rs::is_lt(order),
                ))
                .as_ptr()
                    as *mut std_basic_ostream_char__std_char_traits_char__));
            operator_shl_191(LvalueRef::bind(_out), '\n' as libc::c_char)
        };
    }
    object!(v, std_variant_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_4_1(& std::mem::transmute(*b"abc\0") ));
    {
        temporary!(__tmp_155: std_hash_std_variant_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ = ZeroInitialization::zero_init());
        {
            let _out: *mut std_basic_ostream_char__std_char_traits_char__  = & mut ( * ((  { let __object = &raw mut ( * ((std_basic_ostream_char__std_char_traits_char__ :: operator_shl_12 ( LvalueRef::bind(&raw mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut cout_222)) ) ,   std_variant_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::index ( LvalueRef::bind(&raw const v ) , ) as u64   , ) ).as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__ ) ) ; let _value: u64  =   ( std___cpp2rust_variant_hash_true__int__std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(& (*(&raw const ( * (temporary!(__tmp_155 = <std_hash_std_variant_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ >::default() ) ) ) . __base ).cast_mut().cast::<std___cpp2rust_variant_hash_true__int__std_basic_string_char__std_char_traits_char___std_allocator_char___ >()) ) , LvalueRef ::bind ( & v ) , ) ) . wrapping_rem ( 1_usize ) as u64   ; std_basic_ostream_char__std_char_traits_char__ :: operator_shl_12 ( LvalueRef::bind(__object) , _value , ) }   ).as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__ ) ) ;
            operator_shl_191(LvalueRef::bind(_out), '\n' as libc::c_char)
        }
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    binders_283();
    exceptions_284();
    tuples_287();
    pointers_288();
    others_289();
    0
}
pub unsafe fn make_exception_ptr_285(mut object: i32) -> ExceptionPtr {
    match ::libcc2rs::catch::<()>(&["..."], || unsafe {
        ::libcc2rs::throw_unsafe(
            Box::leak(Box::new(object)) as *mut i32,
            "int",
            [("i", |__p| Box::new(__p))],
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
pub unsafe fn make_exception_ptr_286(object: ParameterObject<Vec<libc::c_char>>) -> ExceptionPtr {
    let object = object.as_ptr() as *mut Vec<libc::c_char>;
    match ::libcc2rs::catch::<()>(&["..."], || unsafe {
        ::libcc2rs::throw_unsafe(
            Box::leak(Box::new((*object).clone())) as *mut Vec<libc::c_char>,
            "std::basic_string<char>",
            [(
                "NSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE",
                |__p| Box::new(__p),
            )],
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
pub unsafe fn throwing___throw_invalid_argument_198(mut what: *const libc::c_char) {
    ::libcc2rs::throw_unsafe(
        {
            let __p: *mut std_invalid_argument =
                Box::leak(Box::new(<std_invalid_argument>::zero_init()));
            std_invalid_argument::constructor_2(__p, what);
            __p
        },
        "std::invalid_argument",
        [
            ("St16invalid_argument", |__p| Box::new(__p)),
            ("St11logic_error", |__p| {
                Box::new(base_ptr!(__p, __base) as *mut std_logic_error)
            }),
            ("St9exception", |__p| {
                Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
            }),
        ],
    );
}
pub unsafe fn throwing___throw_length_error_290(mut what: *const libc::c_char) {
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
pub unsafe fn throwing___throw_out_of_range_195(mut what: *const libc::c_char) {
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
pub unsafe fn throwing___throw_bad_alloc_291() {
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
pub unsafe fn throwing___throw_bad_array_new_length_292() {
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
pub unsafe fn checked_array_size_205(mut n: usize) -> usize {
    if (n)
        > (((-1_i32 as usize) as u64)
            .wrapping_div(::std::mem::size_of::<*mut std___cpp2rust_hash_link>() as u64)
            as usize)
    {
        throwing___throw_bad_array_new_length_292();
    }
    if (((n as u64).wrapping_mul(::std::mem::size_of::<*mut std___cpp2rust_hash_link>() as u64))
        >> (47))
        != (0_u64)
    {
        throwing___throw_bad_alloc_291();
    }
    return n;
}
pub unsafe fn throwing___throw_bad_variant_access_280() {
    ::libcc2rs::throw_unsafe(
        {
            let __p: *mut std_bad_variant_access =
                Box::leak(Box::new(<std_bad_variant_access>::zero_init()));
            std_bad_variant_access::constructor_1(__p);
            __p
        },
        "std::bad_variant_access",
        [
            ("St18bad_variant_access", |__p| Box::new(__p)),
            ("St9exception", |__p| {
                Box::new(base_ptr!(__p, __base) as *mut std_exception)
            }),
        ],
    );
}
pub unsafe fn throwing_allocator_allocate_293(
    self_: LvalueRef<CxxAllocator<std___cpp2rust_locale_facet>>,
    mut n: usize,
) -> *mut std___cpp2rust_locale_facet {
    let self_ = self_.as_ptr() as *mut CxxAllocator<std___cpp2rust_locale_facet>;
    if (n)
        > ((9223372036854775807_usize as u64)
            .wrapping_div(::std::mem::size_of::<std___cpp2rust_locale_facet>() as u64)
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
        > ((((1_usize) << (47)) as u64)
            .wrapping_div(::std::mem::size_of::<std___cpp2rust_locale_facet>() as u64)
            as usize)
    {
        throwing___throw_bad_alloc_291();
    }
    return <CxxAllocator<std___cpp2rust_locale_facet> as Cpp17Allocator>::allocate(
        (self_).bind_lvalue(),
        n,
    );
}
pub unsafe fn throwing_allocator_allocate_294(
    self_: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut n: usize,
) -> *mut Vec<libc::c_char> {
    let self_ = self_.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    if (n)
        > ((9223372036854775807_usize as u64)
            .wrapping_div(::std::mem::size_of::<Vec<libc::c_char>>() as u64) as usize)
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
        > ((((1_usize) << (47)) as u64)
            .wrapping_div(::std::mem::size_of::<Vec<libc::c_char>>() as u64) as usize)
    {
        throwing___throw_bad_alloc_291();
    }
    return <CxxAllocator<Vec<libc::c_char>> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn throwing_allocator_allocate_295(
    self_: LvalueRef<CxxAllocator<libc::c_char>>,
    mut n: usize,
) -> *mut libc::c_char {
    let self_ = self_.as_ptr() as *mut CxxAllocator<libc::c_char>;
    if (n)
        > ((9223372036854775807_usize as u64)
            .wrapping_div(::std::mem::size_of::<libc::c_char>() as u64) as usize)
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
        > ((((1_usize) << (47)) as u64).wrapping_div(::std::mem::size_of::<libc::c_char>() as u64)
            as usize)
    {
        throwing___throw_bad_alloc_291();
    }
    return <CxxAllocator<libc::c_char> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn throwing_allocator_allocate_296(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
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
        throwing___throw_bad_alloc_291();
    }
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn throwing_allocator_allocate_297(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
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
        throwing___throw_bad_alloc_291();
    }
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_traits_allocate_234(
    allocator: LvalueRef<CxxAllocator<i32>>,
    mut size: usize,
) -> *mut i32 {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<i32>;
    return throwing_allocator_allocate_297(LvalueRef::bind(allocator), size);
}
pub unsafe fn allocator_traits_allocate_237(
    allocator: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut size: usize,
) -> *mut Vec<libc::c_char> {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    return throwing_allocator_allocate_294(LvalueRef::bind(allocator), size);
}
pub unsafe fn allocator_traits_deallocate_236(
    allocator: LvalueRef<CxxAllocator<i32>>,
    mut pointer: *mut i32,
    mut size: usize,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<i32>;
    <CxxAllocator<i32> as Cpp17Allocator>::deallocate((allocator).bind_lvalue(), pointer, size);
}
pub unsafe fn allocator_traits_deallocate_239(
    allocator: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut pointer: *mut Vec<libc::c_char>,
    mut size: usize,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    <CxxAllocator<Vec<libc::c_char>> as Cpp17Allocator>::deallocate(
        (allocator).bind_lvalue(),
        pointer,
        size,
    );
}
pub unsafe fn __allocator_construct_298(
    mut _a0: i64,
    _a1: LvalueRef<CxxAllocator<i32>>,
    mut object: *mut i32,
    args: LvalueRef<Const<i32>>,
) {
    let _a1 = _a1.as_ptr() as *mut CxxAllocator<i32>;
    let args = args.as_ptr() as *const i32;
    {
        let __p: *mut i32 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn __allocator_construct_299(
    mut _a0: i64,
    _a1: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut object: *mut Vec<libc::c_char>,
    args: LvalueRef<Const<Vec<libc::c_char>>>,
) {
    let _a1 = _a1.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    let args = args.as_ptr() as *const Vec<libc::c_char>;
    {
        let __p: *mut Vec<libc::c_char> = (object as *mut ::libc::c_void).cast();
        (__p).write((*args).clone());
        __p
    };
}
pub unsafe fn allocator_traits_construct_231(
    allocator: LvalueRef<CxxAllocator<i32>>,
    mut object: *mut i32,
    args: LvalueRef<Const<i32>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<i32>;
    let args = args.as_ptr() as *const i32;
    __allocator_construct_298(
        0_i64,
        LvalueRef::bind(allocator),
        object,
        LvalueRef::bind(args),
    );
}
pub unsafe fn allocator_traits_construct_233(
    allocator: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut object: *mut Vec<libc::c_char>,
    args: LvalueRef<Const<Vec<libc::c_char>>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    let args = args.as_ptr() as *const Vec<libc::c_char>;
    __allocator_construct_299(
        0_i64,
        LvalueRef::bind(allocator),
        object,
        LvalueRef::bind(args),
    );
}
pub unsafe fn __allocator_destroy_300(
    mut _a0: i64,
    _a1: LvalueRef<CxxAllocator<i32>>,
    mut object: *mut i32,
) {
    let _a1 = _a1.as_ptr() as *mut CxxAllocator<i32>;
}
pub unsafe fn __allocator_destroy_301(
    mut _a0: i64,
    _a1: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut object: *mut Vec<libc::c_char>,
) {
    let _a1 = _a1.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    Destructible::destroy(ReferenceBinding::bind_lvalue(object));
}
pub unsafe fn allocator_traits_destroy_227(
    allocator: LvalueRef<CxxAllocator<i32>>,
    mut object: *mut i32,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<i32>;
    __allocator_destroy_300(0_i64, LvalueRef::bind(allocator), object);
}
pub unsafe fn allocator_traits_destroy_229(
    allocator: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut object: *mut Vec<libc::c_char>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    __allocator_destroy_301(0_i64, LvalueRef::bind(allocator), object);
}
pub unsafe fn allocator_operator_EqualEqual_302(
    _a0: LvalueRef<Const<CxxAllocator<std___cpp2rust_locale_facet>>>,
    _a1: LvalueRef<Const<CxxAllocator<std___cpp2rust_locale_facet>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<std___cpp2rust_locale_facet>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<std___cpp2rust_locale_facet>;
    return true;
}
pub unsafe fn allocator_operator_EqualEqual_303(
    _a0: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    _a1: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    return true;
}
pub unsafe fn basic_string_construct_187(
    __return: *mut Vec<libc::c_char>,
    mut first : std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____,
    mut last : std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____,
    _a2: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
) {
    let _a2 = _a2.as_ptr() as *const CxxAllocator<libc::c_char>;
    let mut string: Vec<libc::c_char> = vec![0];
    let _dtor_string = DestroyGuard::new(&raw mut string);
    'loop_: while !({
        let _a: *const std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  = & first ;
        operator_eq_5(LvalueRef::bind(_a), LvalueRef::bind(&last))
    }) {
        'for_body: {
            {
                let mut __tmp_156 = {
                    * ((std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ :: operator_deref ( LvalueRef::bind(&raw const first ) , ) ).as_ptr() as *mut libc::c_char )
                };
                (string).pop();
                (string).push(__tmp_156);
                (string).push(0)
            };
        }
        std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ :: operator_inc_8 ( LvalueRef::bind(&raw mut first ) , ) ;
    }
    __return.write(std::mem::replace(&mut string, vec![0]));
    return;
}pub unsafe fn basic_string_rbegin_185 ( self_: LvalueRef<Vec<libc::c_char> >, ) -> std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____{
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    {
        temporary!(__tmp_157: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        return {
            let mut __v: std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  = ZeroInitialization::zero_init();
            std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_157 = RandomAccessIterator::Vec((  * self_   ).as_mut_ptr().add((  * self_   ).len() - 1)) )) ) ;
            __v
        };
    };
}pub unsafe fn basic_string_rend_186 ( self_: LvalueRef<Vec<libc::c_char> >, ) -> std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____{
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    {
        temporary!(__tmp_158: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        return {
            let mut __v: std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  = ZeroInitialization::zero_init();
            std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_158 = RandomAccessIterator::Vec((  * self_   ).as_mut_ptr()) )) ) ;
            __v
        };
    };
}
pub unsafe fn basic_string_insert_189(
    __return: *mut RandomAccessIterator<libc::c_char>,
    self_: LvalueRef<Vec<libc::c_char>>,
    position: ParameterObject<RandomAccessIterator<libc::c_char>>,
    mut c: libc::c_char,
) {
    let position = position.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    let mut pos: usize = {
        temporary!(__tmp_160: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        (match (
            temporary!(__tmp_160 = RandomAccessIterator::Vec((*self_).as_ptr().cast_mut()))
                as *const RandomAccessIterator<libc::c_char>,
        ) {
            (__tmp_159,) => {
                let mut __r: isize = 0;
                Subtraction::subtraction(
                    &raw mut __r,
                    (position).bind_lvalue_const(),
                    (__tmp_159).bind_lvalue_const(),
                );
                __r
            }
        }) as usize
    };
    {
        temporary!(__tmp_161: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_161 = vec![c; (1_usize) as usize]
                    .iter()
                    .cloned()
                    .chain(std::iter::once(0))
                    .collect::<Vec<_>>()
            );
            throwing_basic_string_insert_304(
                LvalueRef::bind(self_),
                pos,
                LvalueRef::bind(&mut __tmp_161),
            )
        }
    };
    Addition::addition(
        __return,
        (&mut (RandomAccessIterator::Vec((*self_).as_mut_ptr()))).bind_lvalue_const(),
        (&(pos as isize)).bind_lvalue_const(),
    );
    return;
}
pub unsafe fn basic_string_get_allocator_244(
    __return: *mut CxxAllocator<libc::c_char>,
    _a0: LvalueRef<Const<Vec<libc::c_char>>>,
) {
    let _a0 = _a0.as_ptr() as *const Vec<libc::c_char>;
    __return.write(CxxAllocator::zero_init());
    return;
}
pub unsafe fn char_traits_eq_197(
    a: LvalueRef<Const<libc::c_char>>,
    b: LvalueRef<Const<libc::c_char>>,
) -> bool {
    let a = a.as_ptr() as *const libc::c_char;
    let b = b.as_ptr() as *const libc::c_char;
    return ((*a) as i32) == ((*b) as i32);
}
pub unsafe fn char_traits_length_193(mut chars: *const libc::c_char) -> usize {
    let mut n: usize = 0_usize;
    'loop_: while ((*chars.offset((n) as isize)) as i32) != ((0 as libc::c_char) as i32) {
        n.prefix_inc();
    }
    return n;
}
pub unsafe fn char_traits_copy_164(
    mut to: *mut libc::c_char,
    mut from: *const libc::c_char,
    mut n: usize,
) -> *mut libc::c_char {
    {
        let mut i: usize = 0_usize;
        'loop_: while (i) < (n) {
            'for_body: {
                (*to.offset((i) as isize)) = *from.offset((i) as isize);
            }
            i.prefix_inc();
        }
    }
    return to;
}
pub unsafe fn char_traits_eof_161() -> i32 {
    return -1_i32 as i32;
}
pub unsafe fn char_traits_to_int_type_163(c: LvalueRef<Const<libc::c_char>>) -> i32 {
    let c = c.as_ptr() as *const libc::c_char;
    {
        return ((*c) as u8) as i32;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn char_traits_to_char_type_165(c: LvalueRef<Const<i32>>) -> libc::c_char {
    let c = c.as_ptr() as *const i32;
    return (*c) as libc::c_char;
}
pub unsafe fn char_traits_eq_int_type_162(
    a: LvalueRef<Const<i32>>,
    b: LvalueRef<Const<i32>>,
) -> bool {
    let a = a.as_ptr() as *const i32;
    let b = b.as_ptr() as *const i32;
    return (*a) == (*b);
}
pub unsafe fn char_traits_not_eof_245(c: LvalueRef<Const<i32>>) -> i32 {
    let c = c.as_ptr() as *const i32;
    return if (*c) == (-1_i32 as i32) { 0 } else { *c };
}
pub unsafe fn check_position_305(
    self_: LvalueRef<Const<Vec<libc::c_char>>>,
    mut pos: usize,
    mut name: *const libc::c_char,
) {
    let self_ = self_.as_ptr() as *const Vec<libc::c_char>;
    if (pos) > ((*self_).len() - 1) {
        {
            temporary!(__tmp_163: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_164: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_162: Vec<libc::c_char> = ZeroInitialization::zero_init());
            throwing___throw_out_of_range_195(
                (*temporary!(
                    __tmp_162 = {
                        let mut __tmp2 = {
                            let mut __s = {
                                let mut __tmp2 = {
                                    let mut __s = {
                                        let mut __tmp2 = {
                                            let mut __tmp2 = std::slice::from_raw_parts(
                                                c"basic_string::".as_ptr(),
                                                (0..)
                                                    .take_while(|&i| {
                                                        *(c"basic_string::".as_ptr()).add(i) != 0
                                                    })
                                                    .count()
                                                    + 1,
                                            )
                                            .to_vec();
                                            __tmp2.pop();
                                            __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                                                name,
                                                (0..).position(|i| *(name).add(i) == 0).unwrap(),
                                            ));
                                            __tmp2.push(0);
                                            __tmp2
                                        };
                                        __tmp2.pop();
                                        __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                                            c": __pos (which is ".as_ptr(),
                                            (0..)
                                                .position(|i| {
                                                    *(c": __pos (which is ".as_ptr()).add(i) == 0
                                                })
                                                .unwrap(),
                                        ));
                                        __tmp2.push(0);
                                        __tmp2
                                    };
                                    __s.append_chars(
                                        (*temporary!(
                                            __tmp_163 = u64::format_into(
                                                pos as u64,
                                                &mut std::fmt::NumBuffer::new()
                                            )
                                            .bytes()
                                            .map(|__b| __b as libc::c_char)
                                            .chain([0])
                                            .collect::<Vec<_>>()
                                        ))
                                        .chars(),
                                    );
                                    __s
                                };
                                __tmp2.pop();
                                __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                                    c") > this->size() (which is ".as_ptr(),
                                    (0..)
                                        .position(|i| {
                                            *(c") > this->size() (which is ".as_ptr()).add(i) == 0
                                        })
                                        .unwrap(),
                                ));
                                __tmp2.push(0);
                                __tmp2
                            };
                            __s.append_chars(
                                (*temporary!(
                                    __tmp_164 = u64::format_into(
                                        ((*self_).len() - 1) as u64,
                                        &mut std::fmt::NumBuffer::new()
                                    )
                                    .bytes()
                                    .map(|__b| __b as libc::c_char)
                                    .chain([0])
                                    .collect::<Vec<_>>()
                                ))
                                .chars(),
                            );
                            __s
                        };
                        __tmp2.pop();
                        __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                            c")".as_ptr(),
                            (0..).position(|i| *(c")".as_ptr()).add(i) == 0).unwrap(),
                        ));
                        __tmp2.push(0);
                        __tmp2
                    }
                ))
                .as_ptr(),
            )
        };
    }
}
pub unsafe fn throwing_basic_string_substr_97(
    __return: *mut Vec<libc::c_char>,
    self_: LvalueRef<Const<Vec<libc::c_char>>>,
    mut pos: usize,
    mut n: usize,
) {
    let self_ = self_.as_ptr() as *const Vec<libc::c_char>;
    check_position_305(LvalueRef::bind(self_), pos, c"substr".as_ptr());
    __return.write({
        let __range = (pos)..::std::cmp::min((pos).saturating_add(n), (*self_).len() - 1);
        let mut __tmp1 = (&(*self_))[__range].to_vec();
        __tmp1.push(0);
        __tmp1
    });
    return;
}
pub unsafe fn throwing_basic_string_insert_304(
    self_: LvalueRef<Vec<libc::c_char>>,
    mut pos: usize,
    other: LvalueRef<Const<Vec<libc::c_char>>>,
) -> LvalueRef<Vec<libc::c_char>> {
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    let other = other.as_ptr() as *const Vec<libc::c_char>;
    check_position_305(LvalueRef::bind(self_), pos, c"insert".as_ptr());
    return LvalueRef::bind({
        (*self_).insert_chars(pos, (*other).chars());
        &raw mut (*self_)
    });
}
pub unsafe fn check_memory_of_vector_306(mut n: usize) {
    if (n)
        > ((((1_usize) << (47)) as u64)
            .wrapping_div(::std::mem::size_of::<std___cpp2rust_locale_facet>() as u64)
            as usize)
    {
        throwing___throw_bad_alloc_291();
    }
}
pub unsafe fn check_memory_of_vector_307(mut n: usize) {
    if (n)
        > ((((1_usize) << (47)) as u64).wrapping_div(::std::mem::size_of::<libc::c_char>() as u64)
            as usize)
    {
        throwing___throw_bad_alloc_291();
    }
}
pub unsafe fn throwing_vector_construct_190(
    __return: *mut CxxVector<libc::c_char>,
    mut n: usize,
    allocator: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<libc::c_char>;
    if (n)
        > ((9223372036854775807_usize as u64)
            .wrapping_div(::std::mem::size_of::<libc::c_char>() as u64) as usize)
    {
        throwing___throw_length_error_290(
            c"cannot create std::vector larger than max_size()".as_ptr(),
        );
    }
    check_memory_of_vector_307(n);
    Constructor::construct(__return, (n,));
    return;
}
pub unsafe fn throwing_vector_resize_93(
    self_: LvalueRef<CxxVector<std___cpp2rust_locale_facet>>,
    mut n: usize,
) {
    let self_ = self_.as_ptr() as *mut CxxVector<std___cpp2rust_locale_facet>;
    if (n) > ((*self_).max_size()) {
        throwing___throw_length_error_290(c"vector::_M_default_append".as_ptr());
    }
    check_memory_of_vector_306(n);
    CxxVector::resize((self_).bind_lvalue(), n);
}
pub unsafe fn throwing_vector_resize_246(self_: LvalueRef<CxxVector<libc::c_char>>, mut n: usize) {
    let self_ = self_.as_ptr() as *mut CxxVector<libc::c_char>;
    if (n) > ((*self_).max_size()) {
        throwing___throw_length_error_290(c"vector::_M_default_append".as_ptr());
    }
    check_memory_of_vector_307(n);
    CxxVector::resize((self_).bind_lvalue(), n);
}
impl Constructor<(RvalueRef<Self>,)> for std_locale {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        std_locale::constructor_2(__return, LvalueRef::bind(args));
    }
}
impl Swappable
    for std___cpp2rust_hash_iterator_std_unique_ptr_int__std_default_delete_int____true_
{
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_hash_iterator_std_unique_ptr_int__std_default_delete_int____true_
{
    type IndirectionResult = LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>;
    unsafe fn indirection(
        a: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>> {
        let a = a.as_ptr() as *const Self;
        LvalueRef::bind(
            &(*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *const std_unique_ptr_int__std_default_delete_int__)),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_hash_iterator_std_unique_ptr_int__std_default_delete_int____true_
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
    for std___cpp2rust_hash_iterator_std_unique_ptr_int__std_default_delete_int____true_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_hash_std_unique_ptr_int__std_default_delete_int___ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std_equal_to_std_unique_ptr_int__std_default_delete_int___
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<()> for std___cpp2rust_locale_facet {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std___cpp2rust_locale_facet {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_locale_facet {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_hash_iterator_std_unique_ptr_int__std_default_delete_int____true_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_hash_iterator_std_unique_ptr_int__std_default_delete_int____true_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct __locale_data;
impl CopyAssignable for std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_ { unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("std___cpp2rust_hash_table_std_unique_ptr_int__std_default_delete_int____std_unique_ptr_int__std_default_delete_int____std___cpp2rust_key_of_set_std_unique_ptr_int__std_default_delete_int_____std_hash_std_unique_ptr_int__std_default_delete_int_____std_equal_to_std_unique_ptr_int__std_default_delete_int_____std_allocator_std_unique_ptr_int__std_default_delete_int_____true_::copy_assign is never defined") } }
impl MoveAssignable for std_basic_iostream_char__std_char_traits_char__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_iostream_char__std_char_traits_char__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_basic_stringstream_char__std_char_traits_char___std_allocator_char__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_stringstream_char__std_char_traits_char___std_allocator_char__::move_assign is never defined"
        )
    }
}
impl CopyAssignable for std_bitset_4__reference {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_bitset_4__reference::copy_assign is never defined")
    }
}
impl CopyAssignable for std_shared_ptr_intarrarr_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_intarrarr_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_shared_ptr_intarrarr_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_intarrarr_::move_assign is never defined")
    }
}
impl CopyAssignable
    for std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char__arr2arr_
{
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char__arr2arr_::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char__arr2arr_
{
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char__arr2arr_::move_assign is never defined"
        )
    }
}
impl CopyAssignable for std_tuple_int__int_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__int_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_int__int_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__int_::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_int__int__int_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__int__int_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_int__int__int_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__int__int_::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_int__std___cpp2rust_placeholder_1___int_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_tuple_int__std___cpp2rust_placeholder_1___int_::copy_assign is never defined"
        )
    }
}
impl MoveAssignable for std_tuple_int__std___cpp2rust_placeholder_1___int_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_tuple_int__std___cpp2rust_placeholder_1___int_::move_assign is never defined"
        )
    }
}
impl CopyAssignable
    for std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::move_assign is never defined"
        )
    }
}
impl CopyAssignable for std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char____long__std_basic_string_char__std_char_traits_char___std_allocator_char___ { unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char____long__std_basic_string_char__std_char_traits_char___std_allocator_char___::copy_assign is never defined") } }
impl MoveAssignable for std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char____long__std_basic_string_char__std_char_traits_char___std_allocator_char___ { unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char____long__std_basic_string_char__std_char_traits_char___std_allocator_char___::move_assign is never defined") } }
impl CopyAssignable for std_tuple_int_ref__int_ref_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int_ref__int_ref_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_int_ref__int_ref_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int_ref__int_ref_::move_assign is never defined")
    }
}
impl CopyAssignable
    for std_tuple_long__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_tuple_long__std_basic_string_char__std_char_traits_char___std_allocator_char___::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_tuple_long__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_tuple_long__std_basic_string_char__std_char_traits_char___std_allocator_char___::move_assign is never defined"
        )
    }
}
impl CopyAssignable for std_tuple_std___cpp2rust_bind_std___cpp2rust_deduced__int__Member_ptr____const__std___cpp2rust_placeholder_1____std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_2__ { unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("std_tuple_std___cpp2rust_bind_std___cpp2rust_deduced__int__Member_ptr____const__std___cpp2rust_placeholder_1____std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_2__::copy_assign is never defined") } }
impl MoveAssignable for std_tuple_std___cpp2rust_bind_std___cpp2rust_deduced__int__Member_ptr____const__std___cpp2rust_placeholder_1____std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_2__ { unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_tuple_std___cpp2rust_bind_std___cpp2rust_deduced__int__Member_ptr____const__std___cpp2rust_placeholder_1____std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_2__::move_assign is never defined") } }
impl CopyAssignable for std_tuple_std___cpp2rust_placeholder_1__ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_std___cpp2rust_placeholder_1__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_std___cpp2rust_placeholder_1__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_std___cpp2rust_placeholder_1__::move_assign is never defined")
    }
}
impl CopyAssignable
    for std_tuple_std___cpp2rust_placeholder_2___int__std___cpp2rust_placeholder_1__
{
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_tuple_std___cpp2rust_placeholder_2___int__std___cpp2rust_placeholder_1__::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_tuple_std___cpp2rust_placeholder_2___int__std___cpp2rust_placeholder_1__
{
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_tuple_std___cpp2rust_placeholder_2___int__std___cpp2rust_placeholder_1__::move_assign is never defined"
        )
    }
}
impl CopyAssignable
    for std_variant_int__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_variant_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_variant_int__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_variant_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::move_assign is never defined"
        )
    }
}
::libcc2rs::foreign_function_unsafe!(uselocale_foreign = uselocale(a0: *mut __locale_struct , ) -> *mut __locale_struct );
::libcc2rs::foreign_function_unsafe!(duplocale_foreign = duplocale(a0: *mut __locale_struct , ) -> *mut __locale_struct );
::libcc2rs::foreign_function_unsafe!(newlocale_foreign = newlocale(a0: i32 , a1: *const libc::c_char , a2: *mut __locale_struct , ) -> *mut __locale_struct );
::libcc2rs::foreign_function_unsafe!(freelocale_foreign = freelocale(a0: *mut __locale_struct , ) -> ());
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_index_8);
    std::cell::LazyCell::force(&*&raw const in_place_index_9);
    std::cell::LazyCell::force(&*&raw const value_20);
    std::cell::LazyCell::force(&*&raw const none_82);
    std::cell::LazyCell::force(&*&raw const ctype_83);
    std::cell::LazyCell::force(&*&raw const numeric_84);
    std::cell::LazyCell::force(&*&raw const collate_85);
    std::cell::LazyCell::force(&*&raw const time_86);
    std::cell::LazyCell::force(&*&raw const monetary_87);
    std::cell::LazyCell::force(&*&raw const messages_88);
    std::cell::LazyCell::force(&*&raw const all_89);
    std::cell::LazyCell::force(&*&raw const boolalpha_127);
    std::cell::LazyCell::force(&*&raw const dec_128);
    std::cell::LazyCell::force(&*&raw const fixed_129);
    std::cell::LazyCell::force(&*&raw const hex_130);
    std::cell::LazyCell::force(&*&raw const internal_131);
    std::cell::LazyCell::force(&*&raw const left_132);
    std::cell::LazyCell::force(&*&raw const oct_133);
    std::cell::LazyCell::force(&*&raw const right_134);
    std::cell::LazyCell::force(&*&raw const scientific_135);
    std::cell::LazyCell::force(&*&raw const showbase_136);
    std::cell::LazyCell::force(&*&raw const showpoint_137);
    std::cell::LazyCell::force(&*&raw const showpos_138);
    std::cell::LazyCell::force(&*&raw const skipws_139);
    std::cell::LazyCell::force(&*&raw const unitbuf_140);
    std::cell::LazyCell::force(&*&raw const uppercase_141);
    std::cell::LazyCell::force(&*&raw const adjustfield_142);
    std::cell::LazyCell::force(&*&raw const basefield_143);
    std::cell::LazyCell::force(&*&raw const floatfield_144);
    std::cell::LazyCell::force(&*&raw const badbit_145);
    std::cell::LazyCell::force(&*&raw const eofbit_146);
    std::cell::LazyCell::force(&*&raw const failbit_147);
    std::cell::LazyCell::force(&*&raw const goodbit_148);
    std::cell::LazyCell::force(&*&raw const app_149);
    std::cell::LazyCell::force(&*&raw const ate_150);
    std::cell::LazyCell::force(&*&raw const binary_151);
    std::cell::LazyCell::force(&*&raw const in_152);
    std::cell::LazyCell::force(&*&raw const out_153);
    std::cell::LazyCell::force(&*&raw const trunc_154);
    std::cell::LazyCell::force(&*&raw const __noreplace_155);
    std::cell::LazyCell::force(&*&raw const beg_156);
    std::cell::LazyCell::force(&*&raw const cur_157);
    std::cell::LazyCell::force(&*&raw const end_158);
    std::cell::LazyCell::force(&*&raw const upper_166);
    std::cell::LazyCell::force(&*&raw const lower_167);
    std::cell::LazyCell::force(&*&raw const alpha_168);
    std::cell::LazyCell::force(&*&raw const digit_169);
    std::cell::LazyCell::force(&*&raw const xdigit_170);
    std::cell::LazyCell::force(&*&raw const space_171);
    std::cell::LazyCell::force(&*&raw const print_172);
    std::cell::LazyCell::force(&*&raw const graph_173);
    std::cell::LazyCell::force(&*&raw const cntrl_174);
    std::cell::LazyCell::force(&*&raw const punct_175);
    std::cell::LazyCell::force(&*&raw const alnum_176);
    std::cell::LazyCell::force(&*&raw const blank_177);
    std::cell::LazyCell::force(&*&raw const table_size_178);
    std::cell::LazyCell::force(&*&raw const id_105);
    std::cell::LazyCell::force(&*&raw const id_103);
    std::cell::LazyCell::force(&*&raw const id_101);
    std::cell::LazyCell::force(&*&raw const kWords_196);
    std::cell::LazyCell::force(&*&raw const _1_206);
    std::cell::LazyCell::force(&*&raw const _2_207);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_cout_buffer_220);
    std::cell::LazyCell::force(&*&raw const cout_222);
    std::cell::LazyCell::force(&*&raw const units_235);
    std::cell::LazyCell::force(&*&raw const units_238);
    std::cell::LazyCell::force(&*&raw const variant_npos_247);
    std::cell::LazyCell::force(&*&raw const __trivial_248);
    std::cell::LazyCell::force(&*&raw const __copies_251);
    std::cell::LazyCell::force(&*&raw const __moves_254);
    std::cell::LazyCell::force(&*&raw const __copy_assigns_257);
    std::cell::LazyCell::force(&*&raw const __move_assigns_260);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_trivial_alternative_250);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_trivial_alternative_249);
}
