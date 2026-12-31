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
            if __type == ::std::any::TypeId::of::<std_exception>() {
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
            std_exception::what(LvalueRef::bind((__this.as_ptr() as *const std_exception)))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_exception>>) -> *const libc::c_char {
        let __f = (*(this.as_ptr() as *const std_exception)).__vptr.get().what;
        __f(this)
    }
}
impl Polymorphic for std_exception {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std_exception) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut std_exception);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std_exception {
    unsafe fn delete_virtual(__p: *mut std_exception) {
        let __p = (__p as *mut std_exception);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_exception {
    unsafe fn destroy_virtual(this: LvalueRef<std_exception>) {
        let __p = (this.as_ptr() as *mut std_exception);
        let __p = (__p as *mut std_exception);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_exception {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_exception>>) {
        let _a0 = (_a0.as_ptr() as *const std_exception);
        (&raw mut (*this).__vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const std_exception);
        return c"std::exception".as_ptr();
    }
}
impl Destructible for std_exception {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_exception);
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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct __pthread_internal_list {
    pub __prev: *mut __pthread_internal_list,
    pub __next: *mut __pthread_internal_list,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct __pthread_mutex_s {
    pub __lock: i32,
    pub __count: u32,
    pub __owner: i32,
    pub __nusers: u32,
    pub __kind: i32,
    pub __spins: i16,
    pub __elision: i16,
    pub __list: __pthread_internal_list,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct itimerspec {
    pub it_interval: ::libc::timespec,
    pub it_value: ::libc::timespec,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union sigval {
    pub sival_int: i32,
    pub sival_ptr: *mut ::libc::c_void,
}
pub unsafe fn __invoke_0(f: RvalueRef<FnPtr<fn()>>) {
    let f = (f.as_ptr() as *mut FnPtr<fn()>);
    {
        (*f).call();
        return;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_allocator_arg_t {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_indices__ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_tuple__ {
    __empty: u8,
}
impl std_tuple__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn swap(this: LvalueRef<Self>, _a0: LvalueRef<std_tuple__>) {
        let this = (this.as_ptr() as *mut std_tuple__);
        let _a0 = (_a0.as_ptr() as *mut std_tuple__);
    }
}
impl Default for std_tuple__ {
    fn default() -> Self {
        unsafe { std_tuple__ { __empty: 0 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_runtime_error {
    pub __base: std_exception,
    __what: Vec<libc::c_char>,
}
impl std_runtime_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_runtime_error>(c"St13runtime_error"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, std_runtime_error, __base) as *mut std_runtime_error);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_runtime_error>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return (base_ptr!(__p, __base) as *mut std_exception).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, std_runtime_error, __base) as *mut std_runtime_error);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, std_runtime_error, __base) as *mut std_runtime_error);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_runtime_error::what(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *const std_exception),
                    std_runtime_error,
                    __base
                ) as *const std_runtime_error),
            ))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_runtime_error>>) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *const std_runtime_error), __base)
                as *const std_exception),
        ))
    }
}
impl Upcast<std_exception> for std_runtime_error {
    unsafe fn upcast(__p: *mut std_runtime_error) -> *mut std_exception {
        (base_ptr!(__p, __base) as *mut std_exception)
    }
}
impl Downcast<std_runtime_error> for std_exception {
    unsafe fn downcast(__p: *mut std_exception) -> *mut std_runtime_error {
        (derived_ptr!(__p, std_runtime_error, __base) as *mut std_runtime_error)
    }
}
impl Polymorphic for std_runtime_error {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std_runtime_error) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std_runtime_error {
    unsafe fn delete_virtual(__p: *mut std_runtime_error) {
        let __p = (base_ptr!(__p, __base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_runtime_error {
    unsafe fn destroy_virtual(this: LvalueRef<std_runtime_error>) {
        let __p = (this.as_ptr() as *mut std_runtime_error);
        let __p = (base_ptr!(__p, __base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_runtime_error {
    pub unsafe fn constructor_1(this: *mut Self, what: LvalueRef<Const<Vec<libc::c_char>>>) {
        let what = (what.as_ptr() as *const Vec<libc::c_char>);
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
                (what),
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
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const std_runtime_error);
        return ((*this).__what).as_ptr();
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std_runtime_error>>) {
        let _a0 = (_a0.as_ptr() as *const std_runtime_error);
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
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_runtime_error>) {
        let _a0 = (_a0.as_ptr() as *mut std_runtime_error);
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        (&raw mut (*this).__what).write(std::mem::replace((&mut (*_a0).__what), vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__what));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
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
            if __type == ::std::any::TypeId::of::<std_error_category>() {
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
                LvalueRef::bind((__this.as_ptr() as *const std_error_category)),
                __a0,
            )
        },
        equivalent_8: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_8(
                LvalueRef::bind((__this.as_ptr() as *const std_error_category)),
                __a0,
                __a1,
            )
        },
        equivalent_9: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_9(
                LvalueRef::bind((__this.as_ptr() as *const std_error_category)),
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
impl Polymorphic for std_error_category {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std_error_category) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut std_error_category);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std_error_category {
    unsafe fn delete_virtual(__p: *mut std_error_category) {
        let __p = (__p as *mut std_error_category);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_error_category {
    unsafe fn destroy_virtual(this: LvalueRef<std_error_category>) {
        let __p = (this.as_ptr() as *mut std_error_category);
        let __p = (__p as *mut std_error_category);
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
        let this = (this.as_ptr() as *const std_error_category);
        let other = (other.as_ptr() as *const std_error_category);
        return ((this) == (other));
    }
    pub unsafe fn operator_ne(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_error_category>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_error_category);
        let other = (other.as_ptr() as *const std_error_category);
        return ((this) != (other));
    }
    pub unsafe fn operator_lt(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_error_category>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_error_category);
        let other = (other.as_ptr() as *const std_error_category);
        return ((this) < (other));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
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
        let category = (category.as_ptr() as *const std_error_category);
        (&raw mut (*this).value_).write(value);
        (&raw mut (*this).category_).write((category));
    }
    pub unsafe fn assign(
        this: LvalueRef<Self>,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let this = (this.as_ptr() as *mut std_error_condition);
        let category = (category.as_ptr() as *const std_error_category);
        (*this).value_ = value;
        (*this).category_ = (category);
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_error_condition);
        std_error_condition::assign(
            LvalueRef::bind(this),
            0,
            LvalueRef::bind(((generic_category_1()).as_ptr() as *const std_error_category)),
        );
    }
    pub unsafe fn value(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const std_error_condition);
        return (*this).value_;
    }
    pub unsafe fn category(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_error_category>> {
        let this = (this.as_ptr() as *const std_error_condition);
        return LvalueRef::bind(&(*(*this).category_));
    }
    pub unsafe fn message(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = (this.as_ptr() as *const std_error_condition);
        ({
            let _arg0: i32 = (*this).value_;
            std_error_category::message_virtual(
                LvalueRef::bind(&raw const (*(*this).category_)),
                __return,
                _arg0,
            )
        });
        return;
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_error_condition);
        return (((*this).value_) != (0));
    }
}
impl Default for std_error_condition {
    fn default() -> Self {
        unsafe {
            std_error_condition {
                value_: 0,
                category_: ((generic_category_1()).as_ptr() as *const std_error_category),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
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
        let category = (category.as_ptr() as *const std_error_category);
        (&raw mut (*this).value_).write(value);
        (&raw mut (*this).category_).write((category));
    }
    pub unsafe fn assign(
        this: LvalueRef<Self>,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let this = (this.as_ptr() as *mut std_error_code);
        let category = (category.as_ptr() as *const std_error_category);
        (*this).value_ = value;
        (*this).category_ = (category);
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_error_code);
        std_error_code::assign(
            LvalueRef::bind(this),
            0,
            LvalueRef::bind(((system_category_2()).as_ptr() as *const std_error_category)),
        );
    }
    pub unsafe fn value(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const std_error_code);
        return (*this).value_;
    }
    pub unsafe fn category(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_error_category>> {
        let this = (this.as_ptr() as *const std_error_code);
        return LvalueRef::bind(&(*(*this).category_));
    }
    pub unsafe fn default_error_condition(this: LvalueRef<Const<Self>>) -> std_error_condition {
        let this = (this.as_ptr() as *const std_error_code);
        return ({
            let _code: i32 = (*this).value_;
            std_error_category::default_error_condition_virtual(
                LvalueRef::bind(&raw const (*(*this).category_)),
                _code,
            )
        });
    }
    pub unsafe fn message(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = (this.as_ptr() as *const std_error_code);
        ({
            let _arg0: i32 = (*this).value_;
            std_error_category::message_virtual(
                LvalueRef::bind(&raw const (*(*this).category_)),
                __return,
                _arg0,
            )
        });
        return;
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_error_code);
        return (((*this).value_) != (0));
    }
}
impl Default for std_error_code {
    fn default() -> Self {
        unsafe {
            std_error_code {
                value_: 0,
                category_: ((system_category_2()).as_ptr() as *const std_error_category),
            }
        }
    }
}
pub unsafe fn operator_eq_3(
    a: LvalueRef<Const<std_error_condition>>,
    b: LvalueRef<Const<std_error_condition>>,
) -> bool {
    let a = (a.as_ptr() as *const std_error_condition);
    let b = (b.as_ptr() as *const std_error_condition);
    return ({
        let __object = &raw const (*((std_error_condition::category(LvalueRef::bind(
            &raw const (*a),
        )))
        .as_ptr() as *const std_error_category));
        let _other: *const std_error_category =
            ((std_error_condition::category(LvalueRef::bind(&raw const (*b)))).as_ptr()
                as *const std_error_category);
        std_error_category::operator_eq(LvalueRef::bind(__object), LvalueRef::bind(_other))
    }) && ((std_error_condition::value(LvalueRef::bind(&raw const (*a))))
        == (std_error_condition::value(LvalueRef::bind(&raw const (*b)))));
}
impl std_error_category {
    pub unsafe fn default_error_condition(
        this: LvalueRef<Const<Self>>,
        mut code: i32,
    ) -> std_error_condition {
        let this = (this.as_ptr() as *const std_error_category);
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
        let this = (this.as_ptr() as *const std_error_category);
        let condition = (condition.as_ptr() as *const std_error_condition);
        return {
            temporary!(__tmp_0: std_error_condition = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_0 = std_error_category::default_error_condition_virtual(
                        LvalueRef::bind(this),
                        code,
                    )
                );
                operator_eq_3(LvalueRef::bind(&mut __tmp_0), LvalueRef::bind(condition))
            })
        };
    }
}
impl std_error_category {
    pub unsafe fn equivalent_9(
        this: LvalueRef<Const<Self>>,
        code: LvalueRef<Const<std_error_code>>,
        mut condition: i32,
    ) -> bool {
        let this = (this.as_ptr() as *const std_error_category);
        let code = (code.as_ptr() as *const std_error_code);
        return (std_error_category::operator_eq(
            LvalueRef::bind(&raw const (*this)),
            LvalueRef::bind(
                ((std_error_code::category(LvalueRef::bind(&raw const (*code)))).as_ptr()
                    as *const std_error_category),
            ),
        )) && ((std_error_code::value(LvalueRef::bind(&raw const (*code)))) == (condition));
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_generic_category {
    pub __base: std_error_category,
}
impl std___cpp2rust_generic_category {
    const __VTABLE_0: std_error_category_VTable = std_error_category_VTable {
        __type: TypeInfo::of::<std___cpp2rust_generic_category>(c"St27__cpp2rust_generic_category"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, std___cpp2rust_generic_category, __base)
                as *mut std___cpp2rust_generic_category);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_generic_category>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_error_category>() {
                return (base_ptr!(__p, __base) as *mut std_error_category).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, std___cpp2rust_generic_category, __base)
                as *mut std___cpp2rust_generic_category);
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, std___cpp2rust_generic_category, __base)
                as *mut std___cpp2rust_generic_category);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        name: |__this| unsafe {
            std___cpp2rust_generic_category::name(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *const std_error_category),
                    std___cpp2rust_generic_category,
                    __base
                ) as *const std___cpp2rust_generic_category),
            ))
        },
        message: |__this, __a0, __a1| unsafe {
            std___cpp2rust_generic_category::message(
                LvalueRef::bind(
                    (derived_ptr!(
                        (__this.as_ptr() as *const std_error_category),
                        std___cpp2rust_generic_category,
                        __base
                    ) as *const std___cpp2rust_generic_category),
                ),
                __a0,
                __a1,
            )
        },
        default_error_condition: |__this, __a0| unsafe {
            std_error_category::default_error_condition(
                LvalueRef::bind((__this.as_ptr() as *const std_error_category)),
                __a0,
            )
        },
        equivalent_8: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_8(
                LvalueRef::bind((__this.as_ptr() as *const std_error_category)),
                __a0,
                __a1,
            )
        },
        equivalent_9: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_9(
                LvalueRef::bind((__this.as_ptr() as *const std_error_category)),
                __a0,
                __a1,
            )
        },
    };
    pub unsafe fn name_virtual(
        this: LvalueRef<Const<std___cpp2rust_generic_category>>,
    ) -> *const libc::c_char {
        std_error_category::name_virtual(LvalueRef::bind(
            (base_ptr!(
                (this.as_ptr() as *const std___cpp2rust_generic_category),
                __base
            ) as *const std_error_category),
        ))
    }
    pub unsafe fn message_virtual(
        this: LvalueRef<Const<std___cpp2rust_generic_category>>,
        __a0: *mut Vec<libc::c_char>,
        __a1: i32,
    ) {
        std_error_category::message_virtual(
            LvalueRef::bind(
                (base_ptr!(
                    (this.as_ptr() as *const std___cpp2rust_generic_category),
                    __base
                ) as *const std_error_category),
            ),
            __a0,
            __a1,
        )
    }
}
impl Upcast<std_error_category> for std___cpp2rust_generic_category {
    unsafe fn upcast(__p: *mut std___cpp2rust_generic_category) -> *mut std_error_category {
        (base_ptr!(__p, __base) as *mut std_error_category)
    }
}
impl Downcast<std___cpp2rust_generic_category> for std_error_category {
    unsafe fn downcast(__p: *mut std_error_category) -> *mut std___cpp2rust_generic_category {
        (derived_ptr!(__p, std___cpp2rust_generic_category, __base)
            as *mut std___cpp2rust_generic_category)
    }
}
impl Polymorphic for std___cpp2rust_generic_category {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___cpp2rust_generic_category) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std_error_category);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___cpp2rust_generic_category {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_generic_category) {
        let __p = (base_ptr!(__p, __base) as *mut std_error_category);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_generic_category {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_generic_category>) {
        let __p = (this.as_ptr() as *mut std___cpp2rust_generic_category);
        let __p = (base_ptr!(__p, __base) as *mut std_error_category);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_generic_category {
    pub unsafe fn name(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const std___cpp2rust_generic_category);
        return c"generic".as_ptr();
    }
    pub unsafe fn message(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
        mut code: i32,
    ) {
        let this = (this.as_ptr() as *const std___cpp2rust_generic_category);
        __return.write({
            let mut __tmp_1 = { (libc::strerror((code))).cast_const() };
            std::slice::from_raw_parts(
                (__tmp_1),
                (0..).take_while(|&i| *(__tmp_1).add(i) != 0).count() + 1,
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
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_system_category {
    pub __base: std_error_category,
}
impl std___cpp2rust_system_category {
    const __VTABLE_0: std_error_category_VTable = std_error_category_VTable {
        __type: TypeInfo::of::<std___cpp2rust_system_category>(c"St26__cpp2rust_system_category"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, std___cpp2rust_system_category, __base)
                as *mut std___cpp2rust_system_category);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_system_category>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_error_category>() {
                return (base_ptr!(__p, __base) as *mut std_error_category).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, std___cpp2rust_system_category, __base)
                as *mut std___cpp2rust_system_category);
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, std___cpp2rust_system_category, __base)
                as *mut std___cpp2rust_system_category);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        name: |__this| unsafe {
            std___cpp2rust_system_category::name(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *const std_error_category),
                    std___cpp2rust_system_category,
                    __base
                ) as *const std___cpp2rust_system_category),
            ))
        },
        message: |__this, __a0, __a1| unsafe {
            std___cpp2rust_system_category::message(
                LvalueRef::bind(
                    (derived_ptr!(
                        (__this.as_ptr() as *const std_error_category),
                        std___cpp2rust_system_category,
                        __base
                    ) as *const std___cpp2rust_system_category),
                ),
                __a0,
                __a1,
            )
        },
        default_error_condition: |__this, __a0| unsafe {
            std___cpp2rust_system_category::default_error_condition(
                LvalueRef::bind(
                    (derived_ptr!(
                        (__this.as_ptr() as *const std_error_category),
                        std___cpp2rust_system_category,
                        __base
                    ) as *const std___cpp2rust_system_category),
                ),
                __a0,
            )
        },
        equivalent_8: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_8(
                LvalueRef::bind((__this.as_ptr() as *const std_error_category)),
                __a0,
                __a1,
            )
        },
        equivalent_9: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_9(
                LvalueRef::bind((__this.as_ptr() as *const std_error_category)),
                __a0,
                __a1,
            )
        },
    };
    pub unsafe fn name_virtual(
        this: LvalueRef<Const<std___cpp2rust_system_category>>,
    ) -> *const libc::c_char {
        std_error_category::name_virtual(LvalueRef::bind(
            (base_ptr!(
                (this.as_ptr() as *const std___cpp2rust_system_category),
                __base
            ) as *const std_error_category),
        ))
    }
    pub unsafe fn message_virtual(
        this: LvalueRef<Const<std___cpp2rust_system_category>>,
        __a0: *mut Vec<libc::c_char>,
        __a1: i32,
    ) {
        std_error_category::message_virtual(
            LvalueRef::bind(
                (base_ptr!(
                    (this.as_ptr() as *const std___cpp2rust_system_category),
                    __base
                ) as *const std_error_category),
            ),
            __a0,
            __a1,
        )
    }
    pub unsafe fn default_error_condition_virtual(
        this: LvalueRef<Const<std___cpp2rust_system_category>>,
        __a0: i32,
    ) -> std_error_condition {
        std_error_category::default_error_condition_virtual(
            LvalueRef::bind(
                (base_ptr!(
                    (this.as_ptr() as *const std___cpp2rust_system_category),
                    __base
                ) as *const std_error_category),
            ),
            __a0,
        )
    }
}
impl Upcast<std_error_category> for std___cpp2rust_system_category {
    unsafe fn upcast(__p: *mut std___cpp2rust_system_category) -> *mut std_error_category {
        (base_ptr!(__p, __base) as *mut std_error_category)
    }
}
impl Downcast<std___cpp2rust_system_category> for std_error_category {
    unsafe fn downcast(__p: *mut std_error_category) -> *mut std___cpp2rust_system_category {
        (derived_ptr!(__p, std___cpp2rust_system_category, __base)
            as *mut std___cpp2rust_system_category)
    }
}
impl Polymorphic for std___cpp2rust_system_category {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___cpp2rust_system_category) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std_error_category);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___cpp2rust_system_category {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_system_category) {
        let __p = (base_ptr!(__p, __base) as *mut std_error_category);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_system_category {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_system_category>) {
        let __p = (this.as_ptr() as *mut std___cpp2rust_system_category);
        let __p = (base_ptr!(__p, __base) as *mut std_error_category);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_system_category {
    pub unsafe fn name(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const std___cpp2rust_system_category);
        return c"system".as_ptr();
    }
    pub unsafe fn message(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
        mut code: i32,
    ) {
        let this = (this.as_ptr() as *const std___cpp2rust_system_category);
        __return.write({
            let mut __tmp_2 = { (libc::strerror((code))).cast_const() };
            std::slice::from_raw_parts(
                (__tmp_2),
                (0..).take_while(|&i| *(__tmp_2).add(i) != 0).count() + 1,
            )
            .to_vec()
        });
        return;
    }
    pub unsafe fn default_error_condition(
        this: LvalueRef<Const<Self>>,
        mut code: i32,
    ) -> std_error_condition {
        let this = (this.as_ptr() as *const std___cpp2rust_system_category);
        return {
            let mut __v: std_error_condition = ZeroInitialization::zero_init();
            std_error_condition::constructor_2(
                &raw mut __v,
                code,
                LvalueRef::bind(((generic_category_1()).as_ptr() as *const std_error_category)),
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
pub unsafe fn generic_category_1() -> LvalueRef<Const<std_error_category>> {
    libcc2rs::LazyStatic::get(&raw mut category_4);
    return LvalueRef::bind(&(*libcc2rs::LazyStatic::get(&raw mut category_4)).__base);
}
pub unsafe fn system_category_2() -> LvalueRef<Const<std_error_category>> {
    libcc2rs::LazyStatic::get(&raw mut category_5);
    return LvalueRef::bind(&(*libcc2rs::LazyStatic::get(&raw mut category_5)).__base);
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
                (derived_ptr!(__this, std_system_error, __base.__base) as *mut std_system_error);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_system_error>() {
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
            let __p =
                (derived_ptr!(__this, std_system_error, __base.__base) as *mut std_system_error);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p =
                (derived_ptr!(__this, std_system_error, __base.__base) as *mut std_system_error);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_runtime_error::what(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *const std_exception),
                    std_runtime_error,
                    __base
                ) as *const std_runtime_error),
            ))
        },
    };
}
impl Upcast<std_runtime_error> for std_system_error {
    unsafe fn upcast(__p: *mut std_system_error) -> *mut std_runtime_error {
        (base_ptr!(__p, __base) as *mut std_runtime_error)
    }
}
impl Downcast<std_system_error> for std_runtime_error {
    unsafe fn downcast(__p: *mut std_runtime_error) -> *mut std_system_error {
        (derived_ptr!(__p, std_system_error, __base) as *mut std_system_error)
    }
}
impl Upcast<std_exception> for std_system_error {
    unsafe fn upcast(__p: *mut std_system_error) -> *mut std_exception {
        (base_ptr!(__p, __base.__base) as *mut std_exception)
    }
}
impl Downcast<std_system_error> for std_exception {
    unsafe fn downcast(__p: *mut std_exception) -> *mut std_system_error {
        (derived_ptr!(__p, std_system_error, __base.__base) as *mut std_system_error)
    }
}
impl Polymorphic for std_system_error {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std_system_error) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std_system_error {
    unsafe fn delete_virtual(__p: *mut std_system_error) {
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_system_error {
    unsafe fn destroy_virtual(this: LvalueRef<std_system_error>) {
        let __p = (this.as_ptr() as *mut std_system_error);
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_system_error {
    pub unsafe fn constructor_1(this: *mut Self, mut code: std_error_code) {
        {
            temporary!(__tmp_3: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_runtime_error::constructor_1(
                &raw mut (*this).__base,
                LvalueRef::bind(temporary!(
                    __tmp_3,
                    std_error_code::message(LvalueRef::bind(&raw const code), &raw mut __tmp_3,)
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
        let what = (what.as_ptr() as *const Vec<libc::c_char>);
        {
            temporary!(__tmp_5: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_4: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_runtime_error::constructor_1(
                &raw mut (*this).__base,
                LvalueRef::bind(temporary!(
                    __tmp_4 = {
                        let mut __s = ({
                            let mut __tmp2 = ((*what).clone());
                            __tmp2.pop();
                            __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                                (c": ".as_ptr()),
                                (0..).position(|i| *(c": ".as_ptr()).add(i) == 0).unwrap(),
                            ));
                            __tmp2.push(0);
                            __tmp2
                        });
                        __s.append_chars(
                            (*temporary!(
                                __tmp_5,
                                std_error_code::message(
                                    LvalueRef::bind(&raw const code),
                                    &raw mut __tmp_5,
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
            temporary!(__tmp_6: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_system_error::constructor_2(
                this,
                code,
                LvalueRef::bind(temporary!(
                    __tmp_6 = std::slice::from_raw_parts(
                        (what),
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
        let category = (category.as_ptr() as *const std_error_category);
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
        let category = (category.as_ptr() as *const std_error_category);
        let what = (what.as_ptr() as *const Vec<libc::c_char>);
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
        let category = (category.as_ptr() as *const std_error_category);
        {
            temporary!(__tmp_7: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_system_error::constructor_2(
                this,
                {
                    let mut __v: std_error_code = ZeroInitialization::zero_init();
                    std_error_code::constructor_2(&raw mut __v, value, LvalueRef::bind(category));
                    __v
                },
                LvalueRef::bind(temporary!(
                    __tmp_7 = std::slice::from_raw_parts(
                        (what),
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
        let this = (this.as_ptr() as *const std_system_error);
        return LvalueRef::bind(&(*this).code_);
    }
    pub unsafe fn constructor_8(this: *mut Self, _a0: LvalueRef<Const<std_system_error>>) {
        let _a0 = (_a0.as_ptr() as *const std_system_error);
        std_runtime_error::constructor_4(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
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
        let _a0 = (_a0.as_ptr() as *mut std_system_error);
        std_runtime_error::constructor_5(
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
static mut category_4: libcc2rs::LazyStatic<std___cpp2rust_generic_category> =
    libcc2rs::LazyStatic::new(|| unsafe {
        {
            let __static: std___cpp2rust_generic_category = {
                let mut __v: std___cpp2rust_generic_category = ZeroInitialization::zero_init();
                std___cpp2rust_generic_category::constructor_1(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(libcc2rs::LazyStatic::get(
                    &raw mut category_4,
                )))
            });
            __static
        }
    });
static mut category_5: libcc2rs::LazyStatic<std___cpp2rust_system_category> =
    libcc2rs::LazyStatic::new(|| unsafe {
        {
            let __static: std___cpp2rust_system_category = {
                let mut __v: std___cpp2rust_system_category = ZeroInitialization::zero_init();
                std___cpp2rust_system_category::constructor_1(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(libcc2rs::LazyStatic::get(
                    &raw mut category_5,
                )))
            });
            __static
        }
    });
pub unsafe fn __cpp2rust_check_thread_6(mut error: i32) {
    if ((error) != (0)) {
        ::libcc2rs::throw_unsafe(
            {
                let __p: *mut std_system_error =
                    Box::leak(Box::new(<std_system_error>::zero_init()));
                std_system_error::constructor_4(
                    __p,
                    error,
                    LvalueRef::bind(((generic_category_1()).as_ptr() as *const std_error_category)),
                );
                __p
            },
            "system_error",
            [
                ("St12system_error", |__p| Box::new(__p)),
                ("St13runtime_error", |__p| {
                    Box::new((base_ptr!(__p, __base) as *mut std_runtime_error))
                }),
                ("St9exception", |__p| {
                    Box::new((base_ptr!(__p, __base.__base) as *mut std_exception))
                }),
            ],
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_std___cpp2rust_thread_main_ {
    __empty: u8,
}
impl std_default_delete_std___cpp2rust_thread_main_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        mut p: *mut std___cpp2rust_thread_main,
    ) {
        let this = (this.as_ptr() as *const std_default_delete_std___cpp2rust_thread_main_);
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            ((::std::mem::size_of::<std___cpp2rust_thread_main>()) > (0_usize)),
            "sizeof(T) > 0"
        );;
        {
            let __p = p;
            if !__p.is_null() {
                let __p = (__p as *mut std___cpp2rust_thread_main);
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
pub struct std___unique_ptr_data_std___cpp2rust_thread_main_ptr__std_default_delete_std___cpp2rust_thread_main___true_
{
    pub pointer_: *mut std___cpp2rust_thread_main,
}
impl std___unique_ptr_data_std___cpp2rust_thread_main_ptr__std_default_delete_std___cpp2rust_thread_main___true_ { pub unsafe fn constructor_2(this: *mut Self, mut p: *mut std___cpp2rust_thread_main , ) { (&raw mut (*this).pointer_).write(p ); } pub unsafe fn __destroy ( this: LvalueRef<Self> , mut p : *mut std___cpp2rust_thread_main , ) { let this = (this.as_ptr() as *mut std___unique_ptr_data_std___cpp2rust_thread_main_ptr__std_default_delete_std___cpp2rust_thread_main___true_ ); let mut deleter : std_default_delete_std___cpp2rust_thread_main_ = <std_default_delete_std___cpp2rust_thread_main_ >::default() ;
;
;
std_default_delete_std___cpp2rust_thread_main_ :: operator_call ( LvalueRef::bind(&raw const deleter ) , p , ) ;
} }
impl std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut std___cpp2rust_thread_main) {
        std___unique_ptr_data_std___cpp2rust_thread_main_ptr__std_default_delete_std___cpp2rust_thread_main___true_::constructor_2(&raw mut (*this).data_, p ) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__ { data_ : std___unique_ptr_data_std___cpp2rust_thread_main_ptr__std_default_delete_std___cpp2rust_thread_main___true_ , }
impl std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__ {
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut std___cpp2rust_thread_main {
        let this = (this.as_ptr() as *const std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__ );
        return (*this).data_.pointer_;
    }
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> *mut std___cpp2rust_thread_main {
        let this = (this.as_ptr() as *const std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__ );
        return (*this).data_.pointer_;
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut std___cpp2rust_thread_main {
        let this = (this.as_ptr() as *mut std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__ );
        let mut p: *mut std___cpp2rust_thread_main = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible
    for std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__
{
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__ );
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut std___cpp2rust_thread_main = (*this).data_.pointer_;
                std___unique_ptr_data_std___cpp2rust_thread_main_ptr__std_default_delete_std___cpp2rust_thread_main___true_::__destroy ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , _p , )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, Memberwise, MoveAssignable)]
#[virtual_delete]
#[memberwise(copy_assign)]
pub struct std___cpp2rust_thread_main {
    pub __vptr: VPtr<std___cpp2rust_thread_main_VTable>,
}
pub struct std___cpp2rust_thread_main_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std___cpp2rust_thread_main, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std___cpp2rust_thread_main),
    pub __destroy: unsafe fn(*mut std___cpp2rust_thread_main),
    pub run: unsafe fn(LvalueRef<std___cpp2rust_thread_main>),
}
impl std___cpp2rust_thread_main {
    const __VTABLE_0: std___cpp2rust_thread_main_VTable = std___cpp2rust_thread_main_VTable {
        __type: TypeInfo::of::<std___cpp2rust_thread_main>(c"St22__cpp2rust_thread_main"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_thread_main>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        run: |__this| pure_virtual_call(),
    };
    pub unsafe fn run_virtual(this: LvalueRef<std___cpp2rust_thread_main>) {
        let __f = (*(this.as_ptr() as *mut std___cpp2rust_thread_main))
            .__vptr
            .get()
            .run;
        __f(this)
    }
}
impl Polymorphic for std___cpp2rust_thread_main {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___cpp2rust_thread_main) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut std___cpp2rust_thread_main);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___cpp2rust_thread_main {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_thread_main) {
        let __p = (__p as *mut std___cpp2rust_thread_main);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_thread_main {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_thread_main>) {
        let __p = (this.as_ptr() as *mut std___cpp2rust_thread_main);
        let __p = (__p as *mut std___cpp2rust_thread_main);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_thread_main {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_thread_main::__VTABLE_0));
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_thread_main>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std___cpp2rust_thread_main);
        (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_thread_main::__VTABLE_0));
    }
}
impl std___cpp2rust_thread_call__lambda_at_static_reference_temporaries_cpp_70_15__ {
    pub unsafe fn constructor_1_1(this: *mut Self, f: RvalueRef<FnPtr<fn()>>) {
        let f = (f.as_ptr() as *mut FnPtr<fn()>);
        std___cpp2rust_thread_main::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_thread_call__lambda_at_static_reference_temporaries_cpp_70_15__::__VTABLE_0));
        (&raw mut (*this).f_).write((*f).move_from());
        (&raw mut (*this).args_).write(<std_tuple__>::default());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_thread_call__lambda_at_static_reference_temporaries_cpp_70_15__ {
    pub __base: std___cpp2rust_thread_main,
    f_: FnPtr<fn()>,
    args_: std_tuple__,
}
impl std___cpp2rust_thread_call__lambda_at_static_reference_temporaries_cpp_70_15__ {
    const __VTABLE_0: std___cpp2rust_thread_main_VTable = std___cpp2rust_thread_main_VTable {
        __type: TypeInfo::of::<
            std___cpp2rust_thread_call__lambda_at_static_reference_temporaries_cpp_70_15__,
        >(c"St22__cpp2rust_thread_callIZ4mainE3$_0JEE"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, std___cpp2rust_thread_call__lambda_at_static_reference_temporaries_cpp_70_15__, __base) as *mut std___cpp2rust_thread_call__lambda_at_static_reference_temporaries_cpp_70_15__ );
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<
                    std___cpp2rust_thread_call__lambda_at_static_reference_temporaries_cpp_70_15__,
                >()
            {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_thread_main>() {
                return (base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, std___cpp2rust_thread_call__lambda_at_static_reference_temporaries_cpp_70_15__, __base) as *mut std___cpp2rust_thread_call__lambda_at_static_reference_temporaries_cpp_70_15__ );
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, std___cpp2rust_thread_call__lambda_at_static_reference_temporaries_cpp_70_15__, __base) as *mut std___cpp2rust_thread_call__lambda_at_static_reference_temporaries_cpp_70_15__ );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        run: |__this| unsafe {
            std___cpp2rust_thread_call__lambda_at_static_reference_temporaries_cpp_70_15__::run(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *mut std___cpp2rust_thread_main ), std___cpp2rust_thread_call__lambda_at_static_reference_temporaries_cpp_70_15__, __base) as *mut std___cpp2rust_thread_call__lambda_at_static_reference_temporaries_cpp_70_15__ )), )
        },
    };
    pub unsafe fn run_virtual(
        this: LvalueRef<
            std___cpp2rust_thread_call__lambda_at_static_reference_temporaries_cpp_70_15__,
        >,
    ) {
        std___cpp2rust_thread_main::run_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *mut std___cpp2rust_thread_call__lambda_at_static_reference_temporaries_cpp_70_15__ ), __base) as *mut std___cpp2rust_thread_main )), )
    }
}
impl Upcast<std___cpp2rust_thread_main>
    for std___cpp2rust_thread_call__lambda_at_static_reference_temporaries_cpp_70_15__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_thread_call__lambda_at_static_reference_temporaries_cpp_70_15__,
    ) -> *mut std___cpp2rust_thread_main {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main)
    }
}
impl Downcast<std___cpp2rust_thread_call__lambda_at_static_reference_temporaries_cpp_70_15__>
    for std___cpp2rust_thread_main
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_thread_main,
    ) -> *mut std___cpp2rust_thread_call__lambda_at_static_reference_temporaries_cpp_70_15__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_thread_call__lambda_at_static_reference_temporaries_cpp_70_15__,
            __base
        )
            as *mut std___cpp2rust_thread_call__lambda_at_static_reference_temporaries_cpp_70_15__)
    }
}
impl Polymorphic
    for std___cpp2rust_thread_call__lambda_at_static_reference_temporaries_cpp_70_15__
{
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut std___cpp2rust_thread_call__lambda_at_static_reference_temporaries_cpp_70_15__,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___cpp2rust_thread_call__lambda_at_static_reference_temporaries_cpp_70_15__ {
    unsafe fn delete_virtual(
        __p: *mut std___cpp2rust_thread_call__lambda_at_static_reference_temporaries_cpp_70_15__,
    ) {
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call__lambda_at_static_reference_temporaries_cpp_70_15__ {
    unsafe fn destroy_virtual(
        this: LvalueRef<
            std___cpp2rust_thread_call__lambda_at_static_reference_temporaries_cpp_70_15__,
        >,
    ) {
        let __p = (this.as_ptr()
            as *mut std___cpp2rust_thread_call__lambda_at_static_reference_temporaries_cpp_70_15__);
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call__lambda_at_static_reference_temporaries_cpp_70_15__ {
    pub unsafe fn run(this: LvalueRef<Self>) {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_thread_call__lambda_at_static_reference_temporaries_cpp_70_15__);
        std___cpp2rust_thread_call__lambda_at_static_reference_temporaries_cpp_70_15__::call_3(
            LvalueRef::bind(this),
            <std___cpp2rust_indices__>::default(),
        );
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<
            Const<std___cpp2rust_thread_call__lambda_at_static_reference_temporaries_cpp_70_15__>,
        >,
    ) {
        let _a0 = (_a0.as_ptr() as *const std___cpp2rust_thread_call__lambda_at_static_reference_temporaries_cpp_70_15__ );
        std___cpp2rust_thread_main::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_thread_call__lambda_at_static_reference_temporaries_cpp_70_15__::__VTABLE_0));
        (&raw mut (*this).f_).write((*_a0).f_.copy_from());
        (&raw mut (*this).args_).write((*_a0).args_);
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<
            std___cpp2rust_thread_call__lambda_at_static_reference_temporaries_cpp_70_15__,
        >,
    ) {
        let _a0 = (_a0.as_ptr()
            as *mut std___cpp2rust_thread_call__lambda_at_static_reference_temporaries_cpp_70_15__);
        std___cpp2rust_thread_main::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_thread_call__lambda_at_static_reference_temporaries_cpp_70_15__::__VTABLE_0));
        (&raw mut (*this).f_).write((*_a0).f_.move_from());
        (&raw mut (*this).args_).write((*_a0).args_);
    }
    unsafe fn call_3(this: LvalueRef<Self>, mut _a0: std___cpp2rust_indices__) {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_thread_call__lambda_at_static_reference_temporaries_cpp_70_15__);
        __invoke_0(RvalueRef::bind(&mut (*this).f_));
    }
}
pub unsafe fn __cpp2rust_run_thread_7(mut main: *mut ::libc::c_void) -> *mut ::libc::c_void {
    object!(owner, std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::constructor_3_1(( main as *mut std___cpp2rust_thread_main ) ));
    std___cpp2rust_thread_main::run_virtual ( LvalueRef::bind(&raw mut ( * std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__ :: operator_arrow ( LvalueRef::bind(&raw const owner ) , ) ) ) , ) ;
    return std::ptr::null_mut();
}
impl std_thread {
    pub unsafe fn constructor_2_1(this: *mut Self, f: RvalueRef<FnPtr<fn()>>) {
        let f = (f.as_ptr() as *mut FnPtr<fn()>);
        (&raw mut (*this).id_).write(<std_thread_id>::default());
        object!(main, std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::constructor_3_1((base_ptr!({ let __p: *mut std___cpp2rust_thread_call__lambda_at_static_reference_temporaries_cpp_70_15__  = Box::leak(Box::new(<std___cpp2rust_thread_call__lambda_at_static_reference_temporaries_cpp_70_15__ >::zero_init())); std___cpp2rust_thread_call__lambda_at_static_reference_temporaries_cpp_70_15__::constructor_1_1(__p, RvalueRef::bind(f )) ;
__p } , __base) as *mut std___cpp2rust_thread_main ) ));
        __cpp2rust_check_thread_6 ( libcc2rs::c_pthread_create_unsafe((( & mut ( * this ) . id_ . thread_ as *mut u64 ) ), (std::ptr::null() ), (Some(__cpp2rust_run_thread_7 as unsafe fn(*mut ::libc::c_void ,) -> *mut ::libc::c_void ) ), (( std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::get ( LvalueRef::bind(&raw const main ) , ) as *mut ::libc::c_void ) )) , ) ;
        std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::release ( LvalueRef::bind(&raw mut main ) , ) ;
    }
}
pub unsafe fn operator_eq_8(mut a: std_thread_id, mut b: std_thread_id) -> bool {
    return ((a.thread_) == (b.thread_));
}
pub unsafe fn operator_ne_9(mut a: std_thread_id, mut b: std_thread_id) -> bool {
    return !({
        let _a: std_thread_id = a;
        operator_eq_8(_a, b)
    });
}
pub unsafe fn operator_lt_10(mut a: std_thread_id, mut b: std_thread_id) -> bool {
    return ((a.thread_) < (b.thread_));
}
pub unsafe fn operator_gt_11(mut a: std_thread_id, mut b: std_thread_id) -> bool {
    return ({
        let _a: std_thread_id = b;
        operator_lt_10(_a, a)
    });
}
pub unsafe fn operator_le_12(mut a: std_thread_id, mut b: std_thread_id) -> bool {
    return !({
        let _a: std_thread_id = b;
        operator_lt_10(_a, a)
    });
}
pub unsafe fn operator_ge_13(mut a: std_thread_id, mut b: std_thread_id) -> bool {
    return !({
        let _a: std_thread_id = a;
        operator_lt_10(_a, b)
    });
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_thread_id {
    thread_: u64,
}
impl std_thread_id {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut thread: u64) {
        (&raw mut (*this).thread_).write(thread);
    }
}
impl Default for std_thread_id {
    fn default() -> Self {
        unsafe { std_thread_id { thread_: 0_u64 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_thread {
    id_: std_thread_id,
}
impl std_thread {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_4(this: *mut Self, other: RvalueRef<std_thread>) {
        let other = (other.as_ptr() as *mut std_thread);
        (&raw mut (*this).id_).write(<std_thread_id>::default());
        std_thread::swap(LvalueRef::bind(this), LvalueRef::bind(other));
    }
    pub unsafe fn swap(this: LvalueRef<Self>, other: LvalueRef<std_thread>) {
        let this = (this.as_ptr() as *mut std_thread);
        let other = (other.as_ptr() as *mut std_thread);
        swap(
            (&mut (*this).id_).bind_lvalue(),
            (&mut (*other).id_).bind_lvalue(),
        );
    }
    pub unsafe fn joinable(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_thread);
        return !({
            let _a: std_thread_id = (*this).id_;
            operator_eq_8(_a, <std_thread_id>::default())
        });
    }
    pub unsafe fn join(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_thread);
        __cpp2rust_check_thread_6(
            if std_thread::joinable(LvalueRef::bind((this).cast_const())) {
                libc::pthread_join(((*this).id_.thread_), (std::ptr::null_mut()))
            } else {
                libc::EINVAL
            },
        );
        (*this).id_ = <std_thread_id>::default();
    }
    pub unsafe fn detach(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_thread);
        __cpp2rust_check_thread_6(
            if std_thread::joinable(LvalueRef::bind((this).cast_const())) {
                libc::pthread_detach(((*this).id_.thread_))
            } else {
                libc::EINVAL
            },
        );
        (*this).id_ = <std_thread_id>::default();
    }
    pub unsafe fn get_id(this: LvalueRef<Const<Self>>) -> std_thread_id {
        let this = (this.as_ptr() as *const std_thread);
        return (*this).id_;
    }
    pub unsafe fn native_handle(this: LvalueRef<Self>) -> u64 {
        let this = (this.as_ptr() as *mut std_thread);
        return (*this).id_.thread_;
    }
    pub unsafe fn hardware_concurrency() -> u32 {
        return ((libc::sysconf(((84_u32) as i32))) as u32);
    }
}
impl Destructible for std_thread {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_thread);
        if std_thread::joinable(LvalueRef::bind((this).cast_const())) {
            libcc2rs::terminate();
        }
    }
}
impl MoveAssignable for std_thread {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_thread>,
    ) -> LvalueRef<std_thread> {
        let this = (this.as_ptr() as *mut std_thread);
        let other = (other.as_ptr() as *mut std_thread);
        if std_thread::joinable(LvalueRef::bind((this).cast_const())) {
            libcc2rs::terminate();
        }
        std_thread::swap(LvalueRef::bind(this), LvalueRef::bind(other));
        return LvalueRef::bind(&mut (*this));
    }
}
impl Default for std_thread {
    fn default() -> Self {
        unsafe {
            std_thread {
                id_: <std_thread_id>::default(),
            }
        }
    }
}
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
    pub n: unsafe fn(LvalueRef<Const<B>>) -> i32,
}
impl B {
    const __VTABLE_0: B_VTable = B_VTable {
        __type: TypeInfo::of::<B>(c"1B"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<B>() {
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
        n: |__this| unsafe { B::n(LvalueRef::bind((__this.as_ptr() as *const B))) },
    };
    pub unsafe fn n_virtual(this: LvalueRef<Const<B>>) -> i32 {
        let __f = (*(this.as_ptr() as *const B)).__vptr.get().n;
        __f(this)
    }
}
impl Polymorphic for B {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut B) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut B);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl B {
    unsafe fn delete_virtual(__p: *mut B) {
        let __p = (__p as *mut B);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl B {
    unsafe fn destroy_virtual(this: LvalueRef<B>) {
        let __p = (this.as_ptr() as *mut B);
        let __p = (__p as *mut B);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl B {
    pub unsafe fn n(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const B);
        return 0;
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<B>>) {
        let _a0 = (_a0.as_ptr() as *const B);
        (&raw mut (*this).__vptr).write(VPtr::new(&B::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&B::__VTABLE_0));
    }
}
impl Destructible for B {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut B);
        (&raw mut (*this).__vptr).write(VPtr::new(&B::__VTABLE_0));
        libc::printf(c"~B\n".as_ptr() as *const libc::c_char);
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct D {
    pub __base: B,
    pub v: i32,
    pub s: Vec<libc::c_char>,
}
impl D {
    const __VTABLE_0: B_VTable = B_VTable {
        __type: TypeInfo::of::<D>(c"1D"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, D, __base) as *mut D);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<D>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<B>() {
                return (base_ptr!(__p, __base) as *mut B).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, D, __base) as *mut D);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, D, __base) as *mut D);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        n: |__this| unsafe {
            D::n(LvalueRef::bind(
                (derived_ptr!((__this.as_ptr() as *const B), D, __base) as *const D),
            ))
        },
    };
    pub unsafe fn n_virtual(this: LvalueRef<Const<D>>) -> i32 {
        B::n_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *const D), __base) as *const B),
        ))
    }
}
impl Upcast<B> for D {
    unsafe fn upcast(__p: *mut D) -> *mut B {
        (base_ptr!(__p, __base) as *mut B)
    }
}
impl Downcast<D> for B {
    unsafe fn downcast(__p: *mut B) -> *mut D {
        (derived_ptr!(__p, D, __base) as *mut D)
    }
}
impl Polymorphic for D {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut D) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut B);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl D {
    unsafe fn delete_virtual(__p: *mut D) {
        let __p = (base_ptr!(__p, __base) as *mut B);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl D {
    unsafe fn destroy_virtual(this: LvalueRef<D>) {
        let __p = (this.as_ptr() as *mut D);
        let __p = (base_ptr!(__p, __base) as *mut B);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl D {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut v: i32,
        s: ParameterObject<Vec<libc::c_char>>,
    ) {
        let s = (s.as_ptr() as *mut Vec<libc::c_char>);
        B::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&D::__VTABLE_0));
        (&raw mut (*this).v).write(v);
        (&raw mut (*this).s).write((*s).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).s));
            }
        });
        if ((v) < (0)) {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_runtime_error =
                        Box::leak(Box::new(<std_runtime_error>::zero_init()));
                    std_runtime_error::constructor_2(__p, c"neg".as_ptr());
                    __p
                },
                "std::runtime_error",
                [
                    ("St13runtime_error", |__p| Box::new(__p)),
                    ("St9exception", |__p| {
                        Box::new((base_ptr!(__p, __base) as *mut std_exception))
                    }),
                ],
            );
        }
        libc::printf(c"D%d\n".as_ptr() as *const libc::c_char, (v));
    }
    pub unsafe fn n(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const D);
        return (((*this).v) + ((((*this).s).len() - 1) as i32));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<D>>) {
        let _a0 = (_a0.as_ptr() as *const D);
        B::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&D::__VTABLE_0));
        (&raw mut (*this).v).write((*_a0).v);
        (&raw mut (*this).s).write(((*_a0).s).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).s));
            }
        });
    }
}
impl Destructible for D {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut D);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&D::__VTABLE_0));
        libc::printf(
            c"~D%d %s\n".as_ptr() as *const libc::c_char,
            ((*this).v),
            (((*this).s).as_ptr()),
        );
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).s));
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
pub struct R {
    pub r: *const B,
    pub k: i32,
}
pub unsafe fn f_14(mut a: i32, s: LvalueRef<Const<Vec<libc::c_char>>>) -> i32 {
    let s = (s.as_ptr() as *const Vec<libc::c_char>);
    b_15_guard.init_unsafe(|| unsafe {
        let __static: *const B = {
            let __tmp_8 = libcc2rs::StaticTemporary::<D>::new();
            &(*({
                __tmp_8.init({
                    temporary!(__tmp_9: Vec<libc::c_char> = ZeroInitialization::zero_init());
                    {
                        let mut __v: D = ZeroInitialization::zero_init();
                        D::constructor_1(
                            &raw mut __v,
                            a,
                            ParameterObject::bind(temporary!(
                                __tmp_9 = {
                                    let mut __tmp2 = ((*s).clone());
                                    __tmp2.pop();
                                    __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                                        (c"!".as_ptr()),
                                        (0..).position(|i| *(c"!".as_ptr()).add(i) == 0).unwrap(),
                                    ));
                                    __tmp2.push(0);
                                    __tmp2
                                }
                            )),
                        );
                        __v
                    }
                });
                libcc2rs::register_exit_handler(Box::new(move || unsafe {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(&mut *__tmp_8.get_mut()))
                }));
                &mut *__tmp_8.get_mut()
            }))
            .__base
        };
        libcc2rs::put_static_value(__static);
        libcc2rs::LazyStatic::get(&raw mut b_15);
    });
    return B::n_virtual(LvalueRef::bind(
        &raw const (*(*libcc2rs::LazyStatic::get(&raw mut b_15))),
    ));
}
static mut b_15: libcc2rs::LazyStatic<*const B> =
    libcc2rs::LazyStatic::new(|| unsafe { libcc2rs::take_static_value() });
