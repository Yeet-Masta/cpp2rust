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
pub struct std_coroutine_handle_Gen_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_
{
    address_: *mut ::libc::c_void,
}
impl std_coroutine_handle_Gen_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn from_promise ( promise: LvalueRef<Gen_std_basic_string_char___promise_type >, ) -> std_coroutine_handle_Gen_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_ { let promise =  promise.as_ptr() as *mut Gen_std_basic_string_char___promise_type  ; return std_coroutine_handle_Gen_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::from_address ( <*mut ::libc::c_void as libcc2rs::coroutine::Handle>::from_promise(   (promise ) as *mut ::libc::c_void    ) , ) ;
} pub unsafe fn from_address ( mut address : *mut ::libc::c_void , ) -> std_coroutine_handle_Gen_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_ { let mut result : std_coroutine_handle_Gen_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_ = <std_coroutine_handle_Gen_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_ >::default() ;
;
;
result . address_ = address ;
return result ;
} pub unsafe fn to_std_coroutine_handle_void_ ( this: LvalueRef<Const<Self>> , ) -> std_coroutine_handle_void_ { let this =  this.as_ptr() as *const std_coroutine_handle_Gen_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_  ; return std_coroutine_handle_void_::from_address ( ( * this ) . address_ , ) ;
} pub unsafe fn to_bool ( this: LvalueRef<Const<Self>> , ) -> bool { let this =  this.as_ptr() as *const std_coroutine_handle_Gen_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_  ; return ! ( ( ( * this ) . address_ ).is_null() ) ;
} pub unsafe fn done ( this: LvalueRef<Const<Self>> , ) -> bool { let this =  this.as_ptr() as *const std_coroutine_handle_Gen_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_  ; return libcc2rs::coroutine::done( ( * this ) . address_  ) ;
} pub unsafe fn resume ( this: LvalueRef<Const<Self>> , ) { let this =  this.as_ptr() as *const std_coroutine_handle_Gen_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_  ; libcc2rs::coroutine::resume( ( * this ) . address_  ) ;
} pub unsafe fn destroy ( this: LvalueRef<Const<Self>> , ) { let this =  this.as_ptr() as *const std_coroutine_handle_Gen_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_  ; libcc2rs::coroutine::destroy( ( * this ) . address_  ) ;
} pub unsafe fn promise ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Gen_std_basic_string_char___promise_type > { let this =  this.as_ptr() as *const std_coroutine_handle_Gen_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_  ; return LvalueRef ::bind ( & mut ( * ( ( libcc2rs::coroutine::promise( ( * this ) . address_  ) ) as *mut Gen_std_basic_string_char___promise_type ) ) ) ;
} }
impl Default for std_coroutine_handle_Gen_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_ { fn default() -> Self { unsafe { std_coroutine_handle_Gen_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_ { address_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_coroutine_handle_Task_promise_type_ {
    address_: *mut ::libc::c_void,
}
impl std_coroutine_handle_Task_promise_type_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn from_promise(
        promise: LvalueRef<Task_promise_type>,
    ) -> std_coroutine_handle_Task_promise_type_ {
        let promise = promise.as_ptr() as *mut Task_promise_type;
        return std_coroutine_handle_Task_promise_type_::from_address(
            <*mut ::libc::c_void as libcc2rs::coroutine::Handle>::from_promise(
                (promise) as *mut ::libc::c_void,
            ),
        );
    }
    pub unsafe fn from_address(
        mut address: *mut ::libc::c_void,
    ) -> std_coroutine_handle_Task_promise_type_ {
        let mut result: std_coroutine_handle_Task_promise_type_ =
            <std_coroutine_handle_Task_promise_type_>::default();
        result.address_ = address;
        return result;
    }
    pub unsafe fn to_std_coroutine_handle_void_(
        this: LvalueRef<Const<Self>>,
    ) -> std_coroutine_handle_void_ {
        let this = this.as_ptr() as *const std_coroutine_handle_Task_promise_type_;
        return std_coroutine_handle_void_::from_address((*this).address_);
    }
    pub unsafe fn resume(this: LvalueRef<Const<Self>>) {
        let this = this.as_ptr() as *const std_coroutine_handle_Task_promise_type_;
        libcc2rs::coroutine::resume((*this).address_);
    }
    pub unsafe fn destroy(this: LvalueRef<Const<Self>>) {
        let this = this.as_ptr() as *const std_coroutine_handle_Task_promise_type_;
        libcc2rs::coroutine::destroy((*this).address_);
    }
    pub unsafe fn promise(this: LvalueRef<Const<Self>>) -> LvalueRef<Task_promise_type> {
        let this = this.as_ptr() as *const std_coroutine_handle_Task_promise_type_;
        return LvalueRef::bind(
            &mut (*((libcc2rs::coroutine::promise((*this).address_)) as *mut Task_promise_type)),
        );
    }
}
impl Default for std_coroutine_handle_Task_promise_type_ {
    fn default() -> Self {
        unsafe {
            std_coroutine_handle_Task_promise_type_ {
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
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Gen_std_basic_string_char___promise_type {
    pub v: Vec<libc::c_char>,
    pub e: ExceptionPtr,
}
impl Gen_std_basic_string_char___promise_type {
    pub unsafe fn get_return_object(
        this: LvalueRef<Self>,
        __return: *mut Gen_std_basic_string_char__std_char_traits_char___std_allocator_char___,
    ) {
        let this = this.as_ptr() as *mut Gen_std_basic_string_char___promise_type;
        Gen_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1(__return, std_coroutine_handle_Gen_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::from_promise ( LvalueRef ::bind ( & mut ( * this ) ) , ) ) ;
        return;
    }
    pub unsafe fn initial_suspend(this: LvalueRef<Self>) -> std_suspend_always {
        let this = this.as_ptr() as *mut Gen_std_basic_string_char___promise_type;
        return <std_suspend_always>::default();
    }
    pub unsafe fn final_suspend(this: LvalueRef<Self>) -> std_suspend_always {
        let this = this.as_ptr() as *mut Gen_std_basic_string_char___promise_type;
        return <std_suspend_always>::default();
    }
    pub unsafe fn return_void(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Gen_std_basic_string_char___promise_type;
    }
    pub unsafe fn unhandled_exception(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Gen_std_basic_string_char___promise_type;
        {
            temporary!(__tmp_0: ExceptionPtr = ZeroInitialization::zero_init());
            {
                (*this).e =
                    ::std::mem::take(&mut (*(temporary!(__tmp_0 = libcc2rs::current_exception()))));
            }
        };
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: RvalueRef<Gen_std_basic_string_char___promise_type>,
    ) {
        let _a0 = _a0.as_ptr() as *mut Gen_std_basic_string_char___promise_type;
        (&raw mut (*this).v).write(std::mem::replace(&mut (*_a0).v, vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).v));
            }
        });
        (&raw mut (*this).e).write(::std::mem::take(&mut (*_a0).e));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).e));
            }
        });
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).v).write(vec![0]);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).v));
            }
        });
        (&raw mut (*this).e).write(ExceptionPtr::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).e));
            }
        });
    }
    pub unsafe fn yield_value_4_class_std_basic_string_char_(
        this: LvalueRef<Self>,
        u: RvalueRef<Vec<libc::c_char>>,
    ) -> std_suspend_always {
        let this = this.as_ptr() as *mut Gen_std_basic_string_char___promise_type;
        let u = u.as_ptr() as *mut Vec<libc::c_char>;
        {
            (*this).v = std::mem::replace(&mut (*u), vec![0]);
        };
        return <std_suspend_always>::default();
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct Gen_std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub h : std_coroutine_handle_Gen_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_ , }
impl Gen_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut h: std_coroutine_handle_Gen_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_,
    ) {
        (&raw mut (*this).h).write(h);
    }
    pub unsafe fn next(this: LvalueRef<Self>) -> bool {
        let this = this.as_ptr()
            as *mut Gen_std_basic_string_char__std_char_traits_char___std_allocator_char___;
        std_coroutine_handle_Gen_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::resume ( LvalueRef::bind(&raw const ( * this ) . h ) , ) ;
        if !(( * ((std_coroutine_handle_Gen_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::promise ( LvalueRef::bind(&raw const ( * this ) . h ) , ) ).as_ptr() as *mut Gen_std_basic_string_char___promise_type ) ) . e ).is_null() { libcc2rs::rethrow_exception( ( * ((std_coroutine_handle_Gen_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::promise ( LvalueRef::bind(&raw const ( * this ) . h ) , ) ).as_ptr() as *mut Gen_std_basic_string_char___promise_type ) ) . e .clone()  ) ;
}
        return ! ( std_coroutine_handle_Gen_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::done ( LvalueRef::bind(&raw const ( * this ) . h ) , ) ) ;
    }
    pub unsafe fn get(this: LvalueRef<Self>) -> LvalueRef<Vec<libc::c_char>> {
        let this = this.as_ptr()
            as *mut Gen_std_basic_string_char__std_char_traits_char___std_allocator_char___;
        return LvalueRef ::bind ( & mut ( * ((std_coroutine_handle_Gen_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::promise ( LvalueRef::bind(&raw const ( * this ) . h ) , ) ).as_ptr() as *mut Gen_std_basic_string_char___promise_type ) ) . v ) ;
    }
}
impl Destructible for Gen_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr()
            as *mut Gen_std_basic_string_char__std_char_traits_char___std_allocator_char___;
        if std_coroutine_handle_Gen_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::to_bool ( LvalueRef::bind(&raw const ( * this ) . h ) , ) { std_coroutine_handle_Gen_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::destroy ( LvalueRef::bind(&raw const ( * this ) . h ) , ) ;
}
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Tr {
    pub n: Vec<libc::c_char>,
}
impl Tr {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).n).write(vec![0]);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).n));
            }
        });
    }
}
impl Destructible for Tr {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut Tr;
        libc::printf(
            c"~%s ".as_ptr() as *const libc::c_char,
            ((*this).n).as_ptr(),
        );
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).n));
    }
}
pub unsafe fn words_3(
    __return: *mut Gen_std_basic_string_char__std_char_traits_char___std_allocator_char___,
    v: ParameterObject<CxxVector<Vec<libc::c_char>>>,
    p: ParameterObject<Tr>,
) {
    let v = v.as_ptr() as *mut CxxVector<Vec<libc::c_char>>;
    let p = p.as_ptr() as *mut Tr;
    let v = {
        let __p: *mut CxxVector<Vec<libc::c_char>> =
            Box::leak(Box::new(<CxxVector<Vec<libc::c_char>>>::zero_init()));
        Constructor::construct(__p, ((v).bind_rvalue(),));
        __p
    };
    let p = Box::leak(Box::new((*p).clone())) as *mut Tr;
    let __promise = {
        let __p: *mut Gen_std_basic_string_char___promise_type = Box::leak(Box::new(
            <Gen_std_basic_string_char___promise_type>::zero_init(),
        ));
        Gen_std_basic_string_char___promise_type::constructor_1(__p);
        __p
    };
    let __frame = ::libcc2rs::coroutine::Handle::create((__promise) as *mut ::libc::c_void);
    Gen_std_basic_string_char___promise_type::get_return_object(
        LvalueRef::bind(&raw mut (*__promise)),
        __return,
    );
    ::libcc2rs::coroutine::start(&__frame, {
        async move {
            unsafe {
                let _owned_p = ::libcc2rs::coroutine::OnDrop::new({
                    move || unsafe {
                        {
                            let __p = p;
                            if !__p.is_null() {
                                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                                ::std::mem::drop(Box::from_raw(__p))
                            }
                        };
                    }
                });
                let _owned_v = ::libcc2rs::coroutine::OnDrop::new({
                    move || unsafe {
                        {
                            let __p = v;
                            if !__p.is_null() {
                                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                                ::std::mem::drop(Box::from_raw(__p))
                            }
                        };
                    }
                });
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
                    temporary!(__tmp_1: std_suspend_always = ZeroInitialization::zero_init());
                    {
                        let __awaiter_0: *mut std_suspend_always = temporary!(
                            __tmp_1 = Gen_std_basic_string_char___promise_type::initial_suspend(
                                LvalueRef::bind(&raw mut (*__promise)),
                            )
                        );
                        if !(std_suspend_always::await_ready(LvalueRef::bind(
                            &raw const (*__awaiter_0),
                        ))) {
                            let __await_suspend = {
                                move || unsafe {
                                    {
                                        temporary!(__tmp_2: std_coroutine_handle_Gen_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_ = ZeroInitialization::zero_init());
                                        std_suspend_always::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_0 ) ) , std_coroutine_handle_Gen_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_2 = std_coroutine_handle_Gen_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::from_address ( __frame , ) ) ) ) ) , ) , )
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                        }
                        std_suspend_always::await_resume(LvalueRef::bind(&raw const (*__awaiter_0)))
                    }
                };
                let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { unsafe { { let mut l : Tr = Tr { n : std::slice::from_raw_parts( c"local" .as_ptr()  , (0..).take_while(|&i| *(c"local" .as_ptr() ).add(i) != 0).count() + 1).to_vec() , } ;
;
let _dtor_l = DestroyGuard::new(&raw mut l) ;
;
{ ;
let mut __begin1 : RandomAccessIterator<Vec<libc::c_char>> = (  * v   ).begin() ;
;
;
let mut __end1 : RandomAccessIterator<Vec<libc::c_char>> = (  * v   ).end() ;
;
;
'loop_: for _ in Iterator::new( (& mut __begin1 ).bind_lvalue() , (& mut __end1 ).bind_lvalue_const() ) { let s : *mut Vec<libc::c_char> = & mut ( * ((Indirection::indirection((& mut __begin1 ).bind_lvalue_const())).as_ptr() as *mut Vec<libc::c_char> ) ) ;
;
;
let mut in_ : Tr = Tr { n : (  * s   ).clone() , } ;
;
let _dtor_in_ = DestroyGuard::new(&raw mut in_) ;
;
{ temporary!(__tmp_4: Vec<libc::c_char> = ZeroInitialization::zero_init());temporary!(__tmp_3: std_suspend_always = ZeroInitialization::zero_init());{ let __awaiter_1: *mut std_suspend_always  = temporary!(__tmp_3 =   { let __object = &raw mut ( * __promise ) ; temporary!(__tmp_4 = {let mut __tmp2 =  (  * s   ).clone() ; __tmp2.pop(); __tmp2.extend_from_slice(::std::slice::from_raw_parts(  c"!" .as_ptr()  , (0..).position(|i| *(c"!" .as_ptr() ).add(i) == 0).unwrap(), )); __tmp2.push(0); __tmp2} ); Gen_std_basic_string_char___promise_type::yield_value_4_class_std_basic_string_char_ ( LvalueRef::bind(__object) , RvalueRef ::bind ( & mut __tmp_4 ) , ) }   ) ;if !(std_suspend_always::await_ready ( LvalueRef::bind(&raw const ( * __awaiter_1 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_5: std_coroutine_handle_Gen_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_ = ZeroInitialization::zero_init());std_suspend_always::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_1 ) ) , std_coroutine_handle_Gen_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_5 = std_coroutine_handle_Gen_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } std_suspend_always::await_resume ( LvalueRef::bind(&raw const ( * __awaiter_1 ) ) , ) } } ;
} } ::libcc2rs::throw_unsafe( Box::leak(Box::new(5 )) as *mut i32   , "int", [("i", |__p| Box::new(__p)), ]) ;
} Gen_std_basic_string_char___promise_type::return_void ( LvalueRef::bind(&raw mut ( * __promise ) ) , ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
; ::libcc2rs::Flow::Next } }).await;
                if let Err(__caught) = __result {
                    ::libcc2rs::coroutine::unhandled(&__frame, __caught, || unsafe {
                        Gen_std_basic_string_char___promise_type::unhandled_exception(
                            LvalueRef::bind(&raw mut (*__promise)),
                        );
                    })
                    .await;
                }
                {
                    temporary!(__tmp_6: std_suspend_always = ZeroInitialization::zero_init());
                    {
                        let __awaiter_2: *mut std_suspend_always = temporary!(
                            __tmp_6 = Gen_std_basic_string_char___promise_type::final_suspend(
                                LvalueRef::bind(&raw mut (*__promise)),
                            )
                        );
                        if !(std_suspend_always::await_ready(LvalueRef::bind(
                            &raw const (*__awaiter_2),
                        ))) {
                            let __await_suspend = {
                                move || unsafe {
                                    {
                                        temporary!(__tmp_7: std_coroutine_handle_Gen_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_ = ZeroInitialization::zero_init());
                                        std_suspend_always::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_2 ) ) , std_coroutine_handle_Gen_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_7 = std_coroutine_handle_Gen_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::from_address ( __frame , ) ) ) ) ) , ) , )
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend).await;
                        }
                        std_suspend_always::await_resume(LvalueRef::bind(&raw const (*__awaiter_2)))
                    }
                };
            }
        }
    });
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Task_promise_type_Fin {
    __empty: EmptyObject,
}
impl Task_promise_type_Fin {
    pub unsafe fn await_ready(this: LvalueRef<Self>) -> bool {
        let this = this.as_ptr() as *mut Task_promise_type_Fin;
        return false;
    }
    pub unsafe fn await_suspend(
        this: LvalueRef<Self>,
        mut h: std_coroutine_handle_Task_promise_type_,
    ) -> std_coroutine_handle_void_ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut Task_promise_type_Fin;
        return {
            temporary!(__tmp_8: std_coroutine_handle_std_noop_coroutine_promise_ = ZeroInitialization::zero_init());
            if std_coroutine_handle_void_::to_bool(LvalueRef::bind(
                &raw const (*((std_coroutine_handle_Task_promise_type_::promise(LvalueRef::bind(
                    &raw const h,
                )))
                .as_ptr() as *mut Task_promise_type))
                    .cont,
            )) {
                (*((std_coroutine_handle_Task_promise_type_::promise(LvalueRef::bind(&raw const h)))
                    .as_ptr() as *mut Task_promise_type))
                    .cont
            } else {
                std_coroutine_handle_std_noop_coroutine_promise_::to_std_coroutine_handle_void_(
                    LvalueRef::bind(&(*(temporary!(__tmp_8 = noop_coroutine_1())))),
                )
            }
        };
    }
    pub unsafe fn await_resume(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Task_promise_type_Fin;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Task_promise_type {
    pub r: i32,
    pub cont: std_coroutine_handle_void_,
}
impl Task_promise_type {
    pub unsafe fn get_return_object(this: LvalueRef<Self>) -> Task {
        let this = this.as_ptr() as *mut Task_promise_type;
        return Task {
            h: std_coroutine_handle_Task_promise_type_::from_promise(LvalueRef::bind(&mut (*this))),
        };
    }
    pub unsafe fn initial_suspend(this: LvalueRef<Self>) -> std_suspend_always {
        let this = this.as_ptr() as *mut Task_promise_type;
        return <std_suspend_always>::default();
    }
    pub unsafe fn final_suspend(this: LvalueRef<Self>) -> Task_promise_type_Fin {
        let this = this.as_ptr() as *mut Task_promise_type;
        return <Task_promise_type_Fin>::default();
    }
    pub unsafe fn return_value(this: LvalueRef<Self>, mut x: i32) {
        let this = this.as_ptr() as *mut Task_promise_type;
        (*this).r = x;
    }
    pub unsafe fn unhandled_exception(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Task_promise_type;
        libcc2rs::terminate();
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Task_promise_type {
    fn default() -> Self {
        unsafe {
            Task_promise_type {
                r: 0,
                cont: <std_coroutine_handle_void_>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Task {
    pub h: std_coroutine_handle_Task_promise_type_,
}
impl Task {
    pub unsafe fn await_ready(this: LvalueRef<Self>) -> bool {
        let this = this.as_ptr() as *mut Task;
        return false;
    }
    pub unsafe fn await_suspend(
        this: LvalueRef<Self>,
        mut c: std_coroutine_handle_void_,
    ) -> std_coroutine_handle_void_ {
        let this = this.as_ptr() as *mut Task;
        ( * ((std_coroutine_handle_Task_promise_type_::promise ( LvalueRef::bind(&raw const ( * this ) . h ) , ) ).as_ptr() as *mut Task_promise_type ) ) . cont = c ;
        return std_coroutine_handle_Task_promise_type_::to_std_coroutine_handle_void_(
            LvalueRef::bind(&raw const (*this).h),
        );
    }
    pub unsafe fn await_resume(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut Task;
        let mut r: i32 = (*((std_coroutine_handle_Task_promise_type_::promise(LvalueRef::bind(
            &raw const (*this).h,
        )))
        .as_ptr() as *mut Task_promise_type))
            .r;
        std_coroutine_handle_Task_promise_type_::destroy(LvalueRef::bind(&raw const (*this).h));
        return r;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Task {
    fn default() -> Self {
        unsafe {
            Task {
                h: <std_coroutine_handle_Task_promise_type_>::default(),
            }
        }
    }
}
pub unsafe fn leaf_4(mut x: i32) -> Task {
    let __promise = Box::leak(Box::new(Task_promise_type {
        r: x,
        cont: <std_coroutine_handle_void_>::default(),
    })) as *mut Task_promise_type;
    let __frame = ::libcc2rs::coroutine::Handle::create((__promise) as *mut ::libc::c_void);
    let __object = Task_promise_type::get_return_object(LvalueRef::bind(&raw mut (*__promise)));
    ::libcc2rs::coroutine::start(&__frame, {
        async move {
            unsafe {
                let _ = &x;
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
                    temporary!(__tmp_9: std_suspend_always = ZeroInitialization::zero_init());
                    {
                        let __awaiter_3: *mut std_suspend_always = temporary!(
                            __tmp_9 = Task_promise_type::initial_suspend(LvalueRef::bind(
                                &raw mut (*__promise)
                            ),)
                        );
                        if !(std_suspend_always::await_ready(LvalueRef::bind(
                            &raw const (*__awaiter_3),
                        ))) {
                            let __await_suspend = {
                                move || unsafe {
                                    {
                                        temporary!(__tmp_10: std_coroutine_handle_Task_promise_type_ = ZeroInitialization::zero_init());
                                        std_suspend_always::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_3 ) ) , std_coroutine_handle_Task_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_10 = std_coroutine_handle_Task_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , )
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                        }
                        std_suspend_always::await_resume(LvalueRef::bind(&raw const (*__awaiter_3)))
                    }
                };
                let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async {
                    unsafe {
                        {
                            Task_promise_type::return_value(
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
                        Task_promise_type::unhandled_exception(LvalueRef::bind(
                            &raw mut (*__promise),
                        ));
                    })
                    .await;
                }
                {
                    temporary!(__tmp_11: Task_promise_type_Fin = ZeroInitialization::zero_init());
                    {
                        let __awaiter_4: *mut Task_promise_type_Fin = temporary!(
                            __tmp_11 = Task_promise_type::final_suspend(LvalueRef::bind(
                                &raw mut (*__promise)
                            ),)
                        );
                        if !(Task_promise_type_Fin::await_ready(LvalueRef::bind(
                            &raw mut (*__awaiter_4),
                        ))) {
                            let __await_suspend = {
                                move || unsafe {
                                    ::libcc2rs::coroutine::Resumption::Transfer({
                                        temporary!(__tmp_12: std_coroutine_handle_void_ = ZeroInitialization::zero_init());
                                        std_coroutine_handle_void_::address ( LvalueRef::bind(& ( * (temporary!(__tmp_12 = Task_promise_type_Fin::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_4 ) ) , std_coroutine_handle_Task_promise_type_::from_address ( __frame , ) , ) ) ) ) ) , )
                                    })
                                }
                            };
                            ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend).await;
                        }
                        Task_promise_type_Fin::await_resume(LvalueRef::bind(
                            &raw mut (*__awaiter_4),
                        ))
                    }
                };
            }
        }
    });
    __object
}
pub unsafe fn mid_5(mut n: i32) -> Task {
    let __promise = Box::leak(Box::new(Task_promise_type {
        r: n,
        cont: <std_coroutine_handle_void_>::default(),
    })) as *mut Task_promise_type;
    let __frame = ::libcc2rs::coroutine::Handle::create((__promise) as *mut ::libc::c_void);
    let __object = Task_promise_type::get_return_object(LvalueRef::bind(&raw mut (*__promise)));
    ::libcc2rs::coroutine::start(&__frame, {
        async move {
            unsafe {
                let _ = &n;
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
                    temporary!(__tmp_13: std_suspend_always = ZeroInitialization::zero_init());
                    {
                        let __awaiter_5: *mut std_suspend_always = temporary!(
                            __tmp_13 = Task_promise_type::initial_suspend(LvalueRef::bind(
                                &raw mut (*__promise)
                            ),)
                        );
                        if !(std_suspend_always::await_ready(LvalueRef::bind(
                            &raw const (*__awaiter_5),
                        ))) {
                            let __await_suspend = {
                                move || unsafe {
                                    {
                                        temporary!(__tmp_14: std_coroutine_handle_Task_promise_type_ = ZeroInitialization::zero_init());
                                        std_suspend_always::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_5 ) ) , std_coroutine_handle_Task_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_14 = std_coroutine_handle_Task_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , )
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                        }
                        std_suspend_always::await_resume(LvalueRef::bind(&raw const (*__awaiter_5)))
                    }
                };
                let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { unsafe { { let mut s : i32 = 0 ;
;
;
{ let mut i : i32 = 0 ;
;
;
'loop_: while   ( i ) < ( n )   { 'for_body: { { temporary!(__tmp_15: Task = ZeroInitialization::zero_init());s += { let __awaiter_6: *mut Task  = temporary!(__tmp_15 = leaf_4 ( i , ) ) ;if !(Task::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_6 ) ) , ) ){ let __await_suspend = {  move || unsafe { ::libcc2rs::coroutine::Resumption::Transfer({ temporary!(__tmp_17: std_coroutine_handle_Task_promise_type_ = ZeroInitialization::zero_init());temporary!(__tmp_16: std_coroutine_handle_void_ = ZeroInitialization::zero_init());std_coroutine_handle_void_::address ( LvalueRef::bind(& ( * (temporary!(__tmp_16 = Task::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_6 ) ) , std_coroutine_handle_Task_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_17 = std_coroutine_handle_Task_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) ) ) ) ) , ) } ) } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Task::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_6 ) ) , ) } } ;
} i .prefix_inc() ;
} } Task_promise_type::return_value ( LvalueRef::bind(&raw mut ( * __promise ) ) , s , ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
} ; ::libcc2rs::Flow::Next } }).await;
                if let Err(__caught) = __result {
                    ::libcc2rs::coroutine::unhandled(&__frame, __caught, || unsafe {
                        Task_promise_type::unhandled_exception(LvalueRef::bind(
                            &raw mut (*__promise),
                        ));
                    })
                    .await;
                }
                {
                    temporary!(__tmp_18: Task_promise_type_Fin = ZeroInitialization::zero_init());
                    {
                        let __awaiter_7: *mut Task_promise_type_Fin = temporary!(
                            __tmp_18 = Task_promise_type::final_suspend(LvalueRef::bind(
                                &raw mut (*__promise)
                            ),)
                        );
                        if !(Task_promise_type_Fin::await_ready(LvalueRef::bind(
                            &raw mut (*__awaiter_7),
                        ))) {
                            let __await_suspend = {
                                move || unsafe {
                                    ::libcc2rs::coroutine::Resumption::Transfer({
                                        temporary!(__tmp_19: std_coroutine_handle_void_ = ZeroInitialization::zero_init());
                                        std_coroutine_handle_void_::address ( LvalueRef::bind(& ( * (temporary!(__tmp_19 = Task_promise_type_Fin::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_7 ) ) , std_coroutine_handle_Task_promise_type_::from_address ( __frame , ) , ) ) ) ) ) , )
                                    })
                                }
                            };
                            ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend).await;
                        }
                        Task_promise_type_Fin::await_resume(LvalueRef::bind(
                            &raw mut (*__awaiter_7),
                        ))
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
pub struct Obj {
    pub k: i32,
}
impl Obj {
    pub unsafe fn m(this: LvalueRef<Self>, mut a: i32) -> Task {
        let this = this.as_ptr() as *mut Obj;
        let __promise = Box::leak(Box::<Task_promise_type>::new(<Task_promise_type>::default()))
            as *mut Task_promise_type;
        let __frame = ::libcc2rs::coroutine::Handle::create((__promise) as *mut ::libc::c_void);
        let __object = Task_promise_type::get_return_object(LvalueRef::bind(&raw mut (*__promise)));
        ::libcc2rs::coroutine::start(&__frame, {
            async move {
                unsafe {
                    let _ = &a;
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
                        temporary!(__tmp_20: std_suspend_always = ZeroInitialization::zero_init());
                        {
                            let __awaiter_8: *mut std_suspend_always = temporary!(
                                __tmp_20 = Task_promise_type::initial_suspend(LvalueRef::bind(
                                    &raw mut (*__promise)
                                ),)
                            );
                            if !(std_suspend_always::await_ready(LvalueRef::bind(
                                &raw const (*__awaiter_8),
                            ))) {
                                let __await_suspend = {
                                    move || unsafe {
                                        {
                                            temporary!(__tmp_21: std_coroutine_handle_Task_promise_type_ = ZeroInitialization::zero_init());
                                            std_suspend_always::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_8 ) ) , std_coroutine_handle_Task_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_21 = std_coroutine_handle_Task_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , )
                                        };
                                        ::libcc2rs::coroutine::Resumption::Suspend
                                    }
                                };
                                ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                            }
                            std_suspend_always::await_resume(LvalueRef::bind(
                                &raw const (*__awaiter_8),
                            ))
                        }
                    };
                    let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { unsafe { { let mut lam : FnPtr<fn(i32 ,) -> Task > = lambda! ( { let this_ : *mut Obj = this ;
} , | mut b : i32 , | -> Task { let __promise =  Box::leak(Box::new(Task_promise_type { r : b , cont : <std_coroutine_handle_void_ >::default() , } )) as *mut Task_promise_type   ; let __frame = ::libcc2rs::coroutine::Handle::create(  ( __promise ) as *mut ::libc::c_void   ); let __object = Task_promise_type::get_return_object ( LvalueRef::bind(&raw mut ( * __promise ) ) , ) ; ::libcc2rs::coroutine::start(&__frame, {  async move { unsafe { let _ = &b;let _owned___promise = ::libcc2rs::coroutine::OnDrop::new({  move || unsafe { { let __p = __promise ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ; } }); { temporary!(__tmp_22: std_suspend_always = ZeroInitialization::zero_init());{ let __awaiter_9: *mut std_suspend_always  = temporary!(__tmp_22 = Task_promise_type::initial_suspend ( LvalueRef::bind(&raw mut ( * __promise ) ) , ) ) ;if !(std_suspend_always::await_ready ( LvalueRef::bind(&raw const ( * __awaiter_9 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_23: std_coroutine_handle_Task_promise_type_ = ZeroInitialization::zero_init());std_suspend_always::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_9 ) ) , std_coroutine_handle_Task_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_23 = std_coroutine_handle_Task_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } std_suspend_always::await_resume ( LvalueRef::bind(&raw const ( * __awaiter_9 ) ) , ) } } ;
;
let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { unsafe { { Task_promise_type::return_value ( LvalueRef::bind(&raw mut ( * __promise ) ) ,   ( b ) + ( ( * this_ ) . k )   , ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
} ; ::libcc2rs::Flow::Next } }).await; if let Err(__caught) = __result { ::libcc2rs::coroutine::unhandled(&__frame, __caught, || unsafe { Task_promise_type::unhandled_exception ( LvalueRef::bind(&raw mut ( * __promise ) ) , ) ;
; }).await; } { temporary!(__tmp_24: Task_promise_type_Fin = ZeroInitialization::zero_init());{ let __awaiter_10: *mut Task_promise_type_Fin  = temporary!(__tmp_24 = Task_promise_type::final_suspend ( LvalueRef::bind(&raw mut ( * __promise ) ) , ) ) ;if !(Task_promise_type_Fin::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_10 ) ) , ) ){ let __await_suspend = {  move || unsafe { ::libcc2rs::coroutine::Resumption::Transfer({ temporary!(__tmp_25: std_coroutine_handle_void_ = ZeroInitialization::zero_init());std_coroutine_handle_void_::address ( LvalueRef::bind(& ( * (temporary!(__tmp_25 = Task_promise_type_Fin::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_10 ) ) , std_coroutine_handle_Task_promise_type_::from_address ( __frame , ) , ) ) ) ) ) , ) } ) } }; ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend).await; } Task_promise_type_Fin::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_10 ) ) , ) } } ;
;
 } } }); __object } ) ;
