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
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_coroutine_handle_void_ {
    address_: *mut ::libc::c_void,
}
impl std_coroutine_handle_void_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut _a0: *mut ::libc::c_void) {
        (&raw mut (*this).address_).write(std::ptr::null_mut());
    }
    pub unsafe fn operator_assign_3(
        this: LvalueRef<Self>,
        mut _a0: *mut ::libc::c_void,
    ) -> LvalueRef<std_coroutine_handle_void_> {
        let this = this.as_ptr() as *mut std_coroutine_handle_void_;
        (*this).address_ = std::ptr::null_mut();
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn address(this: LvalueRef<Const<Self>>) -> *mut ::libc::c_void {
        let this = this.as_ptr() as *const std_coroutine_handle_void_;
        return (*this).address_;
    }
    pub unsafe fn from_address(mut address: *mut ::libc::c_void) -> std_coroutine_handle_void_ {
        let mut result: std_coroutine_handle_void_ = <std_coroutine_handle_void_>::default();
        result.address_ = address;
        return result;
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_coroutine_handle_void_;
        return !(((*this).address_).is_null());
    }
    pub unsafe fn done(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_coroutine_handle_void_;
        return libcc2rs::coroutine::done((*this).address_);
    }
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>) {
        let this = this.as_ptr() as *const std_coroutine_handle_void_;
        libcc2rs::coroutine::resume((*this).address_);
    }
    pub unsafe fn resume(this: LvalueRef<Const<Self>>) {
        let this = this.as_ptr() as *const std_coroutine_handle_void_;
        libcc2rs::coroutine::resume((*this).address_);
    }
    pub unsafe fn destroy(this: LvalueRef<Const<Self>>) {
        let this = this.as_ptr() as *const std_coroutine_handle_void_;
        libcc2rs::coroutine::destroy((*this).address_);
    }
}
impl Default for std_coroutine_handle_void_ {
    fn default() -> Self {
        unsafe {
            std_coroutine_handle_void_ {
                address_: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_coroutine_handle_std_noop_coroutine_promise_ {
    address_: *mut ::libc::c_void,
}
impl std_coroutine_handle_std_noop_coroutine_promise_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn to_std_coroutine_handle_void_(
        this: LvalueRef<Const<Self>>,
    ) -> std_coroutine_handle_void_ {
        let this = this.as_ptr() as *const std_coroutine_handle_std_noop_coroutine_promise_;
        return std_coroutine_handle_void_::from_address((*this).address_);
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_coroutine_handle_std_noop_coroutine_promise_;
        return true;
    }
    pub unsafe fn done(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_coroutine_handle_std_noop_coroutine_promise_;
        return false;
    }
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>) {
        let this = this.as_ptr() as *const std_coroutine_handle_std_noop_coroutine_promise_;
    }
    pub unsafe fn resume(this: LvalueRef<Const<Self>>) {
        let this = this.as_ptr() as *const std_coroutine_handle_std_noop_coroutine_promise_;
    }
    pub unsafe fn destroy(this: LvalueRef<Const<Self>>) {
        let this = this.as_ptr() as *const std_coroutine_handle_std_noop_coroutine_promise_;
    }
    pub unsafe fn promise(this: LvalueRef<Const<Self>>) -> LvalueRef<std_noop_coroutine_promise> {
        let this = this.as_ptr() as *const std_coroutine_handle_std_noop_coroutine_promise_;
        return LvalueRef::bind(
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut __cpp2rust_noop_promise_0)),
        );
    }
    pub unsafe fn address(this: LvalueRef<Const<Self>>) -> *mut ::libc::c_void {
        let this = this.as_ptr() as *const std_coroutine_handle_std_noop_coroutine_promise_;
        return (*this).address_;
    }
}
impl Default for std_coroutine_handle_std_noop_coroutine_promise_ {
    fn default() -> Self {
        unsafe {
            std_coroutine_handle_std_noop_coroutine_promise_ {
                address_: <*mut ::libc::c_void as libcc2rs::coroutine::Handle>::noop(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_coroutine_handle_Named_promise_type_ {
    address_: *mut ::libc::c_void,
}
impl std_coroutine_handle_Named_promise_type_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn from_promise(
        promise: LvalueRef<Named_promise_type>,
    ) -> std_coroutine_handle_Named_promise_type_ {
        let promise = promise.as_ptr() as *mut Named_promise_type;
        return std_coroutine_handle_Named_promise_type_::from_address(
            <*mut ::libc::c_void as libcc2rs::coroutine::Handle>::from_promise(
                (promise) as *mut ::libc::c_void,
            ),
        );
    }
    pub unsafe fn from_address(
        mut address: *mut ::libc::c_void,
    ) -> std_coroutine_handle_Named_promise_type_ {
        let mut result: std_coroutine_handle_Named_promise_type_ =
            <std_coroutine_handle_Named_promise_type_>::default();
        result.address_ = address;
        return result;
    }
    pub unsafe fn to_std_coroutine_handle_void_(
        this: LvalueRef<Const<Self>>,
    ) -> std_coroutine_handle_void_ {
        let this = this.as_ptr() as *const std_coroutine_handle_Named_promise_type_;
        return std_coroutine_handle_void_::from_address((*this).address_);
    }
    pub unsafe fn destroy(this: LvalueRef<Const<Self>>) {
        let this = this.as_ptr() as *const std_coroutine_handle_Named_promise_type_;
        libcc2rs::coroutine::destroy((*this).address_);
    }
    pub unsafe fn promise(this: LvalueRef<Const<Self>>) -> LvalueRef<Named_promise_type> {
        let this = this.as_ptr() as *const std_coroutine_handle_Named_promise_type_;
        return LvalueRef::bind(
            &mut (*((libcc2rs::coroutine::promise((*this).address_)) as *mut Named_promise_type)),
        );
    }
}
impl Default for std_coroutine_handle_Named_promise_type_ {
    fn default() -> Self {
        unsafe {
            std_coroutine_handle_Named_promise_type_ {
                address_: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_coroutine_handle_Task_int__promise_type_ {
    address_: *mut ::libc::c_void,
}
impl std_coroutine_handle_Task_int__promise_type_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn from_promise(
        promise: LvalueRef<Task_int__promise_type>,
    ) -> std_coroutine_handle_Task_int__promise_type_ {
        let promise = promise.as_ptr() as *mut Task_int__promise_type;
        return std_coroutine_handle_Task_int__promise_type_::from_address(
            <*mut ::libc::c_void as libcc2rs::coroutine::Handle>::from_promise(
                (promise) as *mut ::libc::c_void,
            ),
        );
    }
    pub unsafe fn from_address(
        mut address: *mut ::libc::c_void,
    ) -> std_coroutine_handle_Task_int__promise_type_ {
        let mut result: std_coroutine_handle_Task_int__promise_type_ =
            <std_coroutine_handle_Task_int__promise_type_>::default();
        result.address_ = address;
        return result;
    }
    pub unsafe fn to_std_coroutine_handle_void_(
        this: LvalueRef<Const<Self>>,
    ) -> std_coroutine_handle_void_ {
        let this = this.as_ptr() as *const std_coroutine_handle_Task_int__promise_type_;
        return std_coroutine_handle_void_::from_address((*this).address_);
    }
    pub unsafe fn resume(this: LvalueRef<Const<Self>>) {
        let this = this.as_ptr() as *const std_coroutine_handle_Task_int__promise_type_;
        libcc2rs::coroutine::resume((*this).address_);
    }
    pub unsafe fn destroy(this: LvalueRef<Const<Self>>) {
        let this = this.as_ptr() as *const std_coroutine_handle_Task_int__promise_type_;
        libcc2rs::coroutine::destroy((*this).address_);
    }
    pub unsafe fn promise(this: LvalueRef<Const<Self>>) -> LvalueRef<Task_int__promise_type> {
        let this = this.as_ptr() as *const std_coroutine_handle_Task_int__promise_type_;
        return LvalueRef::bind(
            &mut (*((libcc2rs::coroutine::promise((*this).address_))
                as *mut Task_int__promise_type)),
        );
    }
}
impl Default for std_coroutine_handle_Task_int__promise_type_ {
    fn default() -> Self {
        unsafe {
            std_coroutine_handle_Task_int__promise_type_ {
                address_: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_coroutine_handle_Task_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_
{
    address_: *mut ::libc::c_void,
}
impl std_coroutine_handle_Task_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn from_promise ( promise: LvalueRef<Task_std_basic_string_char___promise_type >, ) -> std_coroutine_handle_Task_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_ { let promise =  promise.as_ptr() as *mut Task_std_basic_string_char___promise_type  ; return std_coroutine_handle_Task_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::from_address ( <*mut ::libc::c_void as libcc2rs::coroutine::Handle>::from_promise(   (promise ) as *mut ::libc::c_void    ) , ) ;
} pub unsafe fn from_address ( mut address : *mut ::libc::c_void , ) -> std_coroutine_handle_Task_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_ { let mut result : std_coroutine_handle_Task_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_ = <std_coroutine_handle_Task_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_ >::default() ;
;
;
result . address_ = address ;
return result ;
} pub unsafe fn to_std_coroutine_handle_void_ ( this: LvalueRef<Const<Self>> , ) -> std_coroutine_handle_void_ { let this =  this.as_ptr() as *const std_coroutine_handle_Task_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_  ; return std_coroutine_handle_void_::from_address ( ( * this ) . address_ , ) ;
} pub unsafe fn resume ( this: LvalueRef<Const<Self>> , ) { let this =  this.as_ptr() as *const std_coroutine_handle_Task_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_  ; libcc2rs::coroutine::resume( ( * this ) . address_  ) ;
} pub unsafe fn destroy ( this: LvalueRef<Const<Self>> , ) { let this =  this.as_ptr() as *const std_coroutine_handle_Task_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_  ; libcc2rs::coroutine::destroy( ( * this ) . address_  ) ;
} pub unsafe fn promise ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Task_std_basic_string_char___promise_type > { let this =  this.as_ptr() as *const std_coroutine_handle_Task_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_  ; return LvalueRef ::bind ( & mut ( * ( ( libcc2rs::coroutine::promise( ( * this ) . address_  ) ) as *mut Task_std_basic_string_char___promise_type ) ) ) ;
} }
impl Default for std_coroutine_handle_Task_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_ { fn default() -> Self { unsafe { std_coroutine_handle_Task_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_ { address_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_coroutine_handle_Counted_promise_type_ {
    address_: *mut ::libc::c_void,
}
impl std_coroutine_handle_Counted_promise_type_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn from_address(
        mut address: *mut ::libc::c_void,
    ) -> std_coroutine_handle_Counted_promise_type_ {
        let mut result: std_coroutine_handle_Counted_promise_type_ =
            <std_coroutine_handle_Counted_promise_type_>::default();
        result.address_ = address;
        return result;
    }
    pub unsafe fn to_std_coroutine_handle_void_(
        this: LvalueRef<Const<Self>>,
    ) -> std_coroutine_handle_void_ {
        let this = this.as_ptr() as *const std_coroutine_handle_Counted_promise_type_;
        return std_coroutine_handle_void_::from_address((*this).address_);
    }
}
impl Default for std_coroutine_handle_Counted_promise_type_ {
    fn default() -> Self {
        unsafe {
            std_coroutine_handle_Counted_promise_type_ {
                address_: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_noop_coroutine_promise {
    __empty: EmptyObject,
}
pub static mut __cpp2rust_noop_promise_0: std::cell::LazyCell<std_noop_coroutine_promise> =
    std::cell::LazyCell::new(|| unsafe { <std_noop_coroutine_promise>::default() });
pub unsafe fn noop_coroutine_1() -> std_coroutine_handle_std_noop_coroutine_promise_ {
    return <std_coroutine_handle_std_noop_coroutine_promise_>::default();
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_suspend_always {
    __empty: EmptyObject,
}
impl std_suspend_always {
    pub unsafe fn await_ready(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_suspend_always;
        return false;
    }
    pub unsafe fn await_suspend(this: LvalueRef<Const<Self>>, mut _a0: std_coroutine_handle_void_) {
        let this = this.as_ptr() as *const std_suspend_always;
    }
    pub unsafe fn await_resume(this: LvalueRef<Const<Self>>) {
        let this = this.as_ptr() as *const std_suspend_always;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_suspend_never {
    __empty: EmptyObject,
}
impl std_suspend_never {
    pub unsafe fn await_ready(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_suspend_never;
        return true;
    }
    pub unsafe fn await_suspend(this: LvalueRef<Const<Self>>, mut _a0: std_coroutine_handle_void_) {
        let this = this.as_ptr() as *const std_suspend_never;
    }
    pub unsafe fn await_resume(this: LvalueRef<Const<Self>>) {
        let this = this.as_ptr() as *const std_suspend_never;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Task_int__promise_type {
    pub value: i32,
    pub log: CxxVector<i32>,
    pub next: std_coroutine_handle_void_,
}
impl Task_int__promise_type {
    pub unsafe fn get_return_object(this: LvalueRef<Self>, __return: *mut Task_int_) {
        let this = this.as_ptr() as *mut Task_int__promise_type;
        __return.write(Task_int_ {
            handle: std_coroutine_handle_Task_int__promise_type_::from_promise(LvalueRef::bind(
                &mut (*this),
            )),
        });
        return;
    }
    pub unsafe fn initial_suspend(this: LvalueRef<Self>) -> std_suspend_always {
        let this = this.as_ptr() as *mut Task_int__promise_type;
        return <std_suspend_always>::default();
    }
    pub unsafe fn final_suspend(this: LvalueRef<Self>) -> std_suspend_always {
        let this = this.as_ptr() as *mut Task_int__promise_type;
        return <std_suspend_always>::default();
    }
    pub unsafe fn return_value(this: LvalueRef<Self>, mut x: i32) {
        let this = this.as_ptr() as *mut Task_int__promise_type;
        (*this).value = x;
    }
    pub unsafe fn unhandled_exception(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Task_int__promise_type;
        libcc2rs::terminate();
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Task_int__promise_type>) {
        let _a0 = _a0.as_ptr() as *mut Task_int__promise_type;
        (&raw mut (*this).value).write((*_a0).value);
        Constructor::construct(&raw mut (*this).log, ((&mut (*_a0).log).bind_rvalue(),));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).log));
            }
        });
        (&raw mut (*this).next).write((*_a0).next);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).value).write(0_i32);
        Constructor::construct(
            &raw mut (*this).log,
            (
                (&mut (CxxInitializerList::new(&mut ([7]) as *const i32, 1)))
                    .bind_parameter_object(),
            ),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).log));
            }
        });
        (&raw mut (*this).next).write({ temporary!(__tmp_0: std_coroutine_handle_std_noop_coroutine_promise_ = ZeroInitialization::zero_init());std_coroutine_handle_std_noop_coroutine_promise_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_0 = noop_coroutine_1 ( ) ) ) ) ) , ) } );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Task_int_ {
    pub handle: std_coroutine_handle_Task_int__promise_type_,
}
impl Task_int_ {
    pub unsafe fn get(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut Task_int_;
        std_coroutine_handle_Task_int__promise_type_::resume(LvalueRef::bind(
            &raw const (*this).handle,
        ));
        return (*((std_coroutine_handle_Task_int__promise_type_::promise(LvalueRef::bind(
            &raw const (*this).handle,
        )))
        .as_ptr() as *mut Task_int__promise_type))
            .value;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Destructible for Task_int_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut Task_int_;
        std_coroutine_handle_Task_int__promise_type_::destroy(LvalueRef::bind(
            &raw const (*this).handle,
        ));
    }
}
impl Default for Task_int_ {
    fn default() -> Self {
        unsafe {
            Task_int_ {
                handle: <std_coroutine_handle_Task_int__promise_type_>::default(),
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
pub struct Task_std_basic_string_char___promise_type {
    pub value: Vec<libc::c_char>,
    pub log: CxxVector<i32>,
    pub next: std_coroutine_handle_void_,
}
impl Task_std_basic_string_char___promise_type {
    pub unsafe fn get_return_object(
        this: LvalueRef<Self>,
        __return: *mut Task_std_basic_string_char__std_char_traits_char___std_allocator_char___,
    ) {
        let this = this.as_ptr() as *mut Task_std_basic_string_char___promise_type;
        __return .write ( Task_std_basic_string_char__std_char_traits_char___std_allocator_char___ { handle : std_coroutine_handle_Task_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::from_promise ( LvalueRef ::bind ( & mut ( * this ) ) , ) , } ) ;
        return;
    }
    pub unsafe fn initial_suspend(this: LvalueRef<Self>) -> std_suspend_always {
        let this = this.as_ptr() as *mut Task_std_basic_string_char___promise_type;
        return <std_suspend_always>::default();
    }
    pub unsafe fn final_suspend(this: LvalueRef<Self>) -> std_suspend_always {
        let this = this.as_ptr() as *mut Task_std_basic_string_char___promise_type;
        return <std_suspend_always>::default();
    }
    pub unsafe fn return_value(this: LvalueRef<Self>, x: ParameterObject<Vec<libc::c_char>>) {
        let x = x.as_ptr() as *mut Vec<libc::c_char>;
        let this = this.as_ptr() as *mut Task_std_basic_string_char___promise_type;
        {
            (*this).value = std::mem::replace(&mut (*x), vec![0]);
        };
    }
    pub unsafe fn yield_value(
        this: LvalueRef<Self>,
        x: ParameterObject<Vec<libc::c_char>>,
    ) -> std_suspend_always {
        let x = x.as_ptr() as *mut Vec<libc::c_char>;
        let this = this.as_ptr() as *mut Task_std_basic_string_char___promise_type;
        {
            (*this).value = std::mem::replace(&mut (*x), vec![0]);
        };
        CxxVector::push_back((&mut (*this).log).bind_lvalue(), 1);
        return <std_suspend_always>::default();
    }
    pub unsafe fn unhandled_exception(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Task_std_basic_string_char___promise_type;
        libcc2rs::terminate();
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: RvalueRef<Task_std_basic_string_char___promise_type>,
    ) {
        let _a0 = _a0.as_ptr() as *mut Task_std_basic_string_char___promise_type;
        (&raw mut (*this).value).write(std::mem::replace(&mut (*_a0).value, vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
            }
        });
        Constructor::construct(&raw mut (*this).log, ((&mut (*_a0).log).bind_rvalue(),));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).log));
            }
        });
        (&raw mut (*this).next).write((*_a0).next);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).value).write(vec![0]);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
            }
        });
        Constructor::construct(
            &raw mut (*this).log,
            (
                (&mut (CxxInitializerList::new(&mut ([7]) as *const i32, 1)))
                    .bind_parameter_object(),
            ),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).log));
            }
        });
        (&raw mut (*this).next).write({ temporary!(__tmp_1: std_coroutine_handle_std_noop_coroutine_promise_ = ZeroInitialization::zero_init());std_coroutine_handle_std_noop_coroutine_promise_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_1 = noop_coroutine_1 ( ) ) ) ) ) , ) } );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Task_std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub handle : std_coroutine_handle_Task_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_ , }