static b_15_guard: libcc2rs::StaticGuard = libcc2rs::StaticGuard::new();
pub unsafe fn g_16(mut a: i32) -> i32 {
    r_17_guard.init_unsafe(|| unsafe {
        let __static: R = {
            let __tmp_10 = libcc2rs::StaticTemporary::<D>::new();
            R {
                r: &(*({
                    __tmp_10.init({
                        temporary!(__tmp_11: Vec<libc::c_char> = ZeroInitialization::zero_init());
                        {
                            let mut __v: D = ZeroInitialization::zero_init();
                            D::constructor_1(
                                &raw mut __v,
                                a,
                                ParameterObject::bind(temporary!(
                                    __tmp_11 = std::slice::from_raw_parts(
                                        (c"agg".as_ptr()),
                                        (0..)
                                            .take_while(|&i| *(c"agg".as_ptr()).add(i) != 0)
                                            .count()
                                            + 1
                                    )
                                    .to_vec()
                                )),
                            );
                            __v
                        }
                    });
                    libcc2rs::register_exit_handler(Box::new(move || unsafe {
                        Destructible::destroy(ReferenceBinding::bind_lvalue(
                            &mut *__tmp_10.get_mut(),
                        ))
                    }));
                    &mut *__tmp_10.get_mut()
                }))
                .__base,
                k: ((a) * (2)),
            }
        };
        libcc2rs::put_static_value(__static);
        libcc2rs::LazyStatic::get(&raw mut r_17);
    });
    return ((B::n_virtual(LvalueRef::bind(
        &raw const (*(*libcc2rs::LazyStatic::get(&raw mut r_17)).r),
    ))) + ((*libcc2rs::LazyStatic::get(&raw mut r_17)).k));
}
static mut r_17: libcc2rs::LazyStatic<R> =
    libcc2rs::LazyStatic::new(|| unsafe { libcc2rs::take_static_value() });