;
;
{ temporary!(__tmp_26: Task = ZeroInitialization::zero_init());Task_promise_type::return_value ( LvalueRef::bind(&raw mut ( * __promise ) ) ,   ( { let __awaiter_11: *mut Task  = temporary!(__tmp_26 = lam .call ( a , ) ) ;if !(Task::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_11 ) ) , ) ){ let __await_suspend = {  move || unsafe { ::libcc2rs::coroutine::Resumption::Transfer({ temporary!(__tmp_28: std_coroutine_handle_Task_promise_type_ = ZeroInitialization::zero_init());temporary!(__tmp_27: std_coroutine_handle_void_ = ZeroInitialization::zero_init());std_coroutine_handle_void_::address ( LvalueRef::bind(& ( * (temporary!(__tmp_27 = Task::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_11 ) ) , std_coroutine_handle_Task_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_28 = std_coroutine_handle_Task_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) ) ) ) ) , ) } ) } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Task::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_11 ) ) , ) } ) + ( ( * this ) . k )   , ) } ;
return ::libcc2rs::Flow::Return ( () ) ;
;
} ; ::libcc2rs::Flow::Next } }).await;
                    if let Err(__caught) = __result {
                        ::libcc2rs::coroutine::unhandled(&__frame, __caught, || unsafe {
                            Task_promise_type::unhandled_exception(LvalueRef::bind(
                                &raw mut (*__promise),
                            ));
                        })
                        .await;
                    }
                    {
                        temporary!(__tmp_29: Task_promise_type_Fin = ZeroInitialization::zero_init());
                        {
                            let __awaiter_12: *mut Task_promise_type_Fin = temporary!(
                                __tmp_29 = Task_promise_type::final_suspend(LvalueRef::bind(
                                    &raw mut (*__promise)
                                ),)
                            );
                            if !(Task_promise_type_Fin::await_ready(LvalueRef::bind(
                                &raw mut (*__awaiter_12),
                            ))) {
                                let __await_suspend = {
                                    move || unsafe {
                                        ::libcc2rs::coroutine::Resumption::Transfer({
                                            temporary!(__tmp_30: std_coroutine_handle_void_ = ZeroInitialization::zero_init());
                                            std_coroutine_handle_void_::address ( LvalueRef::bind(& ( * (temporary!(__tmp_30 = Task_promise_type_Fin::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_12 ) ) , std_coroutine_handle_Task_promise_type_::from_address ( __frame , ) , ) ) ) ) ) , )
                                        })
                                    }
                                };
                                ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend)
                                    .await;
                            }
                            Task_promise_type_Fin::await_resume(LvalueRef::bind(
                                &raw mut (*__awaiter_12),
                            ))
                        }
                    };
                }
            }
        });
        __object
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Obj {
    fn default() -> Self {
        unsafe { Obj { k: 7 } }
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    {
        object!(
            g,
            Gen_std_basic_string_char__std_char_traits_char___std_allocator_char___,
            |g| {
                temporary!(__tmp_33: [ Vec<libc::c_char> ; 2] = ZeroInitialization::zero_init());
                temporary!(__tmp_32: CxxInitializerList<Vec<libc::c_char>> = ZeroInitialization::zero_init());
                temporary!(__tmp_31: CxxVector<Vec<libc::c_char>> = ZeroInitialization::zero_init());
                temporary!(__tmp_34: Tr = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_31,
                        Constructor::construct(
                            &raw mut __tmp_31,
                            ((temporary!(
                                __tmp_32 = CxxInitializerList::new(
                                    temporary!(
                                        __tmp_33 = [
                                            std::slice::from_raw_parts(
                                                c"a".as_ptr(),
                                                (0..)
                                                    .take_while(|&i| *(c"a".as_ptr()).add(i) != 0)
                                                    .count()
                                                    + 1
                                            )
                                            .to_vec(),
                                            std::slice::from_raw_parts(
                                                c"b".as_ptr(),
                                                (0..)
                                                    .take_while(|&i| *(c"b".as_ptr()).add(i) != 0)
                                                    .count()
                                                    + 1
                                            )
                                            .to_vec(),
                                        ]
                                    )
                                        as *const Vec<libc::c_char>,
                                    2
                                )
                            ))
                            .bind_parameter_object(),)
                        )
                    );
                    temporary!(
                        __tmp_34 = Tr {
                            n: std::slice::from_raw_parts(
                                c"param".as_ptr(),
                                (0..)
                                    .take_while(|&i| *(c"param".as_ptr()).add(i) != 0)
                                    .count()
                                    + 1
                            )
                            .to_vec(),
                        }
                    );
                    words_3(
                        g,
                        ParameterObject::bind(&mut __tmp_31),
                        ParameterObject::bind(&mut __tmp_34),
                    )
                }
            }
        );
        match ::libcc2rs::catch::<()>(&["i"], || unsafe {
            'loop_: while
                Gen_std_basic_string_char__std_char_traits_char___std_allocator_char___::next(
                    LvalueRef::bind(&raw mut g),
                )
            {
                libc:: printf ( c"%s " .as_ptr() as *const libc::c_char ,   (  * ((Gen_std_basic_string_char__std_char_traits_char___std_allocator_char___::get ( LvalueRef::bind(&raw mut g ) , ) ).as_ptr() as *mut Vec<libc::c_char> )   ).as_ptr()   , ) ;
            }
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                if let Some(__thrown) = __caught.get::<*mut i32>("i") {
                    let mut i: i32 = *__thrown;
                    libc::printf(c"| %d\n".as_ptr() as *const libc::c_char, i);
                } else {
                    unreachable!()
                }
            }
            _ => unreachable!(),
        };
    }
    libc::puts(c"".as_ptr());
    {
        object!(
            g,
            Gen_std_basic_string_char__std_char_traits_char___std_allocator_char___,
            |g| {
                temporary!(__tmp_37: [ Vec<libc::c_char> ; 2] = ZeroInitialization::zero_init());
                temporary!(__tmp_36: CxxInitializerList<Vec<libc::c_char>> = ZeroInitialization::zero_init());
                temporary!(__tmp_35: CxxVector<Vec<libc::c_char>> = ZeroInitialization::zero_init());
                temporary!(__tmp_38: Tr = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_35,
                        Constructor::construct(
                            &raw mut __tmp_35,
                            ((temporary!(
                                __tmp_36 = CxxInitializerList::new(
                                    temporary!(
                                        __tmp_37 = [
                                            std::slice::from_raw_parts(
                                                c"c".as_ptr(),
                                                (0..)
                                                    .take_while(|&i| *(c"c".as_ptr()).add(i) != 0)
                                                    .count()
                                                    + 1
                                            )
                                            .to_vec(),
                                            std::slice::from_raw_parts(
                                                c"d".as_ptr(),
                                                (0..)
                                                    .take_while(|&i| *(c"d".as_ptr()).add(i) != 0)
                                                    .count()
                                                    + 1
                                            )
                                            .to_vec(),
                                        ]
                                    )
                                        as *const Vec<libc::c_char>,
                                    2
                                )
                            ))
                            .bind_parameter_object(),)
                        )
                    );
                    temporary!(
                        __tmp_38 = Tr {
                            n: std::slice::from_raw_parts(
                                c"q".as_ptr(),
                                (0..).take_while(|&i| *(c"q".as_ptr()).add(i) != 0).count() + 1
                            )
                            .to_vec(),
                        }
                    );
                    words_3(
                        g,
                        ParameterObject::bind(&mut __tmp_35),
                        ParameterObject::bind(&mut __tmp_38),
                    )
                }
            }
        );
        Gen_std_basic_string_char__std_char_traits_char___std_allocator_char___::next(
            LvalueRef::bind(&raw mut g),
        );
    }
    libc::puts(c"".as_ptr());
    let mut t: Task = mid_5(5);
    std_coroutine_handle_Task_promise_type_::resume(LvalueRef::bind(&raw const t.h));
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (*((std_coroutine_handle_Task_promise_type_::promise(LvalueRef::bind(&raw const t.h)))
            .as_ptr() as *mut Task_promise_type))
            .r,
    );
    std_coroutine_handle_Task_promise_type_::destroy(LvalueRef::bind(&raw const t.h));
    let mut o: Obj = <Obj>::default();
    let mut u: Task = Obj::m(LvalueRef::bind(&raw mut o), 1);
    std_coroutine_handle_Task_promise_type_::resume(LvalueRef::bind(&raw const u.h));
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (*((std_coroutine_handle_Task_promise_type_::promise(LvalueRef::bind(&raw const u.h)))
            .as_ptr() as *mut Task_promise_type))
            .r,
    );
    std_coroutine_handle_Task_promise_type_::destroy(LvalueRef::bind(&raw const u.h));
    return 0;
}
pub unsafe fn throwing_allocator_allocate_6(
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
        throwing___throw_bad_alloc_7();
    }
    return <CxxAllocator<Vec<libc::c_char>> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn throwing___throw_bad_alloc_7() {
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
pub unsafe fn throwing_operator_New_8(mut size: usize) -> *mut ::libc::c_void {
    'loop_: while true {
        let mut p: *mut ::libc::c_void = if ((size) >> (47)) == (0_usize) {
            c_malloc(if (size) != (0_usize) { size } else { 1_usize })
        } else {
            std::ptr::null_mut()
        };
        if !((p).is_null()) {
            return p;
        }
        let mut handler: Option<unsafe fn()> = get_new_handler_9();
        if (handler).is_none() {
            throwing___throw_bad_alloc_7();
        }
        (handler).unwrap()();
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn current_new_handler_10() -> LvalueRef<Option<unsafe fn()>> {
    return LvalueRef::bind(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut handler_11)));
}
pub unsafe fn get_new_handler_9() -> Option<unsafe fn()> {
    let _noexcept = ::libcc2rs::NoExcept::new();
    return *((current_new_handler_10()).as_ptr() as *mut Option<unsafe fn()>);
}
static mut handler_11: std::cell::LazyCell<Option<unsafe fn()>> =
    std::cell::LazyCell::new(|| unsafe { None });
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const __cpp2rust_noop_promise_0);
}