impl Task_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn get(this: LvalueRef<Self>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr()
            as *mut Task_std_basic_string_char__std_char_traits_char___std_allocator_char___;
        std_coroutine_handle_Task_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::resume ( LvalueRef::bind(&raw const ( * this ) . handle ) , ) ;
        __return .write ( (( * ((std_coroutine_handle_Task_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::promise ( LvalueRef::bind(&raw const ( * this ) . handle ) , ) ).as_ptr() as *mut Task_std_basic_string_char___promise_type ) ) . value ).clone() ) ;
        return;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Destructible for Task_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr()
            as *mut Task_std_basic_string_char__std_char_traits_char___std_allocator_char___;
        std_coroutine_handle_Task_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::destroy ( LvalueRef::bind(&raw const ( * this ) . handle ) , ) ;
    }
}
impl Default for Task_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    fn default() -> Self {
        unsafe {
            Task_std_basic_string_char__std_char_traits_char___std_allocator_char___ { handle : <std_coroutine_handle_Task_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_ >::default() , }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Named_promise_type {
    pub name: Vec<libc::c_char>,
}
impl Named_promise_type {
    pub unsafe fn constructor_1(
        this: *mut Self,
        name: LvalueRef<Const<Vec<libc::c_char>>>,
        mut count: i32,
    ) {
        let name = name.as_ptr() as *const Vec<libc::c_char>;
        (&raw mut (*this).name).write({
            temporary!(__tmp_2: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                let mut __s = (*name).clone();
                __s.append_chars(
                    (*temporary!(
                        __tmp_2 = i32::format_into(count, &mut std::fmt::NumBuffer::new())
                            .bytes()
                            .map(|__b| __b as libc::c_char)
                            .chain([0])
                            .collect::<Vec<_>>()
                    ))
                    .chars(),
                );
                __s
            }
        });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).name));
            }
        });
    }
    pub unsafe fn constructor_2(this: *mut Self) {
        (&raw mut (*this).name).write(
            std::slice::from_raw_parts(
                c"none".as_ptr(),
                (0..)
                    .take_while(|&i| *(c"none".as_ptr()).add(i) != 0)
                    .count()
                    + 1,
            )
            .to_vec(),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).name));
            }
        });
    }
    pub unsafe fn get_return_object(this: LvalueRef<Self>) -> Named {
        let this = this.as_ptr() as *mut Named_promise_type;
        return Named {
            handle: std_coroutine_handle_Named_promise_type_::from_promise(LvalueRef::bind(
                &mut (*this),
            )),
        };
    }
    pub unsafe fn initial_suspend(this: LvalueRef<Self>) -> std_suspend_never {
        let this = this.as_ptr() as *mut Named_promise_type;
        return <std_suspend_never>::default();
    }
    pub unsafe fn final_suspend(this: LvalueRef<Self>) -> std_suspend_always {
        let this = this.as_ptr() as *mut Named_promise_type;
        return <std_suspend_always>::default();
    }
    pub unsafe fn return_void(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Named_promise_type;
    }
    pub unsafe fn unhandled_exception(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Named_promise_type;
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<Named_promise_type>) {
        let _a0 = _a0.as_ptr() as *mut Named_promise_type;
        (&raw mut (*this).name).write(std::mem::replace(&mut (*_a0).name, vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).name));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Named {
    pub handle: std_coroutine_handle_Named_promise_type_,
}
impl Named {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Named {
    fn default() -> Self {
        unsafe {
            Named {
                handle: <std_coroutine_handle_Named_promise_type_>::default(),
            }
        }
    }
}
pub unsafe fn twice_3(__return: *mut Task_int_, mut x: i32) {
    let __promise = Box::leak(Box::new({
        let mut __v: Task_int__promise_type = ZeroInitialization::zero_init();
        {
            (&raw mut (*&raw mut __v).value).write(x);
            Constructor::construct(
                &raw mut (*&raw mut __v).log,
                (
                    (&mut (CxxInitializerList::new(&mut ([7]) as *const i32, 1)))
                        .bind_parameter_object(),
                ),
            );
            let _unwind = ::libcc2rs::UnwindGuard::new({
                let __field = &raw mut (*&raw mut __v).log;
                move || {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__field.add(0)));
                }
            });
            (&raw mut (*&raw mut __v).next).write({ temporary!(__tmp_3: std_coroutine_handle_std_noop_coroutine_promise_ = ZeroInitialization::zero_init());std_coroutine_handle_std_noop_coroutine_promise_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_3 = noop_coroutine_1 ( ) ) ) ) ) , ) } ) ;
        };
        __v
    })) as *mut Task_int__promise_type;
    let __frame = ::libcc2rs::coroutine::Handle::create((__promise) as *mut ::libc::c_void);
    Task_int__promise_type::get_return_object(LvalueRef::bind(&raw mut (*__promise)), __return);
    ::libcc2rs::coroutine::start(&__frame, {
        async move {
            unsafe {
                let _ = &x;
                let _owned___promise = ::libcc2rs::coroutine::OnDrop::new({
                    move || unsafe {
                        {
                            let __p = __promise;
                            if !__p.is_null() {
                                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                                ::std::mem::drop(Box::from_raw(__p))
                            }
                        };
                    }
                });
                {
                    temporary!(__tmp_4: std_suspend_always = ZeroInitialization::zero_init());
                    {
                        let __awaiter_0: *mut std_suspend_always = temporary!(
                            __tmp_4 = Task_int__promise_type::initial_suspend(LvalueRef::bind(
                                &raw mut (*__promise)
                            ),)
                        );
                        if !(std_suspend_always::await_ready(LvalueRef::bind(
                            &raw const (*__awaiter_0),
                        ))) {
                            let __await_suspend = {
                                move || unsafe {
                                    {
                                        temporary!(__tmp_5: std_coroutine_handle_Task_int__promise_type_ = ZeroInitialization::zero_init());
                                        std_suspend_always::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_0 ) ) , std_coroutine_handle_Task_int__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_5 = std_coroutine_handle_Task_int__promise_type_::from_address ( __frame , ) ) ) ) ) , ) , )
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                        }
                        std_suspend_always::await_resume(LvalueRef::bind(&raw const (*__awaiter_0)))
                    }
                };
                let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async {
                    unsafe {
                        {
                            Task_int__promise_type::return_value(
                                LvalueRef::bind(&raw mut (*__promise)),
                                (x) * (2),
                            );
                            return ::libcc2rs::Flow::Return(());
                        };
                        ::libcc2rs::Flow::Next
                    }
                })
                .await;
                if let Err(__caught) = __result {
                    ::libcc2rs::coroutine::unhandled(&__frame, __caught, || unsafe {
                        Task_int__promise_type::unhandled_exception(LvalueRef::bind(
                            &raw mut (*__promise),
                        ));
                    })
                    .await;
                }
                {
                    temporary!(__tmp_6: std_suspend_always = ZeroInitialization::zero_init());
                    {
                        let __awaiter_1: *mut std_suspend_always = temporary!(
                            __tmp_6 = Task_int__promise_type::final_suspend(LvalueRef::bind(
                                &raw mut (*__promise)
                            ),)
                        );
                        if !(std_suspend_always::await_ready(LvalueRef::bind(
                            &raw const (*__awaiter_1),
                        ))) {
                            let __await_suspend = {
                                move || unsafe {
                                    {
                                        temporary!(__tmp_7: std_coroutine_handle_Task_int__promise_type_ = ZeroInitialization::zero_init());
                                        std_suspend_always::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_1 ) ) , std_coroutine_handle_Task_int__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_7 = std_coroutine_handle_Task_int__promise_type_::from_address ( __frame , ) ) ) ) ) , ) , )
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend).await;
                        }
                        std_suspend_always::await_resume(LvalueRef::bind(&raw const (*__awaiter_1)))
                    }
                };
            }
        }
    });
}
pub unsafe fn join_4(
    __return: *mut Task_std_basic_string_char__std_char_traits_char___std_allocator_char___,
    a: ParameterObject<Vec<libc::c_char>>,
    mut b: *const libc::c_char,
) {
    let a = a.as_ptr() as *mut Vec<libc::c_char>;
    let a = Box::leak(Box::new(std::mem::replace(&mut (*a), vec![0]))) as *mut Vec<libc::c_char>;
    let __promise = {
        let __p: *mut Task_std_basic_string_char___promise_type = Box::leak(Box::new(
            <Task_std_basic_string_char___promise_type>::zero_init(),
        ));
        Task_std_basic_string_char___promise_type::constructor_1(__p);
        __p
    };
    let __frame = ::libcc2rs::coroutine::Handle::create((__promise) as *mut ::libc::c_void);
    Task_std_basic_string_char___promise_type::get_return_object(
        LvalueRef::bind(&raw mut (*__promise)),
        __return,
    );
    ::libcc2rs::coroutine::start(&__frame, {
        async move {
            unsafe {
                let _owned_a = ::libcc2rs::coroutine::OnDrop::new({
                    move || unsafe {
                        {
                            let __p = a;
                            if !__p.is_null() {
                                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                                ::std::mem::drop(Box::from_raw(__p))
                            }
                        };
                    }
                });
                let _ = &b;
                let _owned___promise = ::libcc2rs::coroutine::OnDrop::new({
                    move || unsafe {
                        {
                            let __p = __promise;
                            if !__p.is_null() {
                                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                                ::std::mem::drop(Box::from_raw(__p))
                            }
                        };
                    }
                });
                {
                    temporary!(__tmp_8: std_suspend_always = ZeroInitialization::zero_init());
                    {
                        let __awaiter_2: *mut std_suspend_always = temporary!(
                            __tmp_8 = Task_std_basic_string_char___promise_type::initial_suspend(
                                LvalueRef::bind(&raw mut (*__promise)),
                            )
                        );
                        if !(std_suspend_always::await_ready(LvalueRef::bind(
                            &raw const (*__awaiter_2),
                        ))) {
                            let __await_suspend = {
                                move || unsafe {
                                    {
                                        temporary!(__tmp_9: std_coroutine_handle_Task_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_ = ZeroInitialization::zero_init());
                                        std_suspend_always::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_2 ) ) , std_coroutine_handle_Task_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_9 = std_coroutine_handle_Task_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::from_address ( __frame , ) ) ) ) ) , ) , )
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                        }
                        std_suspend_always::await_resume(LvalueRef::bind(&raw const (*__awaiter_2)))
                    }
                };
                let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { unsafe { { { temporary!(__tmp_11: Vec<libc::c_char> = ZeroInitialization::zero_init());temporary!(__tmp_10: std_suspend_always = ZeroInitialization::zero_init());{ let __awaiter_3: *mut std_suspend_always  = temporary!(__tmp_10 =   { let __object = &raw mut ( * __promise ) ; temporary!(__tmp_11 = {let mut __tmp2 =  (  * a   ).clone() ; __tmp2.pop(); __tmp2.extend_from_slice(::std::slice::from_raw_parts(  c"..." .as_ptr()  , (0..).position(|i| *(c"..." .as_ptr() ).add(i) == 0).unwrap(), )); __tmp2.push(0); __tmp2} ); Task_std_basic_string_char___promise_type::yield_value ( LvalueRef::bind(__object) , ParameterObject::bind(& mut __tmp_11) , ) }   ) ;if !(std_suspend_always::await_ready ( LvalueRef::bind(&raw const ( * __awaiter_3 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_12: std_coroutine_handle_Task_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_ = ZeroInitialization::zero_init());std_suspend_always::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_3 ) ) , std_coroutine_handle_Task_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_12 = std_coroutine_handle_Task_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } std_suspend_always::await_resume ( LvalueRef::bind(&raw const ( * __awaiter_3 ) ) , ) } } ;
{ temporary!(__tmp_13: Vec<libc::c_char> = ZeroInitialization::zero_init());  { let __object = &raw mut ( * __promise ) ; temporary!(__tmp_13 = {let mut __tmp2 =  (  * a   ).clone() ; __tmp2.pop(); __tmp2.extend_from_slice(::std::slice::from_raw_parts(  b  , (0..).position(|i| *(b ).add(i) == 0).unwrap(), )); __tmp2.push(0); __tmp2} ); Task_std_basic_string_char___promise_type::return_value ( LvalueRef::bind(__object) , ParameterObject::bind(& mut __tmp_13) , ) }   } ;
return ::libcc2rs::Flow::Return ( () ) ;
;
} ; ::libcc2rs::Flow::Next } }).await;
                if let Err(__caught) = __result {
                    ::libcc2rs::coroutine::unhandled(&__frame, __caught, || unsafe {
                        Task_std_basic_string_char___promise_type::unhandled_exception(
                            LvalueRef::bind(&raw mut (*__promise)),
                        );
                    })
                    .await;
                }
                {
                    temporary!(__tmp_14: std_suspend_always = ZeroInitialization::zero_init());
                    {
                        let __awaiter_4: *mut std_suspend_always = temporary!(
                            __tmp_14 = Task_std_basic_string_char___promise_type::final_suspend(
                                LvalueRef::bind(&raw mut (*__promise)),
                            )
                        );
                        if !(std_suspend_always::await_ready(LvalueRef::bind(
                            &raw const (*__awaiter_4),
                        ))) {
                            let __await_suspend = {
                                move || unsafe {
                                    {
                                        temporary!(__tmp_15: std_coroutine_handle_Task_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_ = ZeroInitialization::zero_init());
                                        std_suspend_always::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_4 ) ) , std_coroutine_handle_Task_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_15 = std_coroutine_handle_Task_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::from_address ( __frame , ) ) ) ) ) , ) , )
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend).await;
                        }
                        std_suspend_always::await_resume(LvalueRef::bind(&raw const (*__awaiter_4)))
                    }
                };
            }
        }
    });
}
pub unsafe fn named_5(_a0: ParameterObject<Vec<libc::c_char>>, mut _a1: i32) -> Named {
    let _a0 = _a0.as_ptr() as *mut Vec<libc::c_char>;
    let _a0 =
        Box::leak(Box::new(std::mem::replace(&mut (*_a0), vec![0]))) as *mut Vec<libc::c_char>;
    let __promise = {
        let __p: *mut Named_promise_type = Box::leak(Box::new(<Named_promise_type>::zero_init()));
        Named_promise_type::constructor_1(__p, LvalueRef::bind(_a0), _a1);
        __p
    };
    let __frame = ::libcc2rs::coroutine::Handle::create((__promise) as *mut ::libc::c_void);
    let __object = Named_promise_type::get_return_object(LvalueRef::bind(&raw mut (*__promise)));
    ::libcc2rs::coroutine::start(&__frame, {
        async move {
            unsafe {
                let _owned__a0 = ::libcc2rs::coroutine::OnDrop::new({
                    move || unsafe {
                        {
                            let __p = _a0;
                            if !__p.is_null() {
                                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                                ::std::mem::drop(Box::from_raw(__p))
                            }
                        };
                    }
                });
                let _ = &_a1;
                let _owned___promise = ::libcc2rs::coroutine::OnDrop::new({
                    move || unsafe {
                        {
                            let __p = __promise;
                            if !__p.is_null() {
                                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                                ::std::mem::drop(Box::from_raw(__p))
                            }
                        };
                    }
                });
                {
                    temporary!(__tmp_16: std_suspend_never = ZeroInitialization::zero_init());
                    {
                        let __awaiter_5: *mut std_suspend_never = temporary!(
                            __tmp_16 = Named_promise_type::initial_suspend(LvalueRef::bind(
                                &raw mut (*__promise)
                            ),)
                        );
                        if !(std_suspend_never::await_ready(LvalueRef::bind(
                            &raw const (*__awaiter_5),
                        ))) {
                            let __await_suspend = {
                                move || unsafe {
                                    {
                                        temporary!(__tmp_17: std_coroutine_handle_Named_promise_type_ = ZeroInitialization::zero_init());
                                        std_suspend_never::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_5 ) ) , std_coroutine_handle_Named_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_17 = std_coroutine_handle_Named_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , )
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                        }
                        std_suspend_never::await_resume(LvalueRef::bind(&raw const (*__awaiter_5)))
                    }
                };
                let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async {
                    unsafe {
                        {
                            Named_promise_type::return_void(LvalueRef::bind(&raw mut (*__promise)));
                            return ::libcc2rs::Flow::Return(());
                        }
                        Named_promise_type::return_void(LvalueRef::bind(&raw mut (*__promise)));
                        return ::libcc2rs::Flow::Return(());
                        ::libcc2rs::Flow::Next
                    }
                })
                .await;
                if let Err(__caught) = __result {
                    ::libcc2rs::coroutine::unhandled(&__frame, __caught, || unsafe {
                        Named_promise_type::unhandled_exception(LvalueRef::bind(
                            &raw mut (*__promise),
                        ));
                    })
                    .await;
                }
                {
                    temporary!(__tmp_18: std_suspend_always = ZeroInitialization::zero_init());
                    {
                        let __awaiter_6: *mut std_suspend_always = temporary!(
                            __tmp_18 = Named_promise_type::final_suspend(LvalueRef::bind(
                                &raw mut (*__promise)
                            ),)
                        );
                        if !(std_suspend_always::await_ready(LvalueRef::bind(
                            &raw const (*__awaiter_6),
                        ))) {
                            let __await_suspend = {
                                move || unsafe {
                                    {
                                        temporary!(__tmp_19: std_coroutine_handle_Named_promise_type_ = ZeroInitialization::zero_init());
                                        std_suspend_always::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_6 ) ) , std_coroutine_handle_Named_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_19 = std_coroutine_handle_Named_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , )
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend).await;
                        }
                        std_suspend_always::await_resume(LvalueRef::bind(&raw const (*__awaiter_6)))
                    }
                };
            }
        }
    });
    __object
}
pub unsafe fn unnamed_6(mut _a0: f64) -> Named {
    let __promise = {
        let __p: *mut Named_promise_type = Box::leak(Box::new(<Named_promise_type>::zero_init()));
        Named_promise_type::constructor_2(__p);
        __p
    };
    let __frame = ::libcc2rs::coroutine::Handle::create((__promise) as *mut ::libc::c_void);
    let __object = Named_promise_type::get_return_object(LvalueRef::bind(&raw mut (*__promise)));
    ::libcc2rs::coroutine::start(&__frame, {
        async move {
            unsafe {
                let _ = &_a0;
                let _owned___promise = ::libcc2rs::coroutine::OnDrop::new({
                    move || unsafe {
                        {
                            let __p = __promise;
                            if !__p.is_null() {
                                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                                ::std::mem::drop(Box::from_raw(__p))
                            }
                        };
                    }
                });
                {
                    temporary!(__tmp_20: std_suspend_never = ZeroInitialization::zero_init());
                    {
                        let __awaiter_7: *mut std_suspend_never = temporary!(
                            __tmp_20 = Named_promise_type::initial_suspend(LvalueRef::bind(
                                &raw mut (*__promise)
                            ),)
                        );
                        if !(std_suspend_never::await_ready(LvalueRef::bind(
                            &raw const (*__awaiter_7),
                        ))) {
                            let __await_suspend = {
                                move || unsafe {
                                    {
                                        temporary!(__tmp_21: std_coroutine_handle_Named_promise_type_ = ZeroInitialization::zero_init());
                                        std_suspend_never::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_7 ) ) , std_coroutine_handle_Named_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_21 = std_coroutine_handle_Named_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , )
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                        }
                        std_suspend_never::await_resume(LvalueRef::bind(&raw const (*__awaiter_7)))
                    }
                };
                let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async {
                    unsafe {
                        {
                            Named_promise_type::return_void(LvalueRef::bind(&raw mut (*__promise)));
                            return ::libcc2rs::Flow::Return(());
                        }
                        Named_promise_type::return_void(LvalueRef::bind(&raw mut (*__promise)));
                        return ::libcc2rs::Flow::Return(());
                        ::libcc2rs::Flow::Next
                    }
                })
                .await;
                if let Err(__caught) = __result {
                    ::libcc2rs::coroutine::unhandled(&__frame, __caught, || unsafe {
                        Named_promise_type::unhandled_exception(LvalueRef::bind(
                            &raw mut (*__promise),
                        ));
                    })
                    .await;
                }
                {
                    temporary!(__tmp_22: std_suspend_always = ZeroInitialization::zero_init());
                    {
                        let __awaiter_8: *mut std_suspend_always = temporary!(
                            __tmp_22 = Named_promise_type::final_suspend(LvalueRef::bind(
                                &raw mut (*__promise)
                            ),)
                        );
                        if !(std_suspend_always::await_ready(LvalueRef::bind(
                            &raw const (*__awaiter_8),
                        ))) {
                            let __await_suspend = {
                                move || unsafe {
                                    {
                                        temporary!(__tmp_23: std_coroutine_handle_Named_promise_type_ = ZeroInitialization::zero_init());
                                        std_suspend_always::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_8 ) ) , std_coroutine_handle_Named_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_23 = std_coroutine_handle_Named_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , )
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend).await;
                        }
                        std_suspend_always::await_resume(LvalueRef::bind(&raw const (*__awaiter_8)))
                    }
                };
            }
        }
    });
    __object
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Counted_promise_type {
    pub start: i32,
}
impl Counted_promise_type {
    pub unsafe fn constructor_1(
        this: *mut Self,
        start: LvalueRef<Const<i32>>,
        _a1: LvalueRef<f64>,
    ) {
        let start = start.as_ptr() as *const i32;
        let _a1 = _a1.as_ptr() as *mut f64;
        (&raw mut (*this).start).write(*start);
    }
    pub unsafe fn get_return_object(this: LvalueRef<Self>) -> Counted {
        let this = this.as_ptr() as *mut Counted_promise_type;
        return Counted {
            start: (*this).start,
        };
    }
    pub unsafe fn initial_suspend(this: LvalueRef<Self>) -> std_suspend_never {
        let this = this.as_ptr() as *mut Counted_promise_type;
        return <std_suspend_never>::default();
    }
    pub unsafe fn final_suspend(this: LvalueRef<Self>) -> std_suspend_never {
        let this = this.as_ptr() as *mut Counted_promise_type;
        return <std_suspend_never>::default();
    }
    pub unsafe fn return_void(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Counted_promise_type;
    }
    pub unsafe fn unhandled_exception(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Counted_promise_type;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Counted {
    pub start: i32,
}
pub unsafe fn counted_7(mut start: i32, mut _a1: f64) -> Counted {
    let __promise = {
        let __p: *mut Counted_promise_type =
            Box::leak(Box::new(<Counted_promise_type>::zero_init()));
        Counted_promise_type::constructor_1(
            __p,
            LvalueRef::bind(&start),
            LvalueRef::bind(&mut _a1),
        );
        __p
    };
    let __frame = ::libcc2rs::coroutine::Handle::create((__promise) as *mut ::libc::c_void);
    let __object = Counted_promise_type::get_return_object(LvalueRef::bind(&raw mut (*__promise)));
    ::libcc2rs::coroutine::start(&__frame, {
        async move {
            unsafe {
                let _ = &start;
                let _ = &_a1;
                let _owned___promise = ::libcc2rs::coroutine::OnDrop::new({
                    move || unsafe {
                        {
                            let __p = __promise;
                            if !__p.is_null() {
                                ::std::mem::drop(Box::from_raw(__p))
                            }
                        };
                    }
                });
                {
                    temporary!(__tmp_24: std_suspend_never = ZeroInitialization::zero_init());
                    {
                        let __awaiter_9: *mut std_suspend_never = temporary!(
                            __tmp_24 = Counted_promise_type::initial_suspend(LvalueRef::bind(
                                &raw mut (*__promise)
                            ),)
                        );
                        if !(std_suspend_never::await_ready(LvalueRef::bind(
                            &raw const (*__awaiter_9),
                        ))) {
                            let __await_suspend = {
                                move || unsafe {
                                    {
                                        temporary!(__tmp_25: std_coroutine_handle_Counted_promise_type_ = ZeroInitialization::zero_init());
                                        std_suspend_never::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_9 ) ) , std_coroutine_handle_Counted_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_25 = std_coroutine_handle_Counted_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , )
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                        }
                        std_suspend_never::await_resume(LvalueRef::bind(&raw const (*__awaiter_9)))
                    }
                };
                let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async {
                    unsafe {
                        {
                            start.prefix_inc();
                            Counted_promise_type::return_void(LvalueRef::bind(
                                &raw mut (*__promise),
                            ));
                            return ::libcc2rs::Flow::Return(());
                        }
                        Counted_promise_type::return_void(LvalueRef::bind(&raw mut (*__promise)));
                        return ::libcc2rs::Flow::Return(());
                        ::libcc2rs::Flow::Next
                    }
                })
                .await;
                if let Err(__caught) = __result {
                    ::libcc2rs::coroutine::unhandled(&__frame, __caught, || unsafe {
                        Counted_promise_type::unhandled_exception(LvalueRef::bind(
                            &raw mut (*__promise),
                        ));
                    })
                    .await;
                }
                {
                    temporary!(__tmp_26: std_suspend_never = ZeroInitialization::zero_init());
                    {
                        let __awaiter_10: *mut std_suspend_never = temporary!(
                            __tmp_26 = Counted_promise_type::final_suspend(LvalueRef::bind(
                                &raw mut (*__promise)
                            ),)
                        );
                        if !(std_suspend_never::await_ready(LvalueRef::bind(
                            &raw const (*__awaiter_10),
                        ))) {
                            let __await_suspend = {
                                move || unsafe {
                                    {
                                        temporary!(__tmp_27: std_coroutine_handle_Counted_promise_type_ = ZeroInitialization::zero_init());
                                        std_suspend_never::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_10 ) ) , std_coroutine_handle_Counted_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_27 = std_coroutine_handle_Counted_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , )
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend).await;
                        }
                        std_suspend_never::await_resume(LvalueRef::bind(&raw const (*__awaiter_10)))
                    }
                };
            }
        }
    });
    __object
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        counted_7(5, 1_f64).start,
    );
    object!(t, Task_int_, |t| twice_3(t, 4,));
    libc::printf(
        c"%d %zu".as_ptr() as *const libc::c_char,
        (*((std_coroutine_handle_Task_int__promise_type_::promise(LvalueRef::bind(
            &raw const t.handle,
        )))
        .as_ptr() as *mut Task_int__promise_type))
            .value,
        ((*((std_coroutine_handle_Task_int__promise_type_::promise(LvalueRef::bind(
            &raw const t.handle,
        )))
        .as_ptr() as *mut Task_int__promise_type))
            .log)
            .size(),
    );
    libc::printf(
        c" %d\n".as_ptr() as *const libc::c_char,
        Task_int_::get(LvalueRef::bind(&raw mut t)),
    );
    object!(
        j,
        Task_std_basic_string_char__std_char_traits_char___std_allocator_char___,
        |j| {
            temporary!(__tmp_28: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_28 = std::slice::from_raw_parts(
                        c"a".as_ptr(),
                        (0..).take_while(|&i| *(c"a".as_ptr()).add(i) != 0).count() + 1
                    )
                    .to_vec()
                );
                join_4(j, ParameterObject::bind(&mut __tmp_28), c"b".as_ptr())
            }
        }
    );
    libc:: printf ( c"[%s]" .as_ptr() as *const libc::c_char ,   (( * ((std_coroutine_handle_Task_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::promise ( LvalueRef::bind(&raw const j . handle ) , ) ).as_ptr() as *mut Task_std_basic_string_char___promise_type ) ) . value ).as_ptr()   , ) ;
    {
        temporary!(__tmp_29: Vec<libc::c_char> = ZeroInitialization::zero_init());
        libc::printf(
            c" %s".as_ptr() as *const libc::c_char,
            (*temporary!(
                __tmp_29,
                Task_std_basic_string_char__std_char_traits_char___std_allocator_char___::get(
                    LvalueRef::bind(&raw mut j),
                    &raw mut __tmp_29,
                )
            ))
            .as_ptr(),
        )
    };
    {
        temporary!(__tmp_30: Vec<libc::c_char> = ZeroInitialization::zero_init());
        libc:: printf ( c" %s %zu\n" .as_ptr() as *const libc::c_char ,   ( *temporary!(__tmp_30, Task_std_basic_string_char__std_char_traits_char___std_allocator_char___::get ( LvalueRef::bind(&raw mut j ) , &raw mut __tmp_30 , ) )   ).as_ptr()   ,   (( * ((std_coroutine_handle_Task_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::promise ( LvalueRef::bind(&raw const j . handle ) , ) ).as_ptr() as *mut Task_std_basic_string_char___promise_type ) ) . log ).size()   , )
    };
    let mut n: Named = {
        temporary!(__tmp_31: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_31 = std::slice::from_raw_parts(
                    c"n".as_ptr(),
                    (0..).take_while(|&i| *(c"n".as_ptr()).add(i) != 0).count() + 1
                )
                .to_vec()
            );
            named_5(ParameterObject::bind(&mut __tmp_31), 3)
        }
    };
    let mut u: Named = unnamed_6(1_f64);
    libc::printf(
        c"%s %s\n".as_ptr() as *const libc::c_char,
        ((*((std_coroutine_handle_Named_promise_type_::promise(LvalueRef::bind(
            &raw const n.handle,
        )))
        .as_ptr() as *mut Named_promise_type))
            .name)
            .as_ptr(),
        ((*((std_coroutine_handle_Named_promise_type_::promise(LvalueRef::bind(
            &raw const u.handle,
        )))
        .as_ptr() as *mut Named_promise_type))
            .name)
            .as_ptr(),
    );
    std_coroutine_handle_Named_promise_type_::destroy(LvalueRef::bind(&raw const n.handle));
    std_coroutine_handle_Named_promise_type_::destroy(LvalueRef::bind(&raw const u.handle));
    0
}
pub unsafe fn current_new_handler_8() -> LvalueRef<Option<unsafe fn()>> {
    return LvalueRef::bind(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut handler_9)));
}
pub unsafe fn get_new_handler_10() -> Option<unsafe fn()> {
    let _noexcept = ::libcc2rs::NoExcept::new();
    return *((current_new_handler_8()).as_ptr() as *mut Option<unsafe fn()>);
}
static mut handler_9: std::cell::LazyCell<Option<unsafe fn()>> =
    std::cell::LazyCell::new(|| unsafe { None });
pub unsafe fn throwing_allocator_allocate_11(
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
        throwing___throw_bad_alloc_12();
    }
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn throwing___throw_bad_alloc_12() {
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
pub unsafe fn throwing_operator_New_13(mut size: usize) -> *mut ::libc::c_void {
    'loop_: while true {
        let mut p: *mut ::libc::c_void = if ((size) >> (47)) == (0_usize) {
            c_malloc(if (size) != (0_usize) { size } else { 1_usize })
        } else {
            std::ptr::null_mut()
        };
        if !((p).is_null()) {
            return p;
        }
        let mut handler: Option<unsafe fn()> = get_new_handler_10();
        if (handler).is_none() {
            throwing___throw_bad_alloc_12();
        }
        (handler).unwrap()();
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn allocator_operator_EqualEqual_14(
    _a0: LvalueRef<Const<CxxAllocator<i32>>>,
    _a1: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<i32>;
    return true;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const __cpp2rust_noop_promise_0);
}