static r_17_guard: libcc2rs::StaticGuard = libcc2rs::StaticGuard::new();
pub unsafe fn h_18(mut a: i32) -> i32 {
    x_19_guard.init_unsafe(|| unsafe {
        let __static: *const i32 = {
            let __tmp_12 = libcc2rs::StaticTemporary::<i32>::new();
            {
                __tmp_12.init(((a) * (3)));
                &mut *__tmp_12.get_mut()
            }
        };
        libcc2rs::put_static_value(__static);
        libcc2rs::LazyStatic::get(&raw mut x_19);
    });
    y_20_guard.init_unsafe(|| unsafe {
        let __static: *mut i32 = {
            let __tmp_13 = libcc2rs::StaticTemporary::<i32>::new();
            {
                __tmp_13.init(((a) + (1)));
                &mut *__tmp_13.get_mut()
            }
        };
        libcc2rs::put_static_value(__static);
        libcc2rs::LazyStatic::get(&raw mut y_20);
    });
    (*(*libcc2rs::LazyStatic::get(&raw mut y_20))).postfix_inc();
    return (((*(*libcc2rs::LazyStatic::get(&raw mut x_19))) * (100))
        + (*(*libcc2rs::LazyStatic::get(&raw mut y_20))));
}
static mut x_19: libcc2rs::LazyStatic<*const i32> =
    libcc2rs::LazyStatic::new(|| unsafe { libcc2rs::take_static_value() });
