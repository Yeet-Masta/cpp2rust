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
pub static mut in_place_index_0: std::cell::LazyCell<std_in_place_index_t_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_0_>::default() });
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
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut __cpp2rust_noop_promise_1)),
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
pub struct std_coroutine_handle_Promise_void__ {
    address_: *mut ::libc::c_void,
}
impl std_coroutine_handle_Promise_void__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn from_promise(
        promise: LvalueRef<Promise_void_>,
    ) -> std_coroutine_handle_Promise_void__ {
        let promise = promise.as_ptr() as *mut Promise_void_;
        return std_coroutine_handle_Promise_void__::from_address(
            <*mut ::libc::c_void as libcc2rs::coroutine::Handle>::from_promise(
                (promise) as *mut ::libc::c_void,
            ),
        );
    }
    pub unsafe fn from_address(
        mut address: *mut ::libc::c_void,
    ) -> std_coroutine_handle_Promise_void__ {
        let mut result: std_coroutine_handle_Promise_void__ =
            <std_coroutine_handle_Promise_void__>::default();
        result.address_ = address;
        return result;
    }
    pub unsafe fn to_std_coroutine_handle_void_(
        this: LvalueRef<Const<Self>>,
    ) -> std_coroutine_handle_void_ {
        let this = this.as_ptr() as *const std_coroutine_handle_Promise_void__;
        return std_coroutine_handle_void_::from_address((*this).address_);
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_coroutine_handle_Promise_void__;
        return !(((*this).address_).is_null());
    }
    pub unsafe fn resume(this: LvalueRef<Const<Self>>) {
        let this = this.as_ptr() as *const std_coroutine_handle_Promise_void__;
        libcc2rs::coroutine::resume((*this).address_);
    }
    pub unsafe fn destroy(this: LvalueRef<Const<Self>>) {
        let this = this.as_ptr() as *const std_coroutine_handle_Promise_void__;
        libcc2rs::coroutine::destroy((*this).address_);
    }
    pub unsafe fn promise(this: LvalueRef<Const<Self>>) -> LvalueRef<Promise_void_> {
        let this = this.as_ptr() as *const std_coroutine_handle_Promise_void__;
        return LvalueRef::bind(
            &mut (*((libcc2rs::coroutine::promise((*this).address_)) as *mut Promise_void_)),
        );
    }
}
impl Default for std_coroutine_handle_Promise_void__ {
    fn default() -> Self {
        unsafe {
            std_coroutine_handle_Promise_void__ {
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
pub struct std_coroutine_handle_Promise_int__ {
    address_: *mut ::libc::c_void,
}
impl std_coroutine_handle_Promise_int__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn from_promise(
        promise: LvalueRef<Promise_int_>,
    ) -> std_coroutine_handle_Promise_int__ {
        let promise = promise.as_ptr() as *mut Promise_int_;
        return std_coroutine_handle_Promise_int__::from_address(
            <*mut ::libc::c_void as libcc2rs::coroutine::Handle>::from_promise(
                (promise) as *mut ::libc::c_void,
            ),
        );
    }
    pub unsafe fn from_address(
        mut address: *mut ::libc::c_void,
    ) -> std_coroutine_handle_Promise_int__ {
        let mut result: std_coroutine_handle_Promise_int__ =
            <std_coroutine_handle_Promise_int__>::default();
        result.address_ = address;
        return result;
    }
    pub unsafe fn to_std_coroutine_handle_void_(
        this: LvalueRef<Const<Self>>,
    ) -> std_coroutine_handle_void_ {
        let this = this.as_ptr() as *const std_coroutine_handle_Promise_int__;
        return std_coroutine_handle_void_::from_address((*this).address_);
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_coroutine_handle_Promise_int__;
        return !(((*this).address_).is_null());
    }
    pub unsafe fn done(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_coroutine_handle_Promise_int__;
        return libcc2rs::coroutine::done((*this).address_);
    }
    pub unsafe fn destroy(this: LvalueRef<Const<Self>>) {
        let this = this.as_ptr() as *const std_coroutine_handle_Promise_int__;
        libcc2rs::coroutine::destroy((*this).address_);
    }
    pub unsafe fn promise(this: LvalueRef<Const<Self>>) -> LvalueRef<Promise_int_> {
        let this = this.as_ptr() as *const std_coroutine_handle_Promise_int__;
        return LvalueRef::bind(
            &mut (*((libcc2rs::coroutine::promise((*this).address_)) as *mut Promise_int_)),
        );
    }
}
impl Default for std_coroutine_handle_Promise_int__ {
    fn default() -> Self {
        unsafe {
            std_coroutine_handle_Promise_int__ {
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
pub struct std_coroutine_handle_Promise_std_basic_string_char__std_char_traits_char___std_allocator_char____
{
    address_: *mut ::libc::c_void,
}
impl std_coroutine_handle_Promise_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn from_promise ( promise: LvalueRef<Promise_std_basic_string_char__std_char_traits_char___std_allocator_char___ >, ) -> std_coroutine_handle_Promise_std_basic_string_char__std_char_traits_char___std_allocator_char____ { let promise =  promise.as_ptr() as *mut Promise_std_basic_string_char__std_char_traits_char___std_allocator_char___  ; return std_coroutine_handle_Promise_std_basic_string_char__std_char_traits_char___std_allocator_char____::from_address ( <*mut ::libc::c_void as libcc2rs::coroutine::Handle>::from_promise(   (promise ) as *mut ::libc::c_void    ) , ) ;
} pub unsafe fn from_address ( mut address : *mut ::libc::c_void , ) -> std_coroutine_handle_Promise_std_basic_string_char__std_char_traits_char___std_allocator_char____ { let mut result : std_coroutine_handle_Promise_std_basic_string_char__std_char_traits_char___std_allocator_char____ = <std_coroutine_handle_Promise_std_basic_string_char__std_char_traits_char___std_allocator_char____ >::default() ;
;
;
result . address_ = address ;
return result ;
} pub unsafe fn to_std_coroutine_handle_void_ ( this: LvalueRef<Const<Self>> , ) -> std_coroutine_handle_void_ { let this =  this.as_ptr() as *const std_coroutine_handle_Promise_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; return std_coroutine_handle_void_::from_address ( ( * this ) . address_ , ) ;
} pub unsafe fn to_bool ( this: LvalueRef<Const<Self>> , ) -> bool { let this =  this.as_ptr() as *const std_coroutine_handle_Promise_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; return ! ( ( ( * this ) . address_ ).is_null() ) ;
} pub unsafe fn done ( this: LvalueRef<Const<Self>> , ) -> bool { let this =  this.as_ptr() as *const std_coroutine_handle_Promise_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; return libcc2rs::coroutine::done( ( * this ) . address_  ) ;
} pub unsafe fn destroy ( this: LvalueRef<Const<Self>> , ) { let this =  this.as_ptr() as *const std_coroutine_handle_Promise_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; libcc2rs::coroutine::destroy( ( * this ) . address_  ) ;
} pub unsafe fn promise ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Promise_std_basic_string_char__std_char_traits_char___std_allocator_char___ > { let this =  this.as_ptr() as *const std_coroutine_handle_Promise_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; return LvalueRef ::bind ( & mut ( * ( ( libcc2rs::coroutine::promise( ( * this ) . address_  ) ) as *mut Promise_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) ) ) ;
} }
impl Default for std_coroutine_handle_Promise_std_basic_string_char__std_char_traits_char___std_allocator_char____ { fn default() -> Self { unsafe { std_coroutine_handle_Promise_std_basic_string_char__std_char_traits_char___std_allocator_char____ { address_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_coroutine_handle_Promise_long__ {
    address_: *mut ::libc::c_void,
}
impl std_coroutine_handle_Promise_long__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn from_promise(
        promise: LvalueRef<Promise_long_>,
    ) -> std_coroutine_handle_Promise_long__ {
        let promise = promise.as_ptr() as *mut Promise_long_;
        return std_coroutine_handle_Promise_long__::from_address(
            <*mut ::libc::c_void as libcc2rs::coroutine::Handle>::from_promise(
                (promise) as *mut ::libc::c_void,
            ),
        );
    }
    pub unsafe fn from_address(
        mut address: *mut ::libc::c_void,
    ) -> std_coroutine_handle_Promise_long__ {
        let mut result: std_coroutine_handle_Promise_long__ =
            <std_coroutine_handle_Promise_long__>::default();
        result.address_ = address;
        return result;
    }
    pub unsafe fn to_std_coroutine_handle_void_(
        this: LvalueRef<Const<Self>>,
    ) -> std_coroutine_handle_void_ {
        let this = this.as_ptr() as *const std_coroutine_handle_Promise_long__;
        return std_coroutine_handle_void_::from_address((*this).address_);
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_coroutine_handle_Promise_long__;
        return !(((*this).address_).is_null());
    }
    pub unsafe fn resume(this: LvalueRef<Const<Self>>) {
        let this = this.as_ptr() as *const std_coroutine_handle_Promise_long__;
        libcc2rs::coroutine::resume((*this).address_);
    }
    pub unsafe fn destroy(this: LvalueRef<Const<Self>>) {
        let this = this.as_ptr() as *const std_coroutine_handle_Promise_long__;
        libcc2rs::coroutine::destroy((*this).address_);
    }
    pub unsafe fn promise(this: LvalueRef<Const<Self>>) -> LvalueRef<Promise_long_> {
        let this = this.as_ptr() as *const std_coroutine_handle_Promise_long__;
        return LvalueRef::bind(
            &mut (*((libcc2rs::coroutine::promise((*this).address_)) as *mut Promise_long_)),
        );
    }
}
impl Default for std_coroutine_handle_Promise_long__ {
    fn default() -> Self {
        unsafe {
            std_coroutine_handle_Promise_long__ {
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
pub static mut __cpp2rust_noop_promise_1: std::cell::LazyCell<std_noop_coroutine_promise> =
    std::cell::LazyCell::new(|| unsafe { <std_noop_coroutine_promise>::default() });
pub unsafe fn noop_coroutine_2() -> std_coroutine_handle_std_noop_coroutine_promise_ {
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
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_runtime_error;
        return ((*this).__what).as_ptr();
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std_runtime_error>>) {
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
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_runtime_error>) {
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
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct Log {
    pub s: Vec<libc::c_char>,
}
impl Log {
    pub unsafe fn constructor_1(this: *mut Self, s: ParameterObject<Vec<libc::c_char>>) {
        let s = s.as_ptr() as *mut Vec<libc::c_char>;
        (&raw mut (*this).s).write(std::mem::replace(&mut (*s), vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).s));
            }
        });
        libc::printf(
            c"+%s\n".as_ptr() as *const libc::c_char,
            ((*this).s).as_ptr(),
        );
    }
    pub unsafe fn constructor_2(this: *mut Self, o: RvalueRef<Log>) {
        let o = o.as_ptr() as *mut Log;
        (&raw mut (*this).s).write(std::mem::replace(&mut (*o).s, vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).s));
            }
        });
        {
            let mut __s =
                ::std::slice::from_raw_parts(c"moved".as_ptr(), libc::strlen(c"moved".as_ptr()))
                    .to_vec();
            __s.push(0);
            ((*o).s) = __s;
        };
    }
    pub unsafe fn constructor_3(this: *mut Self, o: LvalueRef<Const<Log>>) {
        let o = o.as_ptr() as *const Log;
        (&raw mut (*this).s).write({
            let mut __tmp2 = ((*o).s).clone();
            __tmp2.pop();
            __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                c"\'".as_ptr(),
                (0..).position(|i| *(c"\'".as_ptr()).add(i) == 0).unwrap(),
            ));
            __tmp2.push(0);
            __tmp2
        });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).s));
            }
        });
    }
}
impl Destructible for Log {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut Log;
        libc::printf(
            c"-%s\n".as_ptr() as *const libc::c_char,
            ((*this).s).as_ptr(),
        );
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).s));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Task_void__Awaiter {
    pub h: std_coroutine_handle_Promise_void__,
}
impl Task_void__Awaiter {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Task_void__Awaiter {
    fn default() -> Self {
        unsafe {
            Task_void__Awaiter {
                h: <std_coroutine_handle_Promise_void__>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct Task_void_ {
    pub h: std_coroutine_handle_Promise_void__,
}
impl Task_void_ {
    pub unsafe fn constructor_1(this: *mut Self, mut h: std_coroutine_handle_Promise_void__) {
        (&raw mut (*this).h).write(h);
    }
    pub unsafe fn get(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Task_void_;
        std_coroutine_handle_Promise_void__::resume(LvalueRef::bind(&raw const (*this).h));
        Promise_void_::result(LvalueRef::bind(
            &raw mut (*((std_coroutine_handle_Promise_void__::promise(LvalueRef::bind(
                &raw const (*this).h,
            )))
            .as_ptr() as *mut Promise_void_)),
        ));
        return;
    }
}
impl Destructible for Task_void_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut Task_void_;
        if std_coroutine_handle_Promise_void__::to_bool(LvalueRef::bind(&raw const (*this).h)) {
            std_coroutine_handle_Promise_void__::destroy(LvalueRef::bind(&raw const (*this).h));
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Task_int__Awaiter {
    pub h: std_coroutine_handle_Promise_int__,
}
impl Task_int__Awaiter {
    pub unsafe fn await_ready(this: LvalueRef<Self>) -> bool {
        let this = this.as_ptr() as *mut Task_int__Awaiter;
        return std_coroutine_handle_Promise_int__::done(LvalueRef::bind(&raw const (*this).h));
    }
    pub unsafe fn await_suspend(
        this: LvalueRef<Self>,
        mut c: std_coroutine_handle_void_,
    ) -> std_coroutine_handle_void_ {
        let this = this.as_ptr() as *mut Task_int__Awaiter;
        (*((std_coroutine_handle_Promise_int__::promise(LvalueRef::bind(&raw const (*this).h)))
            .as_ptr() as *mut Promise_int_))
            .__base
            .continuation = c;
        return std_coroutine_handle_Promise_int__::to_std_coroutine_handle_void_(LvalueRef::bind(
            &raw const (*this).h,
        ));
    }
    pub unsafe fn await_resume(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut Task_int__Awaiter;
        return Promise_int_::result(LvalueRef::bind(
            &raw mut (*((std_coroutine_handle_Promise_int__::promise(LvalueRef::bind(
                &raw const (*this).h,
            )))
            .as_ptr() as *mut Promise_int_)),
        ));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Task_int__Awaiter {
    fn default() -> Self {
        unsafe {
            Task_int__Awaiter {
                h: <std_coroutine_handle_Promise_int__>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct Task_int_ {
    pub h: std_coroutine_handle_Promise_int__,
}
impl Task_int_ {
    pub unsafe fn constructor_1(this: *mut Self, mut h: std_coroutine_handle_Promise_int__) {
        (&raw mut (*this).h).write(h);
    }
    pub unsafe fn operator_co_await(this: RvalueRef<Self>) -> Task_int__Awaiter {
        let this = this.as_ptr() as *mut Task_int_;
        return Task_int__Awaiter { h: (*this).h };
    }
}
impl Destructible for Task_int_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut Task_int_;
        if std_coroutine_handle_Promise_int__::to_bool(LvalueRef::bind(&raw const (*this).h)) {
            std_coroutine_handle_Promise_int__::destroy(LvalueRef::bind(&raw const (*this).h));
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Task_std_basic_string_char___Awaiter { pub h : std_coroutine_handle_Promise_std_basic_string_char__std_char_traits_char___std_allocator_char____ , }
impl Task_std_basic_string_char___Awaiter {
    pub unsafe fn await_ready(this: LvalueRef<Self>) -> bool {
        let this = this.as_ptr() as *mut Task_std_basic_string_char___Awaiter;
        return std_coroutine_handle_Promise_std_basic_string_char__std_char_traits_char___std_allocator_char____::done ( LvalueRef::bind(&raw const ( * this ) . h ) , ) ;
    }
    pub unsafe fn await_suspend(
        this: LvalueRef<Self>,
        mut c: std_coroutine_handle_void_,
    ) -> std_coroutine_handle_void_ {
        let this = this.as_ptr() as *mut Task_std_basic_string_char___Awaiter;
        ( * ((std_coroutine_handle_Promise_std_basic_string_char__std_char_traits_char___std_allocator_char____::promise ( LvalueRef::bind(&raw const ( * this ) . h ) , ) ).as_ptr() as *mut Promise_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) ) . __base . continuation = c ;
        return std_coroutine_handle_Promise_std_basic_string_char__std_char_traits_char___std_allocator_char____::to_std_coroutine_handle_void_ ( LvalueRef::bind(&raw const ( * this ) . h ) , ) ;
    }
    pub unsafe fn await_resume(this: LvalueRef<Self>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *mut Task_std_basic_string_char___Awaiter;
        Promise_std_basic_string_char__std_char_traits_char___std_allocator_char___::result ( LvalueRef::bind(&raw mut ( * ((std_coroutine_handle_Promise_std_basic_string_char__std_char_traits_char___std_allocator_char____::promise ( LvalueRef::bind(&raw const ( * this ) . h ) , ) ).as_ptr() as *mut Promise_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) ) ) , __return , ) ;
        return;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Task_std_basic_string_char___Awaiter {
    fn default() -> Self {
        unsafe {
            Task_std_basic_string_char___Awaiter { h : <std_coroutine_handle_Promise_std_basic_string_char__std_char_traits_char___std_allocator_char____ >::default() , }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct Task_std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub h : std_coroutine_handle_Promise_std_basic_string_char__std_char_traits_char___std_allocator_char____ , }
impl Task_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut h: std_coroutine_handle_Promise_std_basic_string_char__std_char_traits_char___std_allocator_char____,
    ) {
        (&raw mut (*this).h).write(h);
    }
    pub unsafe fn operator_co_await(this: RvalueRef<Self>) -> Task_std_basic_string_char___Awaiter {
        let this = this.as_ptr()
            as *mut Task_std_basic_string_char__std_char_traits_char___std_allocator_char___;
        return Task_std_basic_string_char___Awaiter { h: (*this).h };
    }
}
impl Destructible for Task_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr()
            as *mut Task_std_basic_string_char__std_char_traits_char___std_allocator_char___;
        if std_coroutine_handle_Promise_std_basic_string_char__std_char_traits_char___std_allocator_char____::to_bool ( LvalueRef::bind(&raw const ( * this ) . h ) , ) { std_coroutine_handle_Promise_std_basic_string_char__std_char_traits_char___std_allocator_char____::destroy ( LvalueRef::bind(&raw const ( * this ) . h ) , ) ;
}
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Task_long__Awaiter {
    pub h: std_coroutine_handle_Promise_long__,
}
impl Task_long__Awaiter {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Task_long__Awaiter {
    fn default() -> Self {
        unsafe {
            Task_long__Awaiter {
                h: <std_coroutine_handle_Promise_long__>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct Task_long_ {
    pub h: std_coroutine_handle_Promise_long__,
}
impl Task_long_ {
    pub unsafe fn constructor_1(this: *mut Self, mut h: std_coroutine_handle_Promise_long__) {
        (&raw mut (*this).h).write(h);
    }
    pub unsafe fn get(this: LvalueRef<Self>) -> i64 {
        let this = this.as_ptr() as *mut Task_long_;
        std_coroutine_handle_Promise_long__::resume(LvalueRef::bind(&raw const (*this).h));
        return Promise_long_::result(LvalueRef::bind(
            &raw mut (*((std_coroutine_handle_Promise_long__::promise(LvalueRef::bind(
                &raw const (*this).h,
            )))
            .as_ptr() as *mut Promise_long_)),
        ));
    }
}
impl Destructible for Task_long_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut Task_long_;
        if std_coroutine_handle_Promise_long__::to_bool(LvalueRef::bind(&raw const (*this).h)) {
            std_coroutine_handle_Promise_long__::destroy(LvalueRef::bind(&raw const (*this).h));
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct PromiseBase_Final {
    __empty: EmptyObject,
}
impl PromiseBase_Final {
    pub unsafe fn await_ready(this: LvalueRef<Self>) -> bool {
        let this = this.as_ptr() as *mut PromiseBase_Final;
        return false;
    }
    pub unsafe fn await_resume(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut PromiseBase_Final;
    }
    pub unsafe fn await_suspend_2_struct_Promise_int_(
        this: LvalueRef<Self>,
        mut h: std_coroutine_handle_Promise_int__,
    ) -> std_coroutine_handle_void_ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut PromiseBase_Final;
        return (*((std_coroutine_handle_Promise_int__::promise(LvalueRef::bind(&raw const h)))
            .as_ptr() as *mut Promise_int_))
            .__base
            .continuation;
    }
    pub unsafe fn await_suspend_2_struct_Promise_class_std_basic_string_char___(
        this: LvalueRef<Self>,
        mut h : std_coroutine_handle_Promise_std_basic_string_char__std_char_traits_char___std_allocator_char____,
    ) -> std_coroutine_handle_void_ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut PromiseBase_Final;
        return ( * ((std_coroutine_handle_Promise_std_basic_string_char__std_char_traits_char___std_allocator_char____::promise ( LvalueRef::bind(&raw const h ) , ) ).as_ptr() as *mut Promise_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) ) . __base . continuation ;
    }
    pub unsafe fn await_suspend_2_struct_Promise_void_(
        this: LvalueRef<Self>,
        mut h: std_coroutine_handle_Promise_void__,
    ) -> std_coroutine_handle_void_ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut PromiseBase_Final;
        return (*((std_coroutine_handle_Promise_void__::promise(LvalueRef::bind(&raw const h)))
            .as_ptr() as *mut Promise_void_))
            .__base
            .continuation;
    }
    pub unsafe fn await_suspend_2_struct_Promise_long_(
        this: LvalueRef<Self>,
        mut h: std_coroutine_handle_Promise_long__,
    ) -> std_coroutine_handle_void_ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut PromiseBase_Final;
        return (*((std_coroutine_handle_Promise_long__::promise(LvalueRef::bind(&raw const h)))
            .as_ptr() as *mut Promise_long_))
            .__base
            .continuation;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct PromiseBase {
    pub continuation: std_coroutine_handle_void_,
    pub error: ExceptionPtr,
}
impl PromiseBase {
    pub unsafe fn initial_suspend(this: LvalueRef<Self>) -> std_suspend_always {
        let this = this.as_ptr() as *mut PromiseBase;
        return <std_suspend_always>::default();
    }
    pub unsafe fn final_suspend(this: LvalueRef<Self>) -> PromiseBase_Final {
        let this = this.as_ptr() as *mut PromiseBase;
        return <PromiseBase_Final>::default();
    }
    pub unsafe fn unhandled_exception(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut PromiseBase;
        {
            temporary!(__tmp_0: ExceptionPtr = ZeroInitialization::zero_init());
            {
                (*this).error =
                    ::std::mem::take(&mut (*(temporary!(__tmp_0 = libcc2rs::current_exception()))));
            }
        };
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<PromiseBase>) {
        let _a0 = _a0.as_ptr() as *mut PromiseBase;
        (&raw mut (*this).continuation).write((*_a0).continuation);
        (&raw mut (*this).error).write(::std::mem::take(&mut (*_a0).error));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).error));
            }
        });
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).continuation).write({ temporary!(__tmp_1: std_coroutine_handle_std_noop_coroutine_promise_ = ZeroInitialization::zero_init());std_coroutine_handle_std_noop_coroutine_promise_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_1 = noop_coroutine_2 ( ) ) ) ) ) , ) } );
        (&raw mut (*this).error).write(ExceptionPtr::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).error));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Promise_void_ {
    pub __base: PromiseBase,
}
impl Promise_void_ {
    pub unsafe fn return_void(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Promise_void_;
    }
    pub unsafe fn result(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Promise_void_;
        if !((*this).__base.error).is_null() {
            libcc2rs::rethrow_exception((*this).__base.error.clone());
        }
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        PromiseBase::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Promise_void_>) {
        let _a0 = _a0.as_ptr() as *mut Promise_void_;
        PromiseBase::constructor_3(&raw mut (*this).__base, RvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Promise_int_ {
    pub __base: PromiseBase,
    pub value: i32,
}
impl Promise_int_ {
    pub unsafe fn get_return_object(this: LvalueRef<Self>, __return: *mut Task_int_) {
        let this = this.as_ptr() as *mut Promise_int_;
        Task_int_::constructor_1(
            __return,
            std_coroutine_handle_Promise_int__::from_promise(LvalueRef::bind(&mut (*this))),
        );
        return;
    }
    pub unsafe fn result(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut Promise_int_;
        if !((*this).__base.error).is_null() {
            libcc2rs::rethrow_exception((*this).__base.error.clone());
        }
        return (*this).value;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        PromiseBase::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).value).write(0_i32);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Promise_int_>) {
        let _a0 = _a0.as_ptr() as *mut Promise_int_;
        PromiseBase::constructor_3(&raw mut (*this).__base, RvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).value).write((*_a0).value);
    }
    pub unsafe fn return_value_2_int(this: LvalueRef<Self>, v: RvalueRef<i32>) {
        let this = this.as_ptr() as *mut Promise_int_;
        let v = v.as_ptr() as *mut i32;
        (*this).value = *v;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Promise_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub __base: PromiseBase,
    pub value: Vec<libc::c_char>,
}
impl Promise_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn get_return_object(
        this: LvalueRef<Self>,
        __return: *mut Task_std_basic_string_char__std_char_traits_char___std_allocator_char___,
    ) {
        let this = this.as_ptr()
            as *mut Promise_std_basic_string_char__std_char_traits_char___std_allocator_char___;
        Task_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1(__return, std_coroutine_handle_Promise_std_basic_string_char__std_char_traits_char___std_allocator_char____::from_promise ( LvalueRef ::bind ( & mut ( * this ) ) , ) ) ;
        return;
    }
    pub unsafe fn result(this: LvalueRef<Self>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr()
            as *mut Promise_std_basic_string_char__std_char_traits_char___std_allocator_char___;
        if !((*this).__base.error).is_null() {
            libcc2rs::rethrow_exception((*this).__base.error.clone());
        }
        __return.write(std::mem::replace(&mut (*this).value, vec![0]));
        return;
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: RvalueRef<Promise_std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    ) {
        let _a0 = _a0.as_ptr()
            as *mut Promise_std_basic_string_char__std_char_traits_char___std_allocator_char___;
        PromiseBase::constructor_3(&raw mut (*this).__base, RvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).value).write(std::mem::replace(&mut (*_a0).value, vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
            }
        });
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        PromiseBase::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).value).write(vec![0]);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
            }
        });
    }
    pub unsafe fn return_value_2_class_std_basic_string_char_(
        this: LvalueRef<Self>,
        v: RvalueRef<Vec<libc::c_char>>,
    ) {
        let this = this.as_ptr()
            as *mut Promise_std_basic_string_char__std_char_traits_char___std_allocator_char___;
        let v = v.as_ptr() as *mut Vec<libc::c_char>;
        {
            (*this).value = std::mem::replace(&mut (*v), vec![0]);
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Promise_long_ {
    pub __base: PromiseBase,
    pub value: i64,
}
impl Promise_long_ {
    pub unsafe fn get_return_object(this: LvalueRef<Self>, __return: *mut Task_long_) {
        let this = this.as_ptr() as *mut Promise_long_;
        Task_long_::constructor_1(
            __return,
            std_coroutine_handle_Promise_long__::from_promise(LvalueRef::bind(&mut (*this))),
        );
        return;
    }
    pub unsafe fn result(this: LvalueRef<Self>) -> i64 {
        let this = this.as_ptr() as *mut Promise_long_;
        if !((*this).__base.error).is_null() {
            libcc2rs::rethrow_exception((*this).__base.error.clone());
        }
        return (*this).value;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        PromiseBase::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).value).write(0_i64);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Promise_long_>) {
        let _a0 = _a0.as_ptr() as *mut Promise_long_;
        PromiseBase::constructor_3(&raw mut (*this).__base, RvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).value).write((*_a0).value);
    }
    pub unsafe fn return_value_2_long(this: LvalueRef<Self>, v: RvalueRef<i64>) {
        let this = this.as_ptr() as *mut Promise_long_;
        let v = v.as_ptr() as *mut i64;
        (*this).value = *v;
    }
}
impl Promise_void_ {
    pub unsafe fn get_return_object(this: LvalueRef<Self>, __return: *mut Task_void_) {
        let this = this.as_ptr() as *mut Promise_void_;
        Task_void_::constructor_1(
            __return,
            std_coroutine_handle_Promise_void__::from_promise(LvalueRef::bind(&mut (*this))),
        );
        return;
    }
}
pub unsafe fn add_4(__return: *mut Task_int_, mut a: i32, mut b: i32) {
    let __promise = {
        let __p: *mut Promise_int_ = Box::leak(Box::new(<Promise_int_>::zero_init()));
        Promise_int_::constructor_1(__p);
        __p
    };
    let __frame = ::libcc2rs::coroutine::Handle::create((__promise) as *mut ::libc::c_void);
    Promise_int_::get_return_object(LvalueRef::bind(&raw mut (*__promise)), __return);
    ::libcc2rs::coroutine::start(&__frame, {
        async move {
            unsafe {
                let _ = &a;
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
                    temporary!(__tmp_2: std_suspend_always = ZeroInitialization::zero_init());
                    {
                        let __awaiter_0: *mut std_suspend_always = temporary!(
                            __tmp_2 = PromiseBase::initial_suspend(LvalueRef::bind(
                                &raw mut (*__promise).__base
                            ),)
                        );
                        if !(std_suspend_always::await_ready(LvalueRef::bind(
                            &raw const (*__awaiter_0),
                        ))) {
                            let __await_suspend = {
                                move || unsafe {
                                    {
                                        temporary!(__tmp_3: std_coroutine_handle_Promise_int__ = ZeroInitialization::zero_init());
                                        std_suspend_always::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_0 ) ) , std_coroutine_handle_Promise_int__::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_3 = std_coroutine_handle_Promise_int__::from_address ( __frame , ) ) ) ) ) , ) , )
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
                            {
                                temporary!(__tmp_4: i32 = ZeroInitialization::zero_init());
                                {
                                    temporary!(__tmp_4 = (a) + (b));
                                    Promise_int_::return_value_2_int(
                                        LvalueRef::bind(&raw mut (*__promise)),
                                        RvalueRef::bind(&mut __tmp_4),
                                    )
                                }
                            };
                            return ::libcc2rs::Flow::Return(());
                        };
                        ::libcc2rs::Flow::Next
                    }
                })
                .await;
                if let Err(__caught) = __result {
                    ::libcc2rs::coroutine::unhandled(&__frame, __caught, || unsafe {
                        PromiseBase::unhandled_exception(LvalueRef::bind(
                            &raw mut (*__promise).__base,
                        ));
                    })
                    .await;
                }
                {
                    temporary!(__tmp_5: PromiseBase_Final = ZeroInitialization::zero_init());
                    {
                        let __awaiter_1: *mut PromiseBase_Final = temporary!(
                            __tmp_5 = PromiseBase::final_suspend(LvalueRef::bind(
                                &raw mut (*__promise).__base
                            ),)
                        );
                        if !(PromiseBase_Final::await_ready(LvalueRef::bind(
                            &raw mut (*__awaiter_1),
                        ))) {
                            let __await_suspend = {
                                move || unsafe {
                                    ::libcc2rs::coroutine::Resumption::Transfer({
                                        temporary!(__tmp_6: std_coroutine_handle_void_ = ZeroInitialization::zero_init());
                                        std_coroutine_handle_void_::address ( LvalueRef::bind(& ( * (temporary!(__tmp_6 = PromiseBase_Final::await_suspend_2_struct_Promise_int_ ( LvalueRef::bind(&raw mut ( * __awaiter_1 ) ) , std_coroutine_handle_Promise_int__::from_address ( __frame , ) , ) ) ) ) ) , )
                                    })
                                }
                            };
                            ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend).await;
                        }
                        PromiseBase_Final::await_resume(LvalueRef::bind(&raw mut (*__awaiter_1)))
                    }
                };
            }
        }
    });
}
pub unsafe fn greet_5(
    __return: *mut Task_std_basic_string_char__std_char_traits_char___std_allocator_char___,
    who: ParameterObject<Log>,
    how: LvalueRef<Const<Vec<libc::c_char>>>,
) {
    let who = who.as_ptr() as *mut Log;
    let how = how.as_ptr() as *const Vec<libc::c_char>;
    let who = {
        let __p: *mut Log = Box::leak(Box::new(<Log>::zero_init()));
        Log::constructor_2(__p, RvalueRef::bind(who));
        __p
    };
    let __promise = {
        let __p: *mut Promise_std_basic_string_char__std_char_traits_char___std_allocator_char___  = Box::leak(Box::new(<Promise_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::zero_init()));
        Promise_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1(
            __p,
        );
        __p
    };
    let __frame = ::libcc2rs::coroutine::Handle::create((__promise) as *mut ::libc::c_void);
    Promise_std_basic_string_char__std_char_traits_char___std_allocator_char___::get_return_object(
        LvalueRef::bind(&raw mut (*__promise)),
        __return,
    );
    ::libcc2rs::coroutine::start(&__frame, {
        async move {
            unsafe {
                let _owned_who = ::libcc2rs::coroutine::OnDrop::new({
                    move || unsafe {
                        {
                            let __p = who;
                            if !__p.is_null() {
                                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                                ::std::mem::drop(Box::from_raw(__p))
                            }
                        };
                    }
                });
                let _ = &how;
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
                    temporary!(__tmp_7: std_suspend_always = ZeroInitialization::zero_init());
                    {
                        let __awaiter_2: *mut std_suspend_always = temporary!(
                            __tmp_7 = PromiseBase::initial_suspend(LvalueRef::bind(
                                &raw mut (*__promise).__base
                            ),)
                        );
                        if !(std_suspend_always::await_ready(LvalueRef::bind(
                            &raw const (*__awaiter_2),
                        ))) {
                            let __await_suspend = {
                                move || unsafe {
                                    {
                                        temporary!(__tmp_8: std_coroutine_handle_Promise_std_basic_string_char__std_char_traits_char___std_allocator_char____ = ZeroInitialization::zero_init());
                                        std_suspend_always::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_2 ) ) , std_coroutine_handle_Promise_std_basic_string_char__std_char_traits_char___std_allocator_char____::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_8 = std_coroutine_handle_Promise_std_basic_string_char__std_char_traits_char___std_allocator_char____::from_address ( __frame , ) ) ) ) ) , ) , )
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                        }
                        std_suspend_always::await_resume(LvalueRef::bind(&raw const (*__awaiter_2)))
                    }
                };
                let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { unsafe { { object!(local,  Log  , |local| { temporary!(__tmp_9: Vec<libc::c_char> = ZeroInitialization::zero_init());Log::constructor_1(local, ParameterObject::bind(temporary!(__tmp_9 = std::slice::from_raw_parts( c"local" .as_ptr()  , (0..).take_while(|&i| *(c"local" .as_ptr() ).add(i) != 0).count() + 1).to_vec() )) )  }); ;
;
let mut n : i32 = { temporary!(__tmp_11: Task_int_ = ZeroInitialization::zero_init());temporary!(__tmp_10: Task_int__Awaiter = ZeroInitialization::zero_init());{ let __awaiter_3: *mut Task_int__Awaiter  = temporary!(__tmp_10 = Task_int_ :: operator_co_await ( RvalueRef::bind(&mut ( * (temporary!(__tmp_11, add_4 ( &raw mut __tmp_11 , 1 , 2 , ) ) ) ) ) , ) ) ;if !(Task_int__Awaiter::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_3 ) ) , ) ){ let __await_suspend = {  move || unsafe { ::libcc2rs::coroutine::Resumption::Transfer({ temporary!(__tmp_13: std_coroutine_handle_Promise_std_basic_string_char__std_char_traits_char___std_allocator_char____ = ZeroInitialization::zero_init());temporary!(__tmp_12: std_coroutine_handle_void_ = ZeroInitialization::zero_init());std_coroutine_handle_void_::address ( LvalueRef::bind(& ( * (temporary!(__tmp_12 = Task_int__Awaiter::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_3 ) ) , std_coroutine_handle_Promise_std_basic_string_char__std_char_traits_char___std_allocator_char____::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_13 = std_coroutine_handle_Promise_std_basic_string_char__std_char_traits_char___std_allocator_char____::from_address ( __frame , ) ) ) ) ) , ) , ) ) ) ) ) , ) } ) } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Task_int__Awaiter::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_3 ) ) , ) } } ;
;
;
{ temporary!(__tmp_15: Vec<libc::c_char> = ZeroInitialization::zero_init());temporary!(__tmp_14: Vec<libc::c_char> = ZeroInitialization::zero_init());  { let __object = &raw mut ( * __promise ) ; temporary!(__tmp_14 = {let mut __s =  {let mut __tmp2 =  {let mut __s =  {let mut __tmp2 =  (  * how   ).clone() ; __tmp2.pop(); __tmp2.extend_from_slice(::std::slice::from_raw_parts(  c" " .as_ptr()  , (0..).position(|i| *(c" " .as_ptr() ).add(i) == 0).unwrap(), )); __tmp2.push(0); __tmp2}  ; __s.append_chars((( * who ) . s ).chars()); __s}  ; __tmp2.pop(); __tmp2.extend_from_slice(::std::slice::from_raw_parts(  c" " .as_ptr()  , (0..).position(|i| *(c" " .as_ptr() ).add(i) == 0).unwrap(), )); __tmp2.push(0); __tmp2}  ; __s.append_chars(( *temporary!(__tmp_15 = i32::format_into( n  , &mut std::fmt::NumBuffer::new()).bytes().map(|__b| __b as libc::c_char).chain([0]).collect::<Vec<_>>() )   ).chars()); __s} ); Promise_std_basic_string_char__std_char_traits_char___std_allocator_char___::return_value_2_class_std_basic_string_char_ ( LvalueRef::bind(__object) , RvalueRef ::bind ( & mut __tmp_14 ) , ) }   } ;
return ::libcc2rs::Flow::Return ( () ) ;
;
} ; ::libcc2rs::Flow::Next } }).await;
                if let Err(__caught) = __result {
                    ::libcc2rs::coroutine::unhandled(&__frame, __caught, || unsafe {
                        PromiseBase::unhandled_exception(LvalueRef::bind(
                            &raw mut (*__promise).__base,
                        ));
                    })
                    .await;
                }
                {
                    temporary!(__tmp_16: PromiseBase_Final = ZeroInitialization::zero_init());
                    {
                        let __awaiter_4: *mut PromiseBase_Final = temporary!(
                            __tmp_16 = PromiseBase::final_suspend(LvalueRef::bind(
                                &raw mut (*__promise).__base
                            ),)
                        );
                        if !(PromiseBase_Final::await_ready(LvalueRef::bind(
                            &raw mut (*__awaiter_4),
                        ))) {
                            let __await_suspend = {
                                move || unsafe {
                                    ::libcc2rs::coroutine::Resumption::Transfer({
                                        temporary!(__tmp_17: std_coroutine_handle_void_ = ZeroInitialization::zero_init());
                                        std_coroutine_handle_void_::address ( LvalueRef::bind(& ( * (temporary!(__tmp_17 = PromiseBase_Final::await_suspend_2_struct_Promise_class_std_basic_string_char___ ( LvalueRef::bind(&raw mut ( * __awaiter_4 ) ) , std_coroutine_handle_Promise_std_basic_string_char__std_char_traits_char___std_allocator_char____::from_address ( __frame , ) , ) ) ) ) ) , )
                                    })
                                }
                            };
                            ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend).await;
                        }
                        PromiseBase_Final::await_resume(LvalueRef::bind(&raw mut (*__awaiter_4)))
                    }
                };
            }
        }
    });
}
pub unsafe fn fail_6(__return: *mut Task_int_, mut i: i32) {
    let __promise = {
        let __p: *mut Promise_int_ = Box::leak(Box::new(<Promise_int_>::zero_init()));
        Promise_int_::constructor_1(__p);
        __p
    };
    let __frame = ::libcc2rs::coroutine::Handle::create((__promise) as *mut ::libc::c_void);
    Promise_int_::get_return_object(LvalueRef::bind(&raw mut (*__promise)), __return);
    ::libcc2rs::coroutine::start(&__frame, {
        async move {
            unsafe {
                let _ = &i;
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
                    temporary!(__tmp_18: std_suspend_always = ZeroInitialization::zero_init());
                    {
                        let __awaiter_5: *mut std_suspend_always = temporary!(
                            __tmp_18 = PromiseBase::initial_suspend(LvalueRef::bind(
                                &raw mut (*__promise).__base
                            ),)
                        );
                        if !(std_suspend_always::await_ready(LvalueRef::bind(
                            &raw const (*__awaiter_5),
                        ))) {
                            let __await_suspend = {
                                move || unsafe {
                                    {
                                        temporary!(__tmp_19: std_coroutine_handle_Promise_int__ = ZeroInitialization::zero_init());
                                        std_suspend_always::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_5 ) ) , std_coroutine_handle_Promise_int__::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_19 = std_coroutine_handle_Promise_int__::from_address ( __frame , ) ) ) ) ) , ) , )
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                        }
                        std_suspend_always::await_resume(LvalueRef::bind(&raw const (*__awaiter_5)))
                    }
                };
                let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { unsafe { { if   ( i ) > ( 2 )   { { temporary!(__tmp_21: Vec<libc::c_char> = ZeroInitialization::zero_init());temporary!(__tmp_20: Vec<libc::c_char> = ZeroInitialization::zero_init());::libcc2rs::throw_unsafe({ let __p: *mut std_runtime_error  = Box::leak(Box::new(<std_runtime_error >::zero_init())); std_runtime_error::constructor_1(__p, LvalueRef::bind(temporary!(__tmp_20 = {let mut __s = ::std::slice::from_raw_parts( c"bad " .as_ptr()  , libc::strlen( c"bad " .as_ptr()  )).to_vec(); __s.extend_from_slice( &(*temporary!(__tmp_21 = i32::format_into( i  , &mut std::fmt::NumBuffer::new()).bytes().map(|__b| __b as libc::c_char).chain([0]).collect::<Vec<_>>() ) )  ); __s} ) )) ;
__p } , "std::runtime_error", [("St13runtime_error", |__p| Box::new(__p)), ("St9exception", |__p| Box::new( base_ptr!(__p, __base) as *mut std_exception  )), ]) } ;
} Promise_int_::return_value_2_int ( LvalueRef::bind(&raw mut ( * __promise ) ) , RvalueRef ::bind ( & mut i ) , ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
} ; ::libcc2rs::Flow::Next } }).await;
                if let Err(__caught) = __result {
                    ::libcc2rs::coroutine::unhandled(&__frame, __caught, || unsafe {
                        PromiseBase::unhandled_exception(LvalueRef::bind(
                            &raw mut (*__promise).__base,
                        ));
                    })
                    .await;
                }
                {
                    temporary!(__tmp_22: PromiseBase_Final = ZeroInitialization::zero_init());
                    {
                        let __awaiter_6: *mut PromiseBase_Final = temporary!(
                            __tmp_22 = PromiseBase::final_suspend(LvalueRef::bind(
                                &raw mut (*__promise).__base
                            ),)
                        );
                        if !(PromiseBase_Final::await_ready(LvalueRef::bind(
                            &raw mut (*__awaiter_6),
                        ))) {
                            let __await_suspend = {
                                move || unsafe {
                                    ::libcc2rs::coroutine::Resumption::Transfer({
                                        temporary!(__tmp_23: std_coroutine_handle_void_ = ZeroInitialization::zero_init());
                                        std_coroutine_handle_void_::address ( LvalueRef::bind(& ( * (temporary!(__tmp_23 = PromiseBase_Final::await_suspend_2_struct_Promise_int_ ( LvalueRef::bind(&raw mut ( * __awaiter_6 ) ) , std_coroutine_handle_Promise_int__::from_address ( __frame , ) , ) ) ) ) ) , )
                                    })
                                }
                            };
                            ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend).await;
                        }
                        PromiseBase_Final::await_resume(LvalueRef::bind(&raw mut (*__awaiter_6)))
                    }
                };
            }
        }
    });
}
pub unsafe fn sum_7(__return: *mut Task_int_) {
    let __promise = {
        let __p: *mut Promise_int_ = Box::leak(Box::new(<Promise_int_>::zero_init()));
        Promise_int_::constructor_1(__p);
        __p
    };
    let __frame = ::libcc2rs::coroutine::Handle::create((__promise) as *mut ::libc::c_void);
    Promise_int_::get_return_object(LvalueRef::bind(&raw mut (*__promise)), __return);
    ::libcc2rs::coroutine::start(&__frame, {
        async move {
            unsafe {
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
                    temporary!(__tmp_24: std_suspend_always = ZeroInitialization::zero_init());
                    {
                        let __awaiter_7: *mut std_suspend_always = temporary!(
                            __tmp_24 = PromiseBase::initial_suspend(LvalueRef::bind(
                                &raw mut (*__promise).__base
                            ),)
                        );
                        if !(std_suspend_always::await_ready(LvalueRef::bind(
                            &raw const (*__awaiter_7),
                        ))) {
                            let __await_suspend = {
                                move || unsafe {
                                    {
                                        temporary!(__tmp_25: std_coroutine_handle_Promise_int__ = ZeroInitialization::zero_init());
                                        std_suspend_always::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_7 ) ) , std_coroutine_handle_Promise_int__::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_25 = std_coroutine_handle_Promise_int__::from_address ( __frame , ) ) ) ) ) , ) , )
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                        }
                        std_suspend_always::await_resume(LvalueRef::bind(&raw const (*__awaiter_7)))
                    }
                };
                let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { unsafe { { let mut total : i32 = 0 ;
;
;
{ let mut i : i32 = 0 ;
;
;
'loop_: while   ( i ) < ( 5 )   { 'for_body: { match ::libcc2rs::coroutine::catch::<()>(&["St9exception", ], async { unsafe { object!(l,  Log  , |l| { temporary!(__tmp_26: Vec<libc::c_char> = ZeroInitialization::zero_init());Log::constructor_1(l, ParameterObject::bind(temporary!(__tmp_26 = std::slice::from_raw_parts( c"try" .as_ptr()  , (0..).take_while(|&i| *(c"try" .as_ptr() ).add(i) != 0).count() + 1).to_vec() )) )  }); ;
;
{ temporary!(__tmp_28: Task_int_ = ZeroInitialization::zero_init());temporary!(__tmp_27: Task_int__Awaiter = ZeroInitialization::zero_init());total += { let __awaiter_8: *mut Task_int__Awaiter  = temporary!(__tmp_27 = Task_int_ :: operator_co_await ( RvalueRef::bind(&mut ( * (temporary!(__tmp_28, fail_6 ( &raw mut __tmp_28 , i , ) ) ) ) ) , ) ) ;if !(Task_int__Awaiter::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_8 ) ) , ) ){ let __await_suspend = {  move || unsafe { ::libcc2rs::coroutine::Resumption::Transfer({ temporary!(__tmp_30: std_coroutine_handle_Promise_int__ = ZeroInitialization::zero_init());temporary!(__tmp_29: std_coroutine_handle_void_ = ZeroInitialization::zero_init());std_coroutine_handle_void_::address ( LvalueRef::bind(& ( * (temporary!(__tmp_29 = Task_int__Awaiter::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_8 ) ) , std_coroutine_handle_Promise_int__::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_30 = std_coroutine_handle_Promise_int__::from_address ( __frame , ) ) ) ) ) , ) , ) ) ) ) ) , ) } ) } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Task_int__Awaiter::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_8 ) ) , ) } } ;
if   ( i ) == ( 1 )   { return ::libcc2rs::Flow::Continue ;
} libc:: printf ( c"got %d\n" .as_ptr() as *const libc::c_char ,   total   , ) ;
; ::libcc2rs::Flow::Next } }).await { Ok(::libcc2rs::Flow::Next) => {} Ok(::libcc2rs::Flow::Continue) => { break 'for_body ;
} Err(__caught) => { if let Some(__thrown) = __caught.get::<*mut std_exception >("St9exception") { let e : *const std_exception = __thrown ;
libc:: printf ( c"caught %s\n" .as_ptr() as *const libc::c_char ,   std_exception::what_virtual ( LvalueRef::bind(&raw const ( * e ) ) , )   , ) ;
if   ( i ) == ( 4 )   { break 'loop_ ;
} } else { unreachable!() } } _ => unreachable!(), } ;
} i .prefix_inc() ;
} } Promise_int_::return_value_2_int ( LvalueRef::bind(&raw mut ( * __promise ) ) , RvalueRef ::bind ( & mut total ) , ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
} ; ::libcc2rs::Flow::Next } }).await;
                if let Err(__caught) = __result {
                    ::libcc2rs::coroutine::unhandled(&__frame, __caught, || unsafe {
                        PromiseBase::unhandled_exception(LvalueRef::bind(
                            &raw mut (*__promise).__base,
                        ));
                    })
                    .await;
                }
                {
                    temporary!(__tmp_31: PromiseBase_Final = ZeroInitialization::zero_init());
                    {
                        let __awaiter_9: *mut PromiseBase_Final = temporary!(
                            __tmp_31 = PromiseBase::final_suspend(LvalueRef::bind(
                                &raw mut (*__promise).__base
                            ),)
                        );
                        if !(PromiseBase_Final::await_ready(LvalueRef::bind(
                            &raw mut (*__awaiter_9),
                        ))) {
                            let __await_suspend = {
                                move || unsafe {
                                    ::libcc2rs::coroutine::Resumption::Transfer({
                                        temporary!(__tmp_32: std_coroutine_handle_void_ = ZeroInitialization::zero_init());
                                        std_coroutine_handle_void_::address ( LvalueRef::bind(& ( * (temporary!(__tmp_32 = PromiseBase_Final::await_suspend_2_struct_Promise_int_ ( LvalueRef::bind(&raw mut ( * __awaiter_9 ) ) , std_coroutine_handle_Promise_int__::from_address ( __frame , ) , ) ) ) ) ) , )
                                    })
                                }
                            };
                            ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend).await;
                        }
                        PromiseBase_Final::await_resume(LvalueRef::bind(&raw mut (*__awaiter_9)))
                    }
                };
            }
        }
    });
}
pub unsafe fn all_8(__return: *mut Task_void_) {
    let __promise = {
        let __p: *mut Promise_void_ = Box::leak(Box::new(<Promise_void_>::zero_init()));
        Promise_void_::constructor_1(__p);
        __p
    };
    let __frame = ::libcc2rs::coroutine::Handle::create((__promise) as *mut ::libc::c_void);
    Promise_void_::get_return_object(LvalueRef::bind(&raw mut (*__promise)), __return);
    ::libcc2rs::coroutine::start(&__frame, {
        async move {
            unsafe {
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
                    temporary!(__tmp_33: std_suspend_always = ZeroInitialization::zero_init());
                    {
                        let __awaiter_10: *mut std_suspend_always = temporary!(
                            __tmp_33 = PromiseBase::initial_suspend(LvalueRef::bind(
                                &raw mut (*__promise).__base
                            ),)
                        );
                        if !(std_suspend_always::await_ready(LvalueRef::bind(
                            &raw const (*__awaiter_10),
                        ))) {
                            let __await_suspend = {
                                move || unsafe {
                                    {
                                        temporary!(__tmp_34: std_coroutine_handle_Promise_void__ = ZeroInitialization::zero_init());
                                        std_suspend_always::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_10 ) ) , std_coroutine_handle_Promise_void__::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_34 = std_coroutine_handle_Promise_void__::from_address ( __frame , ) ) ) ) ) , ) , )
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                        }
                        std_suspend_always::await_resume(LvalueRef::bind(
                            &raw const (*__awaiter_10),
                        ))
                    }
                };
                let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { unsafe { { object!(s,  Vec<libc::c_char>  , |s| { temporary!(__tmp_38: Vec<libc::c_char> = ZeroInitialization::zero_init());temporary!(__tmp_37: Log = ZeroInitialization::zero_init());temporary!(__tmp_39: Vec<libc::c_char> = ZeroInitialization::zero_init());temporary!(__tmp_36: Task_std_basic_string_char__std_char_traits_char___std_allocator_char___ = ZeroInitialization::zero_init());temporary!(__tmp_35: Task_std_basic_string_char___Awaiter = ZeroInitialization::zero_init());{ let __awaiter_11: *mut Task_std_basic_string_char___Awaiter  = temporary!(__tmp_35 = Task_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_co_await ( RvalueRef::bind(&mut ( * (temporary!(__tmp_36,   { temporary!(__tmp_37, Log::constructor_1(&raw mut __tmp_37, ParameterObject::bind(temporary!(__tmp_38 = std::slice::from_raw_parts( c"bob" .as_ptr()  , (0..).take_while(|&i| *(c"bob" .as_ptr() ).add(i) != 0).count() + 1).to_vec() )) ) ); temporary!(__tmp_39 = std::slice::from_raw_parts( c"hi" .as_ptr()  , (0..).take_while(|&i| *(c"hi" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ); greet_5 ( &raw mut __tmp_36 , ParameterObject::bind(& mut __tmp_37) , LvalueRef ::bind ( & mut __tmp_39 ) , ) }   ) ) ) ) , ) ) ;if !(Task_std_basic_string_char___Awaiter::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_11 ) ) , ) ){ let __await_suspend = {  move || unsafe { ::libcc2rs::coroutine::Resumption::Transfer({ temporary!(__tmp_41: std_coroutine_handle_Promise_void__ = ZeroInitialization::zero_init());temporary!(__tmp_40: std_coroutine_handle_void_ = ZeroInitialization::zero_init());std_coroutine_handle_void_::address ( LvalueRef::bind(& ( * (temporary!(__tmp_40 = Task_std_basic_string_char___Awaiter::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_11 ) ) , std_coroutine_handle_Promise_void__::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_41 = std_coroutine_handle_Promise_void__::from_address ( __frame , ) ) ) ) ) , ) , ) ) ) ) ) , ) } ) } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Task_std_basic_string_char___Awaiter::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_11 ) ) , s , ) }  }); ;