static x_19_guard: libcc2rs::StaticGuard = libcc2rs::StaticGuard::new();
static mut y_20: libcc2rs::LazyStatic<*mut i32> =
    libcc2rs::LazyStatic::new(|| unsafe { libcc2rs::take_static_value() });
static y_20_guard: libcc2rs::StaticGuard = libcc2rs::StaticGuard::new();
pub unsafe fn arr_21(mut a: i32) -> i32 {
    x_22_guard.init_unsafe(|| unsafe {
        let __static: *const [i32; 3] = {
            let __tmp_14 = libcc2rs::StaticTemporary::<[i32; 3]>::new();
            {
                __tmp_14.init([a, ((a) + (1)), ((a) + (2))]);
                &mut *__tmp_14.get_mut()
            }
        };
        libcc2rs::put_static_value(__static);
        libcc2rs::LazyStatic::get(&raw mut x_22);
    });
    return ((((*(*libcc2rs::LazyStatic::get(&raw mut x_22)))[(0) as usize])
        + (((*(*libcc2rs::LazyStatic::get(&raw mut x_22)))[(1) as usize]) * (10)))
        + (((*(*libcc2rs::LazyStatic::get(&raw mut x_22)))[(2) as usize]) * (100)));
}
static mut x_22: libcc2rs::LazyStatic<*const [i32; 3]> =
    libcc2rs::LazyStatic::new(|| unsafe { libcc2rs::take_static_value() });
static x_22_guard: libcc2rs::StaticGuard = libcc2rs::StaticGuard::new();
pub unsafe fn t_23(mut a: i32) -> i32 {
    b_24_guard.with(|__guard| {
        __guard.init_unsafe(|| unsafe {
            let __static: *const B = {
                let __tmp_15 = libcc2rs::StaticTemporary::<D>::new();
                &(*({
                    __tmp_15.init({
                        temporary!(__tmp_16: Vec<libc::c_char> = ZeroInitialization::zero_init());
                        {
                            let mut __v: D = ZeroInitialization::zero_init();
                            D::constructor_1(
                                &raw mut __v,
                                a,
                                ParameterObject::bind(temporary!(
                                    __tmp_16 = std::slice::from_raw_parts(
                                        (c"tl".as_ptr()),
                                        (0..)
                                            .take_while(|&i| *(c"tl".as_ptr()).add(i) != 0)
                                            .count()
                                            + 1
                                    )
                                    .to_vec()
                                )),
                            );
                            __v
                        }
                    });
                    libcc2rs::register_thread_handler(Box::new(move || unsafe {
                        Destructible::destroy(ReferenceBinding::bind_lvalue(
                            &mut *__tmp_15.get_mut(),
                        ))
                    }));
                    &mut *__tmp_15.get_mut()
                }))
                .__base
            };
            libcc2rs::put_static_value(__static);
            libcc2rs::LazyThreadLocal::get(&raw mut b_24);
        })
    });
    return B::n_virtual(LvalueRef::bind(
        &raw const (*(*libcc2rs::LazyThreadLocal::get(&raw mut b_24))),
    ));
}
static mut b_24: libcc2rs::LazyThreadLocal<*const B> =
    libcc2rs::LazyThreadLocal::new(|| unsafe { libcc2rs::take_static_value() });