;
libc:: printf ( c"%s\n" .as_ptr() as *const libc::c_char ,   (s ).as_ptr()   , ) ;
{ temporary!(__tmp_45: Task_int_ = ZeroInitialization::zero_init());temporary!(__tmp_44: Task_int__Awaiter = ZeroInitialization::zero_init());temporary!(__tmp_49: Task_int_ = ZeroInitialization::zero_init());temporary!(__tmp_48: Task_int__Awaiter = ZeroInitialization::zero_init());temporary!(__tmp_43: Task_int_ = ZeroInitialization::zero_init());temporary!(__tmp_42: Task_int__Awaiter = ZeroInitialization::zero_init());libc:: printf ( c"%d\n" .as_ptr() as *const libc::c_char ,   { let __awaiter_12: *mut Task_int__Awaiter  = temporary!(__tmp_42 = Task_int_ :: operator_co_await ( RvalueRef::bind(&mut ( * (temporary!(__tmp_43,   { let _a: i32  = { let __awaiter_13: *mut Task_int__Awaiter  = temporary!(__tmp_44 = Task_int_ :: operator_co_await ( RvalueRef::bind(&mut ( * (temporary!(__tmp_45, add_4 ( &raw mut __tmp_45 , 1 , 2 , ) ) ) ) ) , ) ) ;if !(Task_int__Awaiter::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_13 ) ) , ) ){ let __await_suspend = {  move || unsafe { ::libcc2rs::coroutine::Resumption::Transfer({ temporary!(__tmp_47: std_coroutine_handle_Promise_void__ = ZeroInitialization::zero_init());temporary!(__tmp_46: std_coroutine_handle_void_ = ZeroInitialization::zero_init());std_coroutine_handle_void_::address ( LvalueRef::bind(& ( * (temporary!(__tmp_46 = Task_int__Awaiter::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_13 ) ) , std_coroutine_handle_Promise_void__::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_47 = std_coroutine_handle_Promise_void__::from_address ( __frame , ) ) ) ) ) , ) , ) ) ) ) ) , ) } ) } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Task_int__Awaiter::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_13 ) ) , ) } ; let _b: i32  = { let __awaiter_14: *mut Task_int__Awaiter  = temporary!(__tmp_48 = Task_int_ :: operator_co_await ( RvalueRef::bind(&mut ( * (temporary!(__tmp_49, add_4 ( &raw mut __tmp_49 , 3 , 4 , ) ) ) ) ) , ) ) ;if !(Task_int__Awaiter::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_14 ) ) , ) ){ let __await_suspend = {  move || unsafe { ::libcc2rs::coroutine::Resumption::Transfer({ temporary!(__tmp_51: std_coroutine_handle_Promise_void__ = ZeroInitialization::zero_init());temporary!(__tmp_50: std_coroutine_handle_void_ = ZeroInitialization::zero_init());std_coroutine_handle_void_::address ( LvalueRef::bind(& ( * (temporary!(__tmp_50 = Task_int__Awaiter::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_14 ) ) , std_coroutine_handle_Promise_void__::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_51 = std_coroutine_handle_Promise_void__::from_address ( __frame , ) ) ) ) ) , ) , ) ) ) ) ) , ) } ) } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Task_int__Awaiter::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_14 ) ) , ) } ; add_4 ( &raw mut __tmp_43 , _a , _b , ) }   ) ) ) ) , ) ) ;if !(Task_int__Awaiter::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_12 ) ) , ) ){ let __await_suspend = {  move || unsafe { ::libcc2rs::coroutine::Resumption::Transfer({ temporary!(__tmp_53: std_coroutine_handle_Promise_void__ = ZeroInitialization::zero_init());temporary!(__tmp_52: std_coroutine_handle_void_ = ZeroInitialization::zero_init());std_coroutine_handle_void_::address ( LvalueRef::bind(& ( * (temporary!(__tmp_52 = Task_int__Awaiter::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_12 ) ) , std_coroutine_handle_Promise_void__::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_53 = std_coroutine_handle_Promise_void__::from_address ( __frame , ) ) ) ) ) , ) , ) ) ) ) ) , ) } ) } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Task_int__Awaiter::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_12 ) ) , ) }   , ) } ;
{ temporary!(__tmp_55: Task_int_ = ZeroInitialization::zero_init());temporary!(__tmp_54: Task_int__Awaiter = ZeroInitialization::zero_init());libc:: printf ( c"sum %d\n" .as_ptr() as *const libc::c_char ,   { let __awaiter_15: *mut Task_int__Awaiter  = temporary!(__tmp_54 = Task_int_ :: operator_co_await ( RvalueRef::bind(&mut ( * (temporary!(__tmp_55, sum_7 ( &raw mut __tmp_55 , ) ) ) ) ) , ) ) ;if !(Task_int__Awaiter::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_15 ) ) , ) ){ let __await_suspend = {  move || unsafe { ::libcc2rs::coroutine::Resumption::Transfer({ temporary!(__tmp_57: std_coroutine_handle_Promise_void__ = ZeroInitialization::zero_init());temporary!(__tmp_56: std_coroutine_handle_void_ = ZeroInitialization::zero_init());std_coroutine_handle_void_::address ( LvalueRef::bind(& ( * (temporary!(__tmp_56 = Task_int__Awaiter::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_15 ) ) , std_coroutine_handle_Promise_void__::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_57 = std_coroutine_handle_Promise_void__::from_address ( __frame , ) ) ) ) ) , ) , ) ) ) ) ) , ) } ) } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Task_int__Awaiter::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_15 ) ) , ) }   , ) } ;
{ temporary!(__tmp_59: Task_int_ = ZeroInitialization::zero_init());temporary!(__tmp_58: Task_int__Awaiter = ZeroInitialization::zero_init());{ let __awaiter_16: *mut Task_int__Awaiter  = temporary!(__tmp_58 = Task_int_ :: operator_co_await ( RvalueRef::bind(&mut ( * (temporary!(__tmp_59, fail_6 ( &raw mut __tmp_59 , 7 , ) ) ) ) ) , ) ) ;if !(Task_int__Awaiter::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_16 ) ) , ) ){ let __await_suspend = {  move || unsafe { ::libcc2rs::coroutine::Resumption::Transfer({ temporary!(__tmp_61: std_coroutine_handle_Promise_void__ = ZeroInitialization::zero_init());temporary!(__tmp_60: std_coroutine_handle_void_ = ZeroInitialization::zero_init());std_coroutine_handle_void_::address ( LvalueRef::bind(& ( * (temporary!(__tmp_60 = Task_int__Awaiter::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_16 ) ) , std_coroutine_handle_Promise_void__::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_61 = std_coroutine_handle_Promise_void__::from_address ( __frame , ) ) ) ) ) , ) , ) ) ) ) ) , ) } ) } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Task_int__Awaiter::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_16 ) ) , ) } } ;
} Promise_void_::return_void ( LvalueRef::bind(&raw mut ( * __promise ) ) , ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
; ::libcc2rs::Flow::Next } }).await;
                if let Err(__caught) = __result {
                    ::libcc2rs::coroutine::unhandled(&__frame, __caught, || unsafe {
                        PromiseBase::unhandled_exception(LvalueRef::bind(
                            &raw mut (*__promise).__base,
                        ));
                    })
                    .await;
                }
                {
                    temporary!(__tmp_62: PromiseBase_Final = ZeroInitialization::zero_init());
                    {
                        let __awaiter_17: *mut PromiseBase_Final = temporary!(
                            __tmp_62 = PromiseBase::final_suspend(LvalueRef::bind(
                                &raw mut (*__promise).__base
                            ),)
                        );
                        if !(PromiseBase_Final::await_ready(LvalueRef::bind(
                            &raw mut (*__awaiter_17),
                        ))) {
                            let __await_suspend = {
                                move || unsafe {
                                    ::libcc2rs::coroutine::Resumption::Transfer({
                                        temporary!(__tmp_63: std_coroutine_handle_void_ = ZeroInitialization::zero_init());
                                        std_coroutine_handle_void_::address ( LvalueRef::bind(& ( * (temporary!(__tmp_63 = PromiseBase_Final::await_suspend_2_struct_Promise_void_ ( LvalueRef::bind(&raw mut ( * __awaiter_17 ) ) , std_coroutine_handle_Promise_void__::from_address ( __frame , ) , ) ) ) ) ) , )
                                    })
                                }
                            };
                            ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend).await;
                        }
                        PromiseBase_Final::await_resume(LvalueRef::bind(&raw mut (*__awaiter_17)))
                    }
                };
            }
        }
    });
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    match ::libcc2rs::catch::<()>(&["St13runtime_error"], || unsafe {
        {
            temporary!(__tmp_64: Task_void_ = ZeroInitialization::zero_init());
            Task_void_::get(LvalueRef::bind(
                &mut (*(temporary!(__tmp_64, all_8(&raw mut __tmp_64,)))),
            ))
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_runtime_error>("St13runtime_error") {
                let e: *mut std_runtime_error = __thrown;
                libc::printf(
                    c"main %s\n".as_ptr() as *const libc::c_char,
                    std_runtime_error::what_virtual(LvalueRef::bind(&raw const (*e))),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    {
        object!(
            t,
            Task_std_basic_string_char__std_char_traits_char___std_allocator_char___,
            |t| {
                temporary!(__tmp_66: Vec<libc::c_char> = ZeroInitialization::zero_init());
                temporary!(__tmp_65: Log = ZeroInitialization::zero_init());
                temporary!(__tmp_67: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_65,
                        Log::constructor_1(
                            &raw mut __tmp_65,
                            ParameterObject::bind(temporary!(
                                __tmp_66 = std::slice::from_raw_parts(
                                    c"unused".as_ptr(),
                                    (0..)
                                        .take_while(|&i| *(c"unused".as_ptr()).add(i) != 0)
                                        .count()
                                        + 1
                                )
                                .to_vec()
                            ))
                        )
                    );
                    temporary!(
                        __tmp_67 = std::slice::from_raw_parts(
                            c"x".as_ptr(),
                            (0..).take_while(|&i| *(c"x".as_ptr()).add(i) != 0).count() + 1
                        )
                        .to_vec()
                    );
                    greet_5(
                        t,
                        ParameterObject::bind(&mut __tmp_65),
                        LvalueRef::bind(&mut __tmp_67),
                    )
                }
            }
        );
    }
    let mut n: i64 = 0_i64;
    let mut many: FnPtr<fn(*mut Task_long_, i64)> = FnPtr::<fn(*mut Task_long_, i64)>::new(
        |__return: *mut Task_long_, mut count: i64| unsafe {
            let __promise = {
                let __p: *mut Promise_long_ = Box::leak(Box::new(<Promise_long_>::zero_init()));
                Promise_long_::constructor_1(__p);
                __p
            };
            let __frame = ::libcc2rs::coroutine::Handle::create((__promise) as *mut ::libc::c_void);
            Promise_long_::get_return_object(LvalueRef::bind(&raw mut (*__promise)), __return);
            ::libcc2rs::coroutine::start(&__frame, {
                async move {
                    unsafe {
                        let _ = &count;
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
                            temporary!(__tmp_68: std_suspend_always = ZeroInitialization::zero_init());
                            {
                                let __awaiter_18: *mut std_suspend_always = temporary!(
                                    __tmp_68 = PromiseBase::initial_suspend(LvalueRef::bind(
                                        &raw mut (*__promise).__base
                                    ),)
                                );
                                if !(std_suspend_always::await_ready(LvalueRef::bind(
                                    &raw const (*__awaiter_18),
                                ))) {
                                    let __await_suspend = {
                                        move || unsafe {
                                            {
                                                temporary!(__tmp_69: std_coroutine_handle_Promise_long__ = ZeroInitialization::zero_init());
                                                std_suspend_always::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_18 ) ) , std_coroutine_handle_Promise_long__::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_69 = std_coroutine_handle_Promise_long__::from_address ( __frame , ) ) ) ) ) , ) , )
                                            };
                                            ::libcc2rs::coroutine::Resumption::Suspend
                                        }
                                    };
                                    ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                                }
                                std_suspend_always::await_resume(LvalueRef::bind(
                                    &raw const (*__awaiter_18),
                                ))
                            }
                        };
                        let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { unsafe { { let mut r : i64 = 0_i64 ;
;
;
{ let mut i : i64 = 0_i64 ;
;
;
'loop_: while   ( i ) < ( count )   { 'for_body: { { temporary!(__tmp_71: Task_int_ = ZeroInitialization::zero_init());temporary!(__tmp_70: Task_int__Awaiter = ZeroInitialization::zero_init());r +=   { let __awaiter_19: *mut Task_int__Awaiter  = temporary!(__tmp_70 = Task_int_ :: operator_co_await ( RvalueRef::bind(&mut ( * (temporary!(__tmp_71, add_4 ( &raw mut __tmp_71 ,   i as i32   , 1 , ) ) ) ) ) , ) ) ;if !(Task_int__Awaiter::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_19 ) ) , ) ){ let __await_suspend = {  move || unsafe { ::libcc2rs::coroutine::Resumption::Transfer({ temporary!(__tmp_73: std_coroutine_handle_Promise_long__ = ZeroInitialization::zero_init());temporary!(__tmp_72: std_coroutine_handle_void_ = ZeroInitialization::zero_init());std_coroutine_handle_void_::address ( LvalueRef::bind(& ( * (temporary!(__tmp_72 = Task_int__Awaiter::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_19 ) ) , std_coroutine_handle_Promise_long__::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_73 = std_coroutine_handle_Promise_long__::from_address ( __frame , ) ) ) ) ) , ) , ) ) ) ) ) , ) } ) } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Task_int__Awaiter::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_19 ) ) , ) } as i64   } ;
} i .prefix_inc() ;
} } Promise_long_::return_value_2_long ( LvalueRef::bind(&raw mut ( * __promise ) ) , RvalueRef ::bind ( & mut r ) , ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
} ; ::libcc2rs::Flow::Next } }).await;
                        if let Err(__caught) = __result {
                            ::libcc2rs::coroutine::unhandled(&__frame, __caught, || unsafe {
                                PromiseBase::unhandled_exception(LvalueRef::bind(
                                    &raw mut (*__promise).__base,
                                ));
                            })
                            .await;
                        }
                        {
                            temporary!(__tmp_74: PromiseBase_Final = ZeroInitialization::zero_init());
                            {
                                let __awaiter_20: *mut PromiseBase_Final = temporary!(
                                    __tmp_74 = PromiseBase::final_suspend(LvalueRef::bind(
                                        &raw mut (*__promise).__base
                                    ),)
                                );
                                if !(PromiseBase_Final::await_ready(LvalueRef::bind(
                                    &raw mut (*__awaiter_20),
                                ))) {
                                    let __await_suspend = {
                                        move || unsafe {
                                            ::libcc2rs::coroutine::Resumption::Transfer({
                                                temporary!(__tmp_75: std_coroutine_handle_void_ = ZeroInitialization::zero_init());
                                                std_coroutine_handle_void_::address ( LvalueRef::bind(& ( * (temporary!(__tmp_75 = PromiseBase_Final::await_suspend_2_struct_Promise_long_ ( LvalueRef::bind(&raw mut ( * __awaiter_20 ) ) , std_coroutine_handle_Promise_long__::from_address ( __frame , ) , ) ) ) ) ) , )
                                            })
                                        }
                                    };
                                    ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend)
                                        .await;
                                }
                                PromiseBase_Final::await_resume(LvalueRef::bind(
                                    &raw mut (*__awaiter_20),
                                ))
                            }
                        };
                    }
                }
            });
        },
    );
    {
        temporary!(__tmp_76: Task_long_ = ZeroInitialization::zero_init());
        libc::printf(
            c"%ld\n".as_ptr() as *const libc::c_char,
            Task_long_::get(LvalueRef::bind(
                &mut (*(temporary!(__tmp_76, many.call(&raw mut __tmp_76, 20000_i64,)))),
            )),
        )
    };
    0
}
pub unsafe fn current_new_handler_9() -> LvalueRef<Option<unsafe fn()>> {
    return LvalueRef::bind(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut handler_10)));
}
pub unsafe fn get_new_handler_11() -> Option<unsafe fn()> {
    let _noexcept = ::libcc2rs::NoExcept::new();
    return *((current_new_handler_9()).as_ptr() as *mut Option<unsafe fn()>);
}
static mut handler_10: std::cell::LazyCell<Option<unsafe fn()>> =
    std::cell::LazyCell::new(|| unsafe { None });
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
        let mut handler: Option<unsafe fn()> = get_new_handler_11();
        if (handler).is_none() {
            throwing___throw_bad_alloc_12();
        }
        (handler).unwrap()();
    }
    panic!("ub: non-void function does not return a value")
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_index_0);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_noop_promise_1);
}