thread_local!(
    static b_24_guard: libcc2rs::StaticGuard = libcc2rs::StaticGuard::new();
);
pub unsafe fn name_25(mut i: i32) -> LvalueRef<Const<Vec<libc::c_char>>> {
    n_26_guard.init_unsafe(|| unsafe {
        let __static: *const Vec<libc::c_char> = {
            let __tmp_17 = libcc2rs::StaticTemporary::<Vec<libc::c_char>>::new();
            {
                __tmp_17.init({
                    let mut __tmp2 = ((i)
                        .format_into(&mut std::fmt::NumBuffer::new())
                        .bytes()
                        .map(|__b| __b as libc::c_char)
                        .chain([0])
                        .collect::<Vec<_>>());
                    __tmp2.pop();
                    __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                        (c"th".as_ptr()),
                        (0..).position(|i| *(c"th".as_ptr()).add(i) == 0).unwrap(),
                    ));
                    __tmp2.push(0);
                    __tmp2
                });
                libcc2rs::register_exit_handler(Box::new(move || unsafe {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(&mut *__tmp_17.get_mut()))
                }));
                &mut *__tmp_17.get_mut()
            }
        };
        libcc2rs::put_static_value(__static);
        libcc2rs::LazyStatic::get(&raw mut n_26);
    });
    return LvalueRef::bind((*libcc2rs::LazyStatic::get(&raw mut n_26)));
}
static mut n_26: libcc2rs::LazyStatic<*const Vec<libc::c_char>> =
    libcc2rs::LazyStatic::new(|| unsafe { libcc2rs::take_static_value() });
static n_26_guard: libcc2rs::StaticGuard = libcc2rs::StaticGuard::new();
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    match ::libcc2rs::catch::<()>(&["St9exception"], || unsafe {
        {
            temporary!(__tmp_18: Vec<libc::c_char> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_18 = std::slice::from_raw_parts(
                        (c"x".as_ptr()),
                        (0..).take_while(|&i| *(c"x".as_ptr()).add(i) != 0).count() + 1
                    )
                    .to_vec()
                );
                f_14(-1_i32, LvalueRef::bind(&mut __tmp_18))
            })
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_exception>("St9exception") {
                let e: *const std_exception = __thrown;
                libc::printf(
                    c"%s\n".as_ptr() as *const libc::c_char,
                    (std_exception::what_virtual(LvalueRef::bind(&raw const (*e)))),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    {
        temporary!(__tmp_19: Vec<libc::c_char> = ZeroInitialization::zero_init());
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            ({
                temporary!(
                    __tmp_19 = std::slice::from_raw_parts(
                        (c"abc".as_ptr()),
                        (0..)
                            .take_while(|&i| *(c"abc".as_ptr()).add(i) != 0)
                            .count()
                            + 1
                    )
                    .to_vec()
                );
                f_14(5, LvalueRef::bind(&mut __tmp_19))
            }),
        )
    };
    {
        temporary!(__tmp_20: Vec<libc::c_char> = ZeroInitialization::zero_init());
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            ({
                temporary!(
                    __tmp_20 = std::slice::from_raw_parts(
                        (c"zz".as_ptr()),
                        (0..).take_while(|&i| *(c"zz".as_ptr()).add(i) != 0).count() + 1
                    )
                    .to_vec()
                );
                f_14(7, LvalueRef::bind(&mut __tmp_20))
            }),
        )
    };
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, (g_16(4)));
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, (g_16(9)));
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, (h_18(2)));
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, (h_18(3)));
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, (arr_21(1)));
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, (arr_21(5)));
    libc::printf(
        c"%s %s\n".as_ptr() as *const libc::c_char,
        ((*((name_25(4)).as_ptr() as *const Vec<libc::c_char>)).as_ptr()),
        ((*((name_25(6)).as_ptr() as *const Vec<libc::c_char>)).as_ptr()),
    );
    {
        temporary!(__tmp_22: FnPtr<fn()> = ZeroInitialization::zero_init());
        temporary!(__tmp_21: std_thread = ZeroInitialization::zero_init());
        std_thread::join(LvalueRef::bind(
            &mut (*(temporary!(
                __tmp_21,
                std_thread::constructor_2_1(
                    &raw mut __tmp_21,
                    RvalueRef::bind(temporary!(
                        __tmp_22 = FnPtr::<fn()>::new(|| {
                            unsafe {
                                libc::printf(c"%d\n".as_ptr() as *const libc::c_char, (t_23(3)));
                                libc::printf(c"%d\n".as_ptr() as *const libc::c_char, (t_23(8)));
                            }
                        })
                    ))
                )
            ))),
        ))
    };
    libc::puts((c"end".as_ptr()));
    0
}
impl Constructor<(RvalueRef<Self>,)> for std_thread_id {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl MoveAssignable
    for std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__
{
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::move_assign is never defined"
        )
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
