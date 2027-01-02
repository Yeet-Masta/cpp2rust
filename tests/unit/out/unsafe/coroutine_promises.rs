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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_allocator_arg_t {
    __empty: EmptyObject,
}
impl std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub unsafe fn constructor_2_1(this: *mut Self, mut tag: std___cpp2rust_elements_tag , first: RvalueRef<i32 >, rest: *const [ libc::c_char ; 5] , ) { let first =  first.as_ptr() as *mut i32  ; std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_2_1(&raw mut (*this).__base, tag , rest ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).element).write(  * first   ); } }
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
impl std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub unsafe fn constructor_2_1(this: *mut Self, mut _a0: std___cpp2rust_elements_tag , first: *const [ libc::c_char ; 5] , ) { _ = <std___cpp2rust_tuple_elements_2_ >::default() ; (&raw mut (*this).element).write({ let mut __tmp_0 = { ( * first ) .as_ptr()  }; std::slice::from_raw_parts( __tmp_0  , (0..).take_while(|&i| *(__tmp_0 ).add(i) != 0).count() + 1).to_vec() } ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).element));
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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_elements_tag {
    __empty: EmptyObject,
}
pub unsafe fn __cpp2rust_element_1(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
) -> LvalueRef<i32> {
    let elements =  elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_2(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
) -> LvalueRef<Vec<libc::c_char>> {
    let elements =  elements.as_ptr() as *mut std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
    return LvalueRef::bind(&mut (*elements).element);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_convert_tag {
    __empty: EmptyObject,
}
impl std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        values_0: RvalueRef<i32>,
        values_1: *const [libc::c_char; 5],
    ) {
        let values_0 = values_0.as_ptr() as *mut i32;
        std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_2_1(&raw mut (*this).__elements, <std___cpp2rust_elements_tag >::default() , RvalueRef::bind(values_0 ), values_1 ) ;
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
}
pub unsafe fn get_3(
    t: RvalueRef<
        std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___,
    >,
) -> RvalueRef<i32> {
    let t = t.as_ptr()
        as *mut std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___;
    return RvalueRef::bind(
        (__cpp2rust_element_1(LvalueRef::bind(&mut (*t).__elements))).as_ptr() as *mut i32,
    );
}
pub unsafe fn get_4(
    t: RvalueRef<
        std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___,
    >,
) -> RvalueRef<Vec<libc::c_char>> {
    let t = t.as_ptr()
        as *mut std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___;
    return RvalueRef::bind(
        (__cpp2rust_element_2(LvalueRef::bind(&mut (*t).__elements.__base))).as_ptr()
            as *mut Vec<libc::c_char>,
    );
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
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut __cpp2rust_noop_promise_5)),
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
pub struct std_coroutine_handle_Job_promise_type_ {
    address_: *mut ::libc::c_void,
}
impl std_coroutine_handle_Job_promise_type_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn from_address(
        mut address: *mut ::libc::c_void,
    ) -> std_coroutine_handle_Job_promise_type_ {
        let mut result: std_coroutine_handle_Job_promise_type_ =
            <std_coroutine_handle_Job_promise_type_>::default();
        result.address_ = address;
        return result;
    }
    pub unsafe fn to_std_coroutine_handle_void_(
        this: LvalueRef<Const<Self>>,
    ) -> std_coroutine_handle_void_ {
        let this = this.as_ptr() as *const std_coroutine_handle_Job_promise_type_;
        return std_coroutine_handle_void_::from_address((*this).address_);
    }
}
impl Default for std_coroutine_handle_Job_promise_type_ {
    fn default() -> Self {
        unsafe {
            std_coroutine_handle_Job_promise_type_ {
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
pub struct std_coroutine_handle_ChanTask_promise_type_ {
    address_: *mut ::libc::c_void,
}
impl std_coroutine_handle_ChanTask_promise_type_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn from_promise(
        promise: LvalueRef<ChanTask_promise_type>,
    ) -> std_coroutine_handle_ChanTask_promise_type_ {
        let promise = promise.as_ptr() as *mut ChanTask_promise_type;
        return std_coroutine_handle_ChanTask_promise_type_::from_address(
            <*mut ::libc::c_void as libcc2rs::coroutine::Handle>::from_promise(
                (promise) as *mut ::libc::c_void,
            ),
        );
    }
    pub unsafe fn from_address(
        mut address: *mut ::libc::c_void,
    ) -> std_coroutine_handle_ChanTask_promise_type_ {
        let mut result: std_coroutine_handle_ChanTask_promise_type_ =
            <std_coroutine_handle_ChanTask_promise_type_>::default();
        result.address_ = address;
        return result;
    }
    pub unsafe fn to_std_coroutine_handle_void_(
        this: LvalueRef<Const<Self>>,
    ) -> std_coroutine_handle_void_ {
        let this = this.as_ptr() as *const std_coroutine_handle_ChanTask_promise_type_;
        return std_coroutine_handle_void_::from_address((*this).address_);
    }
    pub unsafe fn done(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_coroutine_handle_ChanTask_promise_type_;
        return libcc2rs::coroutine::done((*this).address_);
    }
    pub unsafe fn resume(this: LvalueRef<Const<Self>>) {
        let this = this.as_ptr() as *const std_coroutine_handle_ChanTask_promise_type_;
        libcc2rs::coroutine::resume((*this).address_);
    }
    pub unsafe fn destroy(this: LvalueRef<Const<Self>>) {
        let this = this.as_ptr() as *const std_coroutine_handle_ChanTask_promise_type_;
        libcc2rs::coroutine::destroy((*this).address_);
    }
    pub unsafe fn promise(this: LvalueRef<Const<Self>>) -> LvalueRef<ChanTask_promise_type> {
        let this = this.as_ptr() as *const std_coroutine_handle_ChanTask_promise_type_;
        return LvalueRef::bind(
            &mut (*((libcc2rs::coroutine::promise((*this).address_))
                as *mut ChanTask_promise_type)),
        );
    }
}
impl Default for std_coroutine_handle_ChanTask_promise_type_ {
    fn default() -> Self {
        unsafe {
            std_coroutine_handle_ChanTask_promise_type_ {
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
pub struct std_coroutine_handle_SymTask_promise_type_ {
    address_: *mut ::libc::c_void,
}
impl std_coroutine_handle_SymTask_promise_type_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn from_promise(
        promise: LvalueRef<SymTask_promise_type>,
    ) -> std_coroutine_handle_SymTask_promise_type_ {
        let promise = promise.as_ptr() as *mut SymTask_promise_type;
        return std_coroutine_handle_SymTask_promise_type_::from_address(
            <*mut ::libc::c_void as libcc2rs::coroutine::Handle>::from_promise(
                (promise) as *mut ::libc::c_void,
            ),
        );
    }
    pub unsafe fn address(this: LvalueRef<Const<Self>>) -> *mut ::libc::c_void {
        let this = this.as_ptr() as *const std_coroutine_handle_SymTask_promise_type_;
        return (*this).address_;
    }
    pub unsafe fn from_address(
        mut address: *mut ::libc::c_void,
    ) -> std_coroutine_handle_SymTask_promise_type_ {
        let mut result: std_coroutine_handle_SymTask_promise_type_ =
            <std_coroutine_handle_SymTask_promise_type_>::default();
        result.address_ = address;
        return result;
    }
    pub unsafe fn to_std_coroutine_handle_void_(
        this: LvalueRef<Const<Self>>,
    ) -> std_coroutine_handle_void_ {
        let this = this.as_ptr() as *const std_coroutine_handle_SymTask_promise_type_;
        return std_coroutine_handle_void_::from_address((*this).address_);
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_coroutine_handle_SymTask_promise_type_;
        return !(((*this).address_).is_null());
    }
    pub unsafe fn resume(this: LvalueRef<Const<Self>>) {
        let this = this.as_ptr() as *const std_coroutine_handle_SymTask_promise_type_;
        libcc2rs::coroutine::resume((*this).address_);
    }
    pub unsafe fn destroy(this: LvalueRef<Const<Self>>) {
        let this = this.as_ptr() as *const std_coroutine_handle_SymTask_promise_type_;
        libcc2rs::coroutine::destroy((*this).address_);
    }
    pub unsafe fn promise(this: LvalueRef<Const<Self>>) -> LvalueRef<SymTask_promise_type> {
        let this = this.as_ptr() as *const std_coroutine_handle_SymTask_promise_type_;
        return LvalueRef::bind(
            &mut (*((libcc2rs::coroutine::promise((*this).address_)) as *mut SymTask_promise_type)),
        );
    }
}
impl Default for std_coroutine_handle_SymTask_promise_type_ {
    fn default() -> Self {
        unsafe {
            std_coroutine_handle_SymTask_promise_type_ {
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
pub static mut __cpp2rust_noop_promise_5: std::cell::LazyCell<std_noop_coroutine_promise> =
    std::cell::LazyCell::new(|| unsafe { <std_noop_coroutine_promise>::default() });
pub unsafe fn noop_coroutine_6() -> std_coroutine_handle_std_noop_coroutine_promise_ {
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
pub static mut ready_7: std::cell::LazyCell<CxxVector<std_coroutine_handle_void_>> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: CxxVector<std_coroutine_handle_void_> = {
                let mut __v: CxxVector<std_coroutine_handle_void_> =
                    ZeroInitialization::zero_init();
                Constructor::construct(&raw mut __v, ());
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    std::cell::LazyCell::force_mut(&mut *&raw mut ready_7),
                ))
            });
            __static
        }
    });
pub unsafe fn drain_8() {
    'loop_: while !((*std::cell::LazyCell::force_mut(&mut *&raw mut ready_7)).empty()) {
        object!(q, CxxVector<std_coroutine_handle_void_>, |q| {
            temporary!(__tmp_1: CxxVector<std_coroutine_handle_void_> = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_1, Constructor::construct(&raw mut __tmp_1, ()));
                exchange_9(
                    q,
                    LvalueRef::bind(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ready_7))),
                    RvalueRef::bind(&mut __tmp_1),
                )
            }
        });
        {
            let mut __begin2: RandomAccessIterator<std_coroutine_handle_void_> = (q).begin();
            let mut __end2: RandomAccessIterator<std_coroutine_handle_void_> = (q).end();
            'loop_: for _ in Iterator::new(
                (&mut __begin2).bind_lvalue(),
                (&mut __end2).bind_lvalue_const(),
            ) {
                let mut h: std_coroutine_handle_void_ =
                    *((Indirection::indirection((&mut __begin2).bind_lvalue_const())).as_ptr()
                        as *mut std_coroutine_handle_void_);
                std_coroutine_handle_void_::resume(LvalueRef::bind(&raw const h));
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Tick {
    pub v: i32,
}
impl Tick {
    pub unsafe fn await_ready(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const Tick;
        return false;
    }
    pub unsafe fn await_suspend(this: LvalueRef<Const<Self>>, mut h: std_coroutine_handle_void_) {
        let this = this.as_ptr() as *const Tick;
        CxxVector::push_back(
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ready_7))).bind_lvalue(),
            h,
        );
    }
    pub unsafe fn await_resume(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const Tick;
        return (*this).v;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Tick {
    fn default() -> Self {
        unsafe { Tick { v: 0 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct Noisy {
    pub n: *const libc::c_char,
}
impl Noisy {
    pub unsafe fn constructor_1(this: *mut Self, mut n: *const libc::c_char) {
        (&raw mut (*this).n).write(n);
        libc::printf(c"+%s ".as_ptr() as *const libc::c_char, n);
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<Noisy>>) {
        let o = o.as_ptr() as *const Noisy;
        (&raw mut (*this).n).write((*o).n);
        libc::printf(c"c%s ".as_ptr() as *const libc::c_char, (*this).n);
    }
    pub unsafe fn constructor_3(this: *mut Self, o: RvalueRef<Noisy>) {
        let o = o.as_ptr() as *mut Noisy;
        (&raw mut (*this).n).write((*o).n);
        libc::printf(c"m%s ".as_ptr() as *const libc::c_char, (*this).n);
    }
}
impl Destructible for Noisy {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut Noisy;
        libc::printf(c"-%s ".as_ptr() as *const libc::c_char, (*this).n);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Job_promise_type {
    __empty: EmptyObject,
}
impl Job_promise_type {
    pub unsafe fn operator_new(mut n: usize) -> *mut ::libc::c_void {
        return c_malloc(n);
    }
    pub unsafe fn operator_delete(mut p: *mut ::libc::c_void) {
        c_free(p);
    }
    pub unsafe fn get_return_object_on_allocation_failure() -> Job {
        return <Job>::default();
    }
    pub unsafe fn get_return_object(this: LvalueRef<Self>) -> Job {
        let this = this.as_ptr() as *mut Job_promise_type;
        return <Job>::default();
    }
    pub unsafe fn initial_suspend(this: LvalueRef<Self>) -> std_suspend_never {
        let this = this.as_ptr() as *mut Job_promise_type;
        return <std_suspend_never>::default();
    }
    pub unsafe fn final_suspend(this: LvalueRef<Self>) -> std_suspend_never {
        let this = this.as_ptr() as *mut Job_promise_type;
        return <std_suspend_never>::default();
    }
    pub unsafe fn return_void(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Job_promise_type;
    }
    pub unsafe fn unhandled_exception(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Job_promise_type;
        libcc2rs::terminate();
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Job {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Shared {
    pub x: i32,
    pub s: Vec<libc::c_char>,
    pub v: CxxVector<i32>,
}
impl Shared {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Shared>) {
        let _a0 = _a0.as_ptr() as *mut Shared;
        (&raw mut (*this).x).write((*_a0).x);
        (&raw mut (*this).s).write(std::mem::replace(&mut (*_a0).s, vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).s));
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
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).x).write(0);
        (&raw mut (*this).s).write(vec![0]);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).s));
            }
        });
        Constructor::construct(
            &raw mut (*this).v,
            (
                (&mut (CxxInitializerList::new(&mut ([1, 2]) as *const i32, 2)))
                    .bind_parameter_object(),
            ),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).v));
            }
        });
    }
}
pub unsafe fn add_10(s: LvalueRef<Shared>, mut n: i32) -> Job {
    let s = s.as_ptr() as *mut Shared;
    let __promise = Box::leak(Box::<Job_promise_type>::new(<Job_promise_type>::default()))
        as *mut Job_promise_type;
    let __frame = ::libcc2rs::coroutine::Handle::create((__promise) as *mut ::libc::c_void);
    let __object = Job_promise_type::get_return_object(LvalueRef::bind(&raw mut (*__promise)));
    ::libcc2rs::coroutine::start(&__frame, {
        async move {
            unsafe {
                let _ = &s;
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
                    temporary!(__tmp_2: std_suspend_never = ZeroInitialization::zero_init());
                    {
                        let __awaiter_0: *mut std_suspend_never = temporary!(
                            __tmp_2 = Job_promise_type::initial_suspend(LvalueRef::bind(
                                &raw mut (*__promise)
                            ),)
                        );
                        if !(std_suspend_never::await_ready(LvalueRef::bind(
                            &raw const (*__awaiter_0),
                        ))) {
                            let __await_suspend = {
                                move || unsafe {
                                    {
                                        temporary!(__tmp_3: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());
                                        std_suspend_never::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_0 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_3 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , )
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                        }
                        std_suspend_never::await_resume(LvalueRef::bind(&raw const (*__awaiter_0)))
                    }
                };
                let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { unsafe { { { temporary!(__tmp_4: Tick = ZeroInitialization::zero_init());( * s ) . x += { let __awaiter_1: *mut Tick  = temporary!(__tmp_4 = Tick { v : n , } ) ;if !(Tick::await_ready ( LvalueRef::bind(&raw const ( * __awaiter_1 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_5: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());Tick::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_1 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_5 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Tick::await_resume ( LvalueRef::bind(&raw const ( * __awaiter_1 ) ) , ) } } ;
{ temporary!(__tmp_9: Tick = ZeroInitialization::zero_init());temporary!(__tmp_7: Vec<libc::c_char> = ZeroInitialization::zero_init());match ( temporary!(__tmp_7 = { let mut __tmp_8 = { { let __awaiter_2: *mut Tick  = temporary!(__tmp_9 = Tick { v : n , } ) ;if !(Tick::await_ready ( LvalueRef::bind(&raw const ( * __awaiter_2 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_10: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());Tick::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_2 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_10 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Tick::await_resume ( LvalueRef::bind(&raw const ( * __awaiter_2 ) ) , ) }  }; i32::format_into( __tmp_8  , &mut std::fmt::NumBuffer::new()).bytes().map(|__b| __b as libc::c_char).chain([0]).collect::<Vec<_>>() } ) as *const Vec<libc::c_char>  ,) { (__tmp_6,) => { {(( * s ) . s ).append_chars((  * __tmp_6   ).chars());} } } } ;
{ temporary!(__tmp_11: Tick = ZeroInitialization::zero_init());(*(( * s ) . v ).element( 0_usize  )) += { let __awaiter_3: *mut Tick  = temporary!(__tmp_11 = Tick { v : n , } ) ;if !(Tick::await_ready ( LvalueRef::bind(&raw const ( * __awaiter_3 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_12: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());Tick::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_3 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_12 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Tick::await_resume ( LvalueRef::bind(&raw const ( * __awaiter_3 ) ) , ) } } ;
{ temporary!(__tmp_13: Tick = ZeroInitialization::zero_init());( * ((throwing_vector_at_11 ( LvalueRef ::bind ( & mut ( * s ) . v ) , 1_usize , ) ).as_ptr() as *mut i32 ) ) =   ( ( * s ) . x ) * ( { let __awaiter_4: *mut Tick  = temporary!(__tmp_13 = Tick { v : 1 , } ) ;if !(Tick::await_ready ( LvalueRef::bind(&raw const ( * __awaiter_4 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_14: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());Tick::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_4 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_14 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Tick::await_resume ( LvalueRef::bind(&raw const ( * __awaiter_4 ) ) , ) } )   } ;
{ temporary!(__tmp_16: Tick = ZeroInitialization::zero_init());{ let mut __tmp_15 = { { let __awaiter_5: *mut Tick  = temporary!(__tmp_16 = Tick { v : n , } ) ;if !(Tick::await_ready ( LvalueRef::bind(&raw const ( * __awaiter_5 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_17: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());Tick::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_5 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_17 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Tick::await_resume ( LvalueRef::bind(&raw const ( * __awaiter_5 ) ) , ) }  }; CxxVector::push_back((& mut ( * s ) . v ).bind_lvalue(),  __tmp_15  ) } } ;
} Job_promise_type::return_void ( LvalueRef::bind(&raw mut ( * __promise ) ) , ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
; ::libcc2rs::Flow::Next } }).await;
                if let Err(__caught) = __result {
                    ::libcc2rs::coroutine::unhandled(&__frame, __caught, || unsafe {
                        Job_promise_type::unhandled_exception(LvalueRef::bind(
                            &raw mut (*__promise),
                        ));
                    })
                    .await;
                }
                {
                    temporary!(__tmp_18: std_suspend_never = ZeroInitialization::zero_init());
                    {
                        let __awaiter_6: *mut std_suspend_never = temporary!(
                            __tmp_18 = Job_promise_type::final_suspend(LvalueRef::bind(
                                &raw mut (*__promise)
                            ),)
                        );
                        if !(std_suspend_never::await_ready(LvalueRef::bind(
                            &raw const (*__awaiter_6),
                        ))) {
                            let __await_suspend = {
                                move || unsafe {
                                    {
                                        temporary!(__tmp_19: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());
                                        std_suspend_never::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_6 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_19 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , )
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend).await;
                        }
                        std_suspend_never::await_resume(LvalueRef::bind(&raw const (*__awaiter_6)))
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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct ChanTask_promise_type_Echo {
    pub v: i32,
}
impl ChanTask_promise_type_Echo {
    pub unsafe fn await_ready(this: LvalueRef<Self>) -> bool {
        let this = this.as_ptr() as *mut ChanTask_promise_type_Echo;
        return true;
    }
    pub unsafe fn await_suspend(this: LvalueRef<Self>, mut _a0: std_coroutine_handle_void_) {
        let this = this.as_ptr() as *mut ChanTask_promise_type_Echo;
    }
    pub unsafe fn await_resume(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut ChanTask_promise_type_Echo;
        return ((*this).v) * (2);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct ChanTask_promise_type {
    pub c: *mut Chan,
    pub n: i32,
}
impl ChanTask_promise_type {
    pub unsafe fn constructor_1(this: *mut Self, c: LvalueRef<Chan>, mut n: i32) {
        let c = c.as_ptr() as *mut Chan;
        (&raw mut (*this).c).write(c);
        (&raw mut (*this).n).write(n);
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        c: LvalueRef<Chan>,
        mut n: i32,
        x: LvalueRef<Const<Noisy>>,
    ) {
        let c = c.as_ptr() as *mut Chan;
        let x = x.as_ptr() as *const Noisy;
        (&raw mut (*this).c).write(c);
        (&raw mut (*this).n).write(n);
        libc::printf(c"promise(%s) ".as_ptr() as *const libc::c_char, (*x).n);
    }
    pub unsafe fn get_return_object(this: LvalueRef<Self>) -> ChanTask {
        let this = this.as_ptr() as *mut ChanTask_promise_type;
        return ChanTask {
            h: std_coroutine_handle_ChanTask_promise_type_::from_promise(LvalueRef::bind(
                &mut (*this),
            )),
        };
    }
    pub unsafe fn initial_suspend(this: LvalueRef<Self>) -> std_suspend_always {
        let this = this.as_ptr() as *mut ChanTask_promise_type;
        return <std_suspend_always>::default();
    }
    pub unsafe fn final_suspend(this: LvalueRef<Self>) -> std_suspend_always {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut ChanTask_promise_type;
        libc::printf(c"final ".as_ptr() as *const libc::c_char);
        return <std_suspend_always>::default();
    }
    pub unsafe fn yield_value_6(
        this: LvalueRef<Self>,
        p: ParameterObject<(i32, *const libc::c_char)>,
    ) -> std_suspend_always {
        let p = p.as_ptr() as *mut (i32, *const libc::c_char);
        let this = this.as_ptr() as *mut ChanTask_promise_type;
        libc::printf(
            c"yield %d %s ".as_ptr() as *const libc::c_char,
            (*p).0,
            (*p).1,
        );
        return <std_suspend_always>::default();
    }
    pub unsafe fn yield_value_7(this: LvalueRef<Self>, mut v: i32) -> ChanTask_promise_type_Echo {
        let this = this.as_ptr() as *mut ChanTask_promise_type;
        return ChanTask_promise_type_Echo { v: v };
    }
    pub unsafe fn return_value(this: LvalueRef<Self>, p: ParameterObject<(i32, i32)>) {
        let p = p.as_ptr() as *mut (i32, i32);
        let this = this.as_ptr() as *mut ChanTask_promise_type;
        (*this).n = ((*p).0) * ((*p).1);
    }
    pub unsafe fn unhandled_exception(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut ChanTask_promise_type;
        libc::printf(c"unhandled ".as_ptr() as *const libc::c_char);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct ChanTask {
    pub h: std_coroutine_handle_ChanTask_promise_type_,
}
impl ChanTask {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for ChanTask {
    fn default() -> Self {
        unsafe {
            ChanTask {
                h: <std_coroutine_handle_ChanTask_promise_type_>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise, MoveAssignable)]
#[virtual_delete]
#[memberwise(copy_assign)]
pub struct Chan {
    pub __vptr: VPtr<Chan_VTable>,
    pub id: i32,
}
pub struct Chan_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut Chan, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut Chan),
    pub __destroy: unsafe fn(*mut Chan),
    pub run: unsafe fn(LvalueRef<Chan>, i32, ParameterObject<Noisy>) -> ChanTask,
}
impl Chan {
    const __VTABLE_0: Chan_VTable = Chan_VTable {
        __type: TypeInfo::of::<Chan>(c"4Chan"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = __this;
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        run: |__this, __a0, __a1| unsafe {
            Chan::run(LvalueRef::bind(__this.as_ptr() as *mut Chan), __a0, __a1)
        },
    };
    pub unsafe fn run_virtual(
        this: LvalueRef<Chan>,
        __a0: i32,
        __a1: ParameterObject<Noisy>,
    ) -> ChanTask {
        let __f = (*(this.as_ptr() as *mut Chan)).__vptr.get().run;
        __f(this, __a0, __a1)
    }
}
impl Chan {
    unsafe fn delete_virtual(__p: *mut Chan) {
        let __p = __p as *mut Chan;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Chan {
    unsafe fn destroy_virtual(this: LvalueRef<Chan>) {
        let __p = this.as_ptr() as *mut Chan;
        let __p = __p as *mut Chan;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Chan {
    pub unsafe fn run(this: LvalueRef<Self>, mut n: i32, x: ParameterObject<Noisy>) -> ChanTask {
        let x = x.as_ptr() as *mut Noisy;
        let this = this.as_ptr() as *mut Chan;
        let x = {
            let __p: *mut Noisy = Box::leak(Box::new(<Noisy>::zero_init()));
            Noisy::constructor_3(__p, RvalueRef::bind(x));
            __p
        };
        let __promise = {
            let __p: *mut ChanTask_promise_type =
                Box::leak(Box::new(<ChanTask_promise_type>::zero_init()));
            ChanTask_promise_type::constructor_2(
                __p,
                LvalueRef::bind(&mut (*this)),
                n,
                LvalueRef::bind(x),
            );
            __p
        };
        let __frame = ::libcc2rs::coroutine::Handle::create((__promise) as *mut ::libc::c_void);
        let __object =
            ChanTask_promise_type::get_return_object(LvalueRef::bind(&raw mut (*__promise)));
        ::libcc2rs::coroutine::start(&__frame, {
            async move {
                unsafe {
                    let _owned_x = ::libcc2rs::coroutine::OnDrop::new({
                        move || unsafe {
                            {
                                let __p = x;
                                if !__p.is_null() {
                                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                                    ::std::mem::drop(Box::from_raw(__p))
                                }
                            };
                        }
                    });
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
                        temporary!(__tmp_20: std_suspend_always = ZeroInitialization::zero_init());
                        {
                            let __awaiter_7: *mut std_suspend_always = temporary!(
                                __tmp_20 = ChanTask_promise_type::initial_suspend(LvalueRef::bind(
                                    &raw mut (*__promise)
                                ),)
                            );
                            if !(std_suspend_always::await_ready(LvalueRef::bind(
                                &raw const (*__awaiter_7),
                            ))) {
                                let __await_suspend = {
                                    move || unsafe {
                                        {
                                            temporary!(__tmp_21: std_coroutine_handle_ChanTask_promise_type_ = ZeroInitialization::zero_init());
                                            std_suspend_always::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_7 ) ) , std_coroutine_handle_ChanTask_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_21 = std_coroutine_handle_ChanTask_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , )
                                        };
                                        ::libcc2rs::coroutine::Resumption::Suspend
                                    }
                                };
                                ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                            }
                            std_suspend_always::await_resume(LvalueRef::bind(
                                &raw const (*__awaiter_7),
                            ))
                        }
                    };
                    let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { unsafe { { object!(local, Noisy::constructor_1(c"local" .as_ptr() )); ;
;
{ temporary!(__tmp_23: (i32, *const libc::c_char) = ZeroInitialization::zero_init());temporary!(__tmp_22: std_suspend_always = ZeroInitialization::zero_init());{ let __awaiter_8: *mut std_suspend_always  = temporary!(__tmp_22 =   { temporary!(__tmp_23 = ( n  ,  ( * x ) . n  ) ); ChanTask_promise_type::yield_value_6 ( LvalueRef::bind(&raw mut ( * __promise ) ) , ParameterObject::bind(& mut __tmp_23) , ) }   ) ;if !(std_suspend_always::await_ready ( LvalueRef::bind(&raw const ( * __awaiter_8 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_24: std_coroutine_handle_ChanTask_promise_type_ = ZeroInitialization::zero_init());std_suspend_always::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_8 ) ) , std_coroutine_handle_ChanTask_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_24 = std_coroutine_handle_ChanTask_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } std_suspend_always::await_resume ( LvalueRef::bind(&raw const ( * __awaiter_8 ) ) , ) } } ;
{ temporary!(__tmp_25: ChanTask_promise_type_Echo = ZeroInitialization::zero_init());( * this ) . id += { let __awaiter_9: *mut ChanTask_promise_type_Echo  = temporary!(__tmp_25 = ChanTask_promise_type::yield_value_7 ( LvalueRef::bind(&raw mut ( * __promise ) ) , 21 , ) ) ;if !(ChanTask_promise_type_Echo::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_9 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_26: std_coroutine_handle_ChanTask_promise_type_ = ZeroInitialization::zero_init());ChanTask_promise_type_Echo::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_9 ) ) , std_coroutine_handle_ChanTask_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_26 = std_coroutine_handle_ChanTask_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ChanTask_promise_type_Echo::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_9 ) ) , ) } } ;
{ temporary!(__tmp_27: (i32, i32) = ZeroInitialization::zero_init());  { temporary!(__tmp_27 = ( ( * this ) . id  ,  n  ) ); ChanTask_promise_type::return_value ( LvalueRef::bind(&raw mut ( * __promise ) ) , ParameterObject::bind(& mut __tmp_27) , ) }   } ;
return ::libcc2rs::Flow::Return ( () ) ;
;
} ; ::libcc2rs::Flow::Next } }).await;
                    if let Err(__caught) = __result {
                        ::libcc2rs::coroutine::unhandled(&__frame, __caught, || unsafe {
                            ChanTask_promise_type::unhandled_exception(LvalueRef::bind(
                                &raw mut (*__promise),
                            ));
                        })
                        .await;
                    }
                    {
                        temporary!(__tmp_28: std_suspend_always = ZeroInitialization::zero_init());
                        {
                            let __awaiter_10: *mut std_suspend_always = temporary!(
                                __tmp_28 = ChanTask_promise_type::final_suspend(LvalueRef::bind(
                                    &raw mut (*__promise)
                                ),)
                            );
                            if !(std_suspend_always::await_ready(LvalueRef::bind(
                                &raw const (*__awaiter_10),
                            ))) {
                                let __await_suspend = {
                                    move || unsafe {
                                        {
                                            temporary!(__tmp_29: std_coroutine_handle_ChanTask_promise_type_ = ZeroInitialization::zero_init());
                                            std_suspend_always::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_10 ) ) , std_coroutine_handle_ChanTask_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_29 = std_coroutine_handle_ChanTask_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , )
                                        };
                                        ::libcc2rs::coroutine::Resumption::Suspend
                                    }
                                };
                                ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend)
                                    .await;
                            }
                            std_suspend_always::await_resume(LvalueRef::bind(
                                &raw const (*__awaiter_10),
                            ))
                        }
                    };
                }
            }
        });
        __object
    }
    pub unsafe fn thrower(this: LvalueRef<Self>, mut n: i32) -> ChanTask {
        let this = this.as_ptr() as *mut Chan;
        let __promise = {
            let __p: *mut ChanTask_promise_type =
                Box::leak(Box::new(<ChanTask_promise_type>::zero_init()));
            ChanTask_promise_type::constructor_1(__p, LvalueRef::bind(&mut (*this)), n);
            __p
        };
        let __frame = ::libcc2rs::coroutine::Handle::create((__promise) as *mut ::libc::c_void);
        let __object =
            ChanTask_promise_type::get_return_object(LvalueRef::bind(&raw mut (*__promise)));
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
                        temporary!(__tmp_30: std_suspend_always = ZeroInitialization::zero_init());
                        {
                            let __awaiter_11: *mut std_suspend_always = temporary!(
                                __tmp_30 = ChanTask_promise_type::initial_suspend(LvalueRef::bind(
                                    &raw mut (*__promise)
                                ),)
                            );
                            if !(std_suspend_always::await_ready(LvalueRef::bind(
                                &raw const (*__awaiter_11),
                            ))) {
                                let __await_suspend = {
                                    move || unsafe {
                                        {
                                            temporary!(__tmp_31: std_coroutine_handle_ChanTask_promise_type_ = ZeroInitialization::zero_init());
                                            std_suspend_always::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_11 ) ) , std_coroutine_handle_ChanTask_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_31 = std_coroutine_handle_ChanTask_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , )
                                        };
                                        ::libcc2rs::coroutine::Resumption::Suspend
                                    }
                                };
                                ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                            }
                            std_suspend_always::await_resume(LvalueRef::bind(
                                &raw const (*__awaiter_11),
                            ))
                        }
                    };
                    let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { unsafe { { { temporary!(__tmp_33: (i32, *const libc::c_char) = ZeroInitialization::zero_init());temporary!(__tmp_32: std_suspend_always = ZeroInitialization::zero_init());{ let __awaiter_12: *mut std_suspend_always  = temporary!(__tmp_32 =   { temporary!(__tmp_33 = ( n  ,  c"t" .as_ptr()  ) ); ChanTask_promise_type::yield_value_6 ( LvalueRef::bind(&raw mut ( * __promise ) ) , ParameterObject::bind(& mut __tmp_33) , ) }   ) ;if !(std_suspend_always::await_ready ( LvalueRef::bind(&raw const ( * __awaiter_12 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_34: std_coroutine_handle_ChanTask_promise_type_ = ZeroInitialization::zero_init());std_suspend_always::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_12 ) ) , std_coroutine_handle_ChanTask_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_34 = std_coroutine_handle_ChanTask_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } std_suspend_always::await_resume ( LvalueRef::bind(&raw const ( * __awaiter_12 ) ) , ) } } ;
::libcc2rs::throw_unsafe( Box::leak(Box::new(1 )) as *mut i32   , "int", [("i", |__p| Box::new(__p)), ]) ;
} ; ::libcc2rs::Flow::Next } }).await;
                    if let Err(__caught) = __result {
                        ::libcc2rs::coroutine::unhandled(&__frame, __caught, || unsafe {
                            ChanTask_promise_type::unhandled_exception(LvalueRef::bind(
                                &raw mut (*__promise),
                            ));
                        })
                        .await;
                    }
                    {
                        temporary!(__tmp_35: std_suspend_always = ZeroInitialization::zero_init());
                        {
                            let __awaiter_13: *mut std_suspend_always = temporary!(
                                __tmp_35 = ChanTask_promise_type::final_suspend(LvalueRef::bind(
                                    &raw mut (*__promise)
                                ),)
                            );
                            if !(std_suspend_always::await_ready(LvalueRef::bind(
                                &raw const (*__awaiter_13),
                            ))) {
                                let __await_suspend = {
                                    move || unsafe {
                                        {
                                            temporary!(__tmp_36: std_coroutine_handle_ChanTask_promise_type_ = ZeroInitialization::zero_init());
                                            std_suspend_always::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_13 ) ) , std_coroutine_handle_ChanTask_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_36 = std_coroutine_handle_ChanTask_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , )
                                        };
                                        ::libcc2rs::coroutine::Resumption::Suspend
                                    }
                                };
                                ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend)
                                    .await;
                            }
                            std_suspend_always::await_resume(LvalueRef::bind(
                                &raw const (*__awaiter_13),
                            ))
                        }
                    };
                }
            }
        });
        __object
    }
    pub unsafe fn stat(mut a: i32, mut b: i32) -> Job {
        let __promise = Box::leak(Box::<Job_promise_type>::new(<Job_promise_type>::default()))
            as *mut Job_promise_type;
        let __frame = ::libcc2rs::coroutine::Handle::create((__promise) as *mut ::libc::c_void);
        let __object = Job_promise_type::get_return_object(LvalueRef::bind(&raw mut (*__promise)));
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
                                    ::std::mem::drop(Box::from_raw(__p))
                                }
                            };
                        }
                    });
                    {
                        temporary!(__tmp_37: std_suspend_never = ZeroInitialization::zero_init());
                        {
                            let __awaiter_14: *mut std_suspend_never = temporary!(
                                __tmp_37 = Job_promise_type::initial_suspend(LvalueRef::bind(
                                    &raw mut (*__promise)
                                ),)
                            );
                            if !(std_suspend_never::await_ready(LvalueRef::bind(
                                &raw const (*__awaiter_14),
                            ))) {
                                let __await_suspend = {
                                    move || unsafe {
                                        {
                                            temporary!(__tmp_38: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());
                                            std_suspend_never::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_14 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_38 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , )
                                        };
                                        ::libcc2rs::coroutine::Resumption::Suspend
                                    }
                                };
                                ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                            }
                            std_suspend_never::await_resume(LvalueRef::bind(
                                &raw const (*__awaiter_14),
                            ))
                        }
                    };
                    let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { unsafe { { { temporary!(__tmp_39: Tick = ZeroInitialization::zero_init());libc:: printf ( c"stat %d\n" .as_ptr() as *const libc::c_char ,   { let __awaiter_15: *mut Tick  = temporary!(__tmp_39 = Tick { v : ( ( a ) + ( b ) ) , } ) ;if !(Tick::await_ready ( LvalueRef::bind(&raw const ( * __awaiter_15 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_40: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());Tick::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_15 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_40 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Tick::await_resume ( LvalueRef::bind(&raw const ( * __awaiter_15 ) ) , ) }   , ) } ;
} Job_promise_type::return_void ( LvalueRef::bind(&raw mut ( * __promise ) ) , ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
; ::libcc2rs::Flow::Next } }).await;
                    if let Err(__caught) = __result {
                        ::libcc2rs::coroutine::unhandled(&__frame, __caught, || unsafe {
                            Job_promise_type::unhandled_exception(LvalueRef::bind(
                                &raw mut (*__promise),
                            ));
                        })
                        .await;
                    }
                    {
                        temporary!(__tmp_41: std_suspend_never = ZeroInitialization::zero_init());
                        {
                            let __awaiter_16: *mut std_suspend_never = temporary!(
                                __tmp_41 = Job_promise_type::final_suspend(LvalueRef::bind(
                                    &raw mut (*__promise)
                                ),)
                            );
                            if !(std_suspend_never::await_ready(LvalueRef::bind(
                                &raw const (*__awaiter_16),
                            ))) {
                                let __await_suspend = {
                                    move || unsafe {
                                        {
                                            temporary!(__tmp_42: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());
                                            std_suspend_never::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_16 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_42 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , )
                                        };
                                        ::libcc2rs::coroutine::Resumption::Suspend
                                    }
                                };
                                ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend)
                                    .await;
                            }
                            std_suspend_never::await_resume(LvalueRef::bind(
                                &raw const (*__awaiter_16),
                            ))
                        }
                    };
                }
            }
        });
        __object
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&Chan::__VTABLE_0));
        (&raw mut (*this).id).write(3);
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Chan>>) {
        let _a0 = _a0.as_ptr() as *const Chan;
        (&raw mut (*this).__vptr).write(VPtr::new(&Chan::__VTABLE_0));
        (&raw mut (*this).id).write((*_a0).id);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Box_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub t: Vec<libc::c_char>,
}
impl Box_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn show(this: LvalueRef<Self>, u: ParameterObject<Vec<libc::c_char>>) -> Job {
        let u = u.as_ptr() as *mut Vec<libc::c_char>;
        let this = this.as_ptr()
            as *mut Box_std_basic_string_char__std_char_traits_char___std_allocator_char___;
        let u =
            Box::leak(Box::new(std::mem::replace(&mut (*u), vec![0]))) as *mut Vec<libc::c_char>;
        let __promise = Box::leak(Box::<Job_promise_type>::new(<Job_promise_type>::default()))
            as *mut Job_promise_type;
        let __frame = ::libcc2rs::coroutine::Handle::create((__promise) as *mut ::libc::c_void);
        let __object = Job_promise_type::get_return_object(LvalueRef::bind(&raw mut (*__promise)));
        ::libcc2rs::coroutine::start(&__frame, {
            async move {
                unsafe {
                    let _owned_u = ::libcc2rs::coroutine::OnDrop::new({
                        move || unsafe {
                            {
                                let __p = u;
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
                                    ::std::mem::drop(Box::from_raw(__p))
                                }
                            };
                        }
                    });
                    {
                        temporary!(__tmp_43: std_suspend_never = ZeroInitialization::zero_init());
                        {
                            let __awaiter_17: *mut std_suspend_never = temporary!(
                                __tmp_43 = Job_promise_type::initial_suspend(LvalueRef::bind(
                                    &raw mut (*__promise)
                                ),)
                            );
                            if !(std_suspend_never::await_ready(LvalueRef::bind(
                                &raw const (*__awaiter_17),
                            ))) {
                                let __await_suspend = {
                                    move || unsafe {
                                        {
                                            temporary!(__tmp_44: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());
                                            std_suspend_never::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_17 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_44 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , )
                                        };
                                        ::libcc2rs::coroutine::Resumption::Suspend
                                    }
                                };
                                ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                            }
                            std_suspend_never::await_resume(LvalueRef::bind(
                                &raw const (*__awaiter_17),
                            ))
                        }
                    };
                    let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { unsafe { { { temporary!(__tmp_45: Tick = ZeroInitialization::zero_init());{ let __awaiter_18: *mut Tick  = temporary!(__tmp_45 = Tick { v : 0 , } ) ;if !(Tick::await_ready ( LvalueRef::bind(&raw const ( * __awaiter_18 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_46: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());Tick::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_18 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_46 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Tick::await_resume ( LvalueRef::bind(&raw const ( * __awaiter_18 ) ) , ) } } ;
{ temporary!(__tmp_47: Vec<libc::c_char> = ZeroInitialization::zero_init());{( * this ) . t = std::mem::replace( &mut ( * (temporary!(__tmp_47 = {let mut __s =  (( * this ) . t ).clone() ; __s.append_chars((  * u   ).chars()); __s} ) ) )  , vec![0]) ;
} } ;
libc::puts( (( * this ) . t ).as_ptr()  ) ;
} Job_promise_type::return_void ( LvalueRef::bind(&raw mut ( * __promise ) ) , ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
; ::libcc2rs::Flow::Next } }).await;
                    if let Err(__caught) = __result {
                        ::libcc2rs::coroutine::unhandled(&__frame, __caught, || unsafe {
                            Job_promise_type::unhandled_exception(LvalueRef::bind(
                                &raw mut (*__promise),
                            ));
                        })
                        .await;
                    }
                    {
                        temporary!(__tmp_48: std_suspend_never = ZeroInitialization::zero_init());
                        {
                            let __awaiter_19: *mut std_suspend_never = temporary!(
                                __tmp_48 = Job_promise_type::final_suspend(LvalueRef::bind(
                                    &raw mut (*__promise)
                                ),)
                            );
                            if !(std_suspend_never::await_ready(LvalueRef::bind(
                                &raw const (*__awaiter_19),
                            ))) {
                                let __await_suspend = {
                                    move || unsafe {
                                        {
                                            temporary!(__tmp_49: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());
                                            std_suspend_never::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_19 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_49 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , )
                                        };
                                        ::libcc2rs::coroutine::Resumption::Suspend
                                    }
                                };
                                ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend)
                                    .await;
                            }
                            std_suspend_never::await_resume(LvalueRef::bind(
                                &raw const (*__awaiter_19),
                            ))
                        }
                    };
                }
            }
        });
        __object
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: RvalueRef<Box_std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    ) {
        let _a0 = _a0.as_ptr()
            as *mut Box_std_basic_string_char__std_char_traits_char___std_allocator_char___;
        (&raw mut (*this).t).write(std::mem::replace(&mut (*_a0).t, vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).t));
            }
        });
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).t).write(vec![0]);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).t));
            }
        });
    }
}
pub unsafe fn all_12(mut a_0: Tick, mut a_1: Tick, mut a_2: Tick) -> Job {
    let __promise = Box::leak(Box::<Job_promise_type>::new(<Job_promise_type>::default()))
        as *mut Job_promise_type;
    let __frame = ::libcc2rs::coroutine::Handle::create((__promise) as *mut ::libc::c_void);
    let __object = Job_promise_type::get_return_object(LvalueRef::bind(&raw mut (*__promise)));
    ::libcc2rs::coroutine::start(&__frame, {
        async move {
            unsafe {
                let _ = &a_0;
                let _ = &a_1;
                let _ = &a_2;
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
                    temporary!(__tmp_50: std_suspend_never = ZeroInitialization::zero_init());
                    {
                        let __awaiter_20: *mut std_suspend_never = temporary!(
                            __tmp_50 = Job_promise_type::initial_suspend(LvalueRef::bind(
                                &raw mut (*__promise)
                            ),)
                        );
                        if !(std_suspend_never::await_ready(LvalueRef::bind(
                            &raw const (*__awaiter_20),
                        ))) {
                            let __await_suspend = {
                                move || unsafe {
                                    {
                                        temporary!(__tmp_51: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());
                                        std_suspend_never::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_20 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_51 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , )
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                        }
                        std_suspend_never::await_resume(LvalueRef::bind(&raw const (*__awaiter_20)))
                    }
                };
                let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { unsafe { { let mut sum : i32 =   ( { let __awaiter_21: *mut Tick  = & mut a_0 ;if !(Tick::await_ready ( LvalueRef::bind(&raw const ( * __awaiter_21 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_52: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());Tick::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_21 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_52 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Tick::await_resume ( LvalueRef::bind(&raw const ( * __awaiter_21 ) ) , ) } ) + (   ( { let __awaiter_22: *mut Tick  = & mut a_1 ;if !(Tick::await_ready ( LvalueRef::bind(&raw const ( * __awaiter_22 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_53: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());Tick::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_22 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_53 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Tick::await_resume ( LvalueRef::bind(&raw const ( * __awaiter_22 ) ) , ) } ) + ( { let __awaiter_23: *mut Tick  = & mut a_2 ;if !(Tick::await_ready ( LvalueRef::bind(&raw const ( * __awaiter_23 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_54: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());Tick::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_23 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_54 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Tick::await_resume ( LvalueRef::bind(&raw const ( * __awaiter_23 ) ) , ) } )   )   ;
;
;
libc:: printf ( c"sum %d\n" .as_ptr() as *const libc::c_char ,   sum   , ) ;
{ & (   { let __awaiter_24: *mut Tick  = & mut a_0 ;if !(Tick::await_ready ( LvalueRef::bind(&raw const ( * __awaiter_24 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_55: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());Tick::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_24 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_55 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Tick::await_resume ( LvalueRef::bind(&raw const ( * __awaiter_24 ) ) , ) }   ) ;
{ & (   { let __awaiter_25: *mut Tick  = & mut a_1 ;if !(Tick::await_ready ( LvalueRef::bind(&raw const ( * __awaiter_25 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_56: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());Tick::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_25 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_56 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Tick::await_resume ( LvalueRef::bind(&raw const ( * __awaiter_25 ) ) , ) }   ) ;
& (   { let __awaiter_26: *mut Tick  = & mut a_2 ;if !(Tick::await_ready ( LvalueRef::bind(&raw const ( * __awaiter_26 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_57: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());Tick::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_26 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_57 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Tick::await_resume ( LvalueRef::bind(&raw const ( * __awaiter_26 ) ) , ) }   ) } } ;
libc::puts( c"done" .as_ptr()  ) ;
} Job_promise_type::return_void ( LvalueRef::bind(&raw mut ( * __promise ) ) , ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
; ::libcc2rs::Flow::Next } }).await;
                if let Err(__caught) = __result {
                    ::libcc2rs::coroutine::unhandled(&__frame, __caught, || unsafe {
                        Job_promise_type::unhandled_exception(LvalueRef::bind(
                            &raw mut (*__promise),
                        ));
                    })
                    .await;
                }
                {
                    temporary!(__tmp_58: std_suspend_never = ZeroInitialization::zero_init());
                    {
                        let __awaiter_27: *mut std_suspend_never = temporary!(
                            __tmp_58 = Job_promise_type::final_suspend(LvalueRef::bind(
                                &raw mut (*__promise)
                            ),)
                        );
                        if !(std_suspend_never::await_ready(LvalueRef::bind(
                            &raw const (*__awaiter_27),
                        ))) {
                            let __await_suspend = {
                                move || unsafe {
                                    {
                                        temporary!(__tmp_59: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());
                                        std_suspend_never::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_27 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_59 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , )
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend).await;
                        }
                        std_suspend_never::await_resume(LvalueRef::bind(&raw const (*__awaiter_27)))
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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Pairs {
    __empty: EmptyObject,
}
impl Pairs {
    pub unsafe fn await_ready(this: LvalueRef<Self>) -> bool {
        let this = this.as_ptr() as *mut Pairs;
        return true;
    }
    pub unsafe fn await_suspend(this: LvalueRef<Self>, mut _a0: std_coroutine_handle_void_) {
        let this = this.as_ptr() as *mut Pairs;
    }
    pub unsafe fn await_resume(
        this: LvalueRef<Self>,
        __return: *mut std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___,
    ) {
        let this = this.as_ptr() as *mut Pairs;
        {
            temporary!(__tmp_60: i32 = ZeroInitialization::zero_init());
            std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_3_1(__return, RvalueRef::bind(temporary!(__tmp_60 = 4 ) ), & std::mem::transmute(*b"four\0") )
        };
        return;
    }
}
pub unsafe fn trailing_13(mut n: *const libc::c_char) -> Job {
    let __promise = Box::leak(Box::<Job_promise_type>::new(<Job_promise_type>::default()))
        as *mut Job_promise_type;
    let __frame = ::libcc2rs::coroutine::Handle::create((__promise) as *mut ::libc::c_void);
    let __object = Job_promise_type::get_return_object(LvalueRef::bind(&raw mut (*__promise)));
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
                    temporary!(__tmp_61: std_suspend_never = ZeroInitialization::zero_init());
                    {
                        let __awaiter_28: *mut std_suspend_never = temporary!(
                            __tmp_61 = Job_promise_type::initial_suspend(LvalueRef::bind(
                                &raw mut (*__promise)
                            ),)
                        );
                        if !(std_suspend_never::await_ready(LvalueRef::bind(
                            &raw const (*__awaiter_28),
                        ))) {
                            let __await_suspend = {
                                move || unsafe {
                                    {
                                        temporary!(__tmp_62: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());
                                        std_suspend_never::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_28 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_62 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , )
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                        }
                        std_suspend_never::await_resume(LvalueRef::bind(&raw const (*__awaiter_28)))
                    }
                };
                let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { unsafe { { object!(__decomp_14,  std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___  , |__decomp_14| { temporary!(__tmp_63: Pairs = ZeroInitialization::zero_init());{ let __awaiter_29: *mut Pairs  = temporary!(__tmp_63 = <Pairs >::default() ) ;if !(Pairs::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_29 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_64: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());Pairs::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_29 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_64 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Pairs::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_29 ) ) , __decomp_14 , ) }  }); ;
let i : *mut i32 =  (get_3 ( RvalueRef ::bind ( & mut __decomp_14 ) , ) ).as_ptr() as *mut i32   ;
;
let s : *mut Vec<libc::c_char> =  (get_4 ( RvalueRef ::bind ( & mut __decomp_14 ) , ) ).as_ptr() as *mut Vec<libc::c_char>   ;
;
;
temporary!(__tmp_65: std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ = ZeroInitialization::zero_init()); let __decomp_15 : *mut std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ = { temporary!(__tmp_66: Pairs = ZeroInitialization::zero_init());temporary!(__tmp_65, { let __awaiter_30: *mut Pairs  = temporary!(__tmp_66 = <Pairs >::default() ) ;if !(Pairs::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_30 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_67: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());Pairs::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_30 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_67 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Pairs::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_30 ) ) , &raw mut __tmp_65 , ) } ) } ;
;
let j : *mut i32 =  (get_3 ( RvalueRef ::bind ( __decomp_15 ) , ) ).as_ptr() as *mut i32   ;
;
let t : *mut Vec<libc::c_char> =  (get_4 ( RvalueRef ::bind ( __decomp_15 ) , ) ).as_ptr() as *mut Vec<libc::c_char>   ;
;
;
libc:: printf ( c"%s %d %s %d %s\n" .as_ptr() as *const libc::c_char ,   n   ,     * i     ,   (  * s   ).as_ptr()   ,     * j     ,   (  * t   ).as_ptr()   , ) ;
} Job_promise_type::return_void ( LvalueRef::bind(&raw mut ( * __promise ) ) , ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
; ::libcc2rs::Flow::Next } }).await;
                if let Err(__caught) = __result {
                    ::libcc2rs::coroutine::unhandled(&__frame, __caught, || unsafe {
                        Job_promise_type::unhandled_exception(LvalueRef::bind(
                            &raw mut (*__promise),
                        ));
                    })
                    .await;
                }
                {
                    temporary!(__tmp_68: std_suspend_never = ZeroInitialization::zero_init());
                    {
                        let __awaiter_31: *mut std_suspend_never = temporary!(
                            __tmp_68 = Job_promise_type::final_suspend(LvalueRef::bind(
                                &raw mut (*__promise)
                            ),)
                        );
                        if !(std_suspend_never::await_ready(LvalueRef::bind(
                            &raw const (*__awaiter_31),
                        ))) {
                            let __await_suspend = {
                                move || unsafe {
                                    {
                                        temporary!(__tmp_69: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());
                                        std_suspend_never::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_31 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_69 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , )
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend).await;
                        }
                        std_suspend_never::await_resume(LvalueRef::bind(&raw const (*__awaiter_31)))
                    }
                };
            }
        }
    });
    __object
}
pub unsafe fn arrays_16(a: ParameterObject<[i32; 3]>, r: *mut [i32; 2]) -> Job {
    let a = a.as_ptr() as *mut [i32; 3];
    let a = {
        let __p: *mut [i32; 3] = Box::leak(Box::new(<[i32; 3]>::zero_init()));
        for __i in 0..3 {
            Constructor::construct(
                &raw mut (*(__p))[__i],
                ((&raw mut (&mut (*a))[__i]).bind_rvalue(),),
            );
        }
        __p
    };
    let __promise = Box::leak(Box::<Job_promise_type>::new(<Job_promise_type>::default()))
        as *mut Job_promise_type;
    let __frame = ::libcc2rs::coroutine::Handle::create((__promise) as *mut ::libc::c_void);
    let __object = Job_promise_type::get_return_object(LvalueRef::bind(&raw mut (*__promise)));
    ::libcc2rs::coroutine::start(&__frame, {
        async move {
            unsafe {
                let _owned_a = ::libcc2rs::coroutine::OnDrop::new({
                    move || unsafe {
                        {
                            let __p = a;
                            if !__p.is_null() {
                                ::std::mem::drop(Box::from_raw(__p))
                            }
                        };
                    }
                });
                let _ = &r;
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
                    temporary!(__tmp_70: std_suspend_never = ZeroInitialization::zero_init());
                    {
                        let __awaiter_32: *mut std_suspend_never = temporary!(
                            __tmp_70 = Job_promise_type::initial_suspend(LvalueRef::bind(
                                &raw mut (*__promise)
                            ),)
                        );
                        if !(std_suspend_never::await_ready(LvalueRef::bind(
                            &raw const (*__awaiter_32),
                        ))) {
                            let __await_suspend = {
                                move || unsafe {
                                    {
                                        temporary!(__tmp_71: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());
                                        std_suspend_never::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_32 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_71 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , )
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                        }
                        std_suspend_never::await_resume(LvalueRef::bind(&raw const (*__awaiter_32)))
                    }
                };
                let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { unsafe { { let mut loc : [ [ i32 ; 2] ; 2] = [ [ 1 , 2 , ] , [ 3 , 4 , ] , ] ;
;
;
{ ;
let mut __begin1 : *mut [ i32 ; 2] = loc .as_mut_ptr() ;
;
;
let mut __end1 : *mut [ i32 ; 2] = loc .as_mut_ptr() . offset ( ( 2_i64 ) as isize ) ;
;
;
'loop_: for _ in Iterator::new( (& mut __begin1 ).bind_lvalue() , (& mut __end1 ).bind_lvalue_const() ) { let row : *mut [ i32 ; 2] = & mut ( * __begin1 ) ;
;
;
{ ;
let mut __begin2 : *mut i32 = ( * row ) .as_mut_ptr() ;
;
;
let mut __end2 : *mut i32 = ( * row ) .as_mut_ptr() . offset ( ( 2_i64 ) as isize ) ;
;
;
'loop_: for _ in Iterator::new( (& mut __begin2 ).bind_lvalue() , (& mut __end2 ).bind_lvalue_const() ) { let mut x : i32 =   * __begin2   ;
;
;
{ temporary!(__tmp_72: Tick = ZeroInitialization::zero_init());{ let __awaiter_33: *mut Tick  = temporary!(__tmp_72 = Tick { v : 0 , } ) ;if !(Tick::await_ready ( LvalueRef::bind(&raw const ( * __awaiter_33 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_73: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());Tick::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_33 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_73 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Tick::await_resume ( LvalueRef::bind(&raw const ( * __awaiter_33 ) ) , ) } } ;
( &mut ( * a ) ) [   1_usize   ] += x ;
( * r ) [ ( 0 ) as usize ] += x ;
} } } } libc:: printf ( c"%d %d\n" .as_ptr() as *const libc::c_char ,   ( &mut ( * a ) ) [   1_usize   ]   ,   ( * r ) [ ( 0 ) as usize ]   , ) ;
} Job_promise_type::return_void ( LvalueRef::bind(&raw mut ( * __promise ) ) , ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
; ::libcc2rs::Flow::Next } }).await;
                if let Err(__caught) = __result {
                    ::libcc2rs::coroutine::unhandled(&__frame, __caught, || unsafe {
                        Job_promise_type::unhandled_exception(LvalueRef::bind(
                            &raw mut (*__promise),
                        ));
                    })
                    .await;
                }
                {
                    temporary!(__tmp_74: std_suspend_never = ZeroInitialization::zero_init());
                    {
                        let __awaiter_34: *mut std_suspend_never = temporary!(
                            __tmp_74 = Job_promise_type::final_suspend(LvalueRef::bind(
                                &raw mut (*__promise)
                            ),)
                        );
                        if !(std_suspend_never::await_ready(LvalueRef::bind(
                            &raw const (*__awaiter_34),
                        ))) {
                            let __await_suspend = {
                                move || unsafe {
                                    {
                                        temporary!(__tmp_75: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());
                                        std_suspend_never::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_34 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_75 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , )
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend).await;
                        }
                        std_suspend_never::await_resume(LvalueRef::bind(&raw const (*__awaiter_34)))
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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct SymTask_promise_type_F {
    __empty: EmptyObject,
}
impl SymTask_promise_type_F {
    pub unsafe fn await_ready(this: LvalueRef<Self>) -> bool {
        let this = this.as_ptr() as *mut SymTask_promise_type_F;
        return false;
    }
    pub unsafe fn await_suspend(
        this: LvalueRef<Self>,
        mut h: std_coroutine_handle_SymTask_promise_type_,
    ) -> std_coroutine_handle_void_ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut SymTask_promise_type_F;
        return (*((std_coroutine_handle_SymTask_promise_type_::promise(LvalueRef::bind(
            &raw const h,
        )))
        .as_ptr() as *mut SymTask_promise_type))
            .cont;
    }
    pub unsafe fn await_resume(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut SymTask_promise_type_F;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct SymTask_promise_type {
    pub cont: std_coroutine_handle_void_,
    pub v: i32,
}
impl SymTask_promise_type {
    pub unsafe fn get_return_object(this: LvalueRef<Self>, __return: *mut SymTask) {
        let this = this.as_ptr() as *mut SymTask_promise_type;
        SymTask::constructor_1(
            __return,
            std_coroutine_handle_SymTask_promise_type_::from_promise(LvalueRef::bind(&mut (*this))),
        );
        return;
    }
    pub unsafe fn initial_suspend(this: LvalueRef<Self>) -> std_suspend_always {
        let this = this.as_ptr() as *mut SymTask_promise_type;
        return <std_suspend_always>::default();
    }
    pub unsafe fn final_suspend(this: LvalueRef<Self>) -> SymTask_promise_type_F {
        let this = this.as_ptr() as *mut SymTask_promise_type;
        return <SymTask_promise_type_F>::default();
    }
    pub unsafe fn return_value(this: LvalueRef<Self>, mut x: i32) {
        let this = this.as_ptr() as *mut SymTask_promise_type;
        (*this).v = x;
    }
    pub unsafe fn unhandled_exception(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut SymTask_promise_type;
        libcc2rs::terminate();
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).cont).write({ temporary!(__tmp_76: std_coroutine_handle_std_noop_coroutine_promise_ = ZeroInitialization::zero_init());std_coroutine_handle_std_noop_coroutine_promise_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_76 = noop_coroutine_6 ( ) ) ) ) ) , ) } );
        (&raw mut (*this).v).write(0);
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct SymTask {
    pub h: std_coroutine_handle_SymTask_promise_type_,
}
impl SymTask {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut h: std_coroutine_handle_SymTask_promise_type_,
    ) {
        (&raw mut (*this).h).write(h);
    }
    pub unsafe fn constructor_2(this: *mut Self, o: RvalueRef<SymTask>) {
        let o = o.as_ptr() as *mut SymTask;
        (&raw mut (*this).h).write({ temporary!(__tmp_77: std_coroutine_handle_SymTask_promise_type_ = ZeroInitialization::zero_init());  { temporary!(__tmp_77 = <std_coroutine_handle_SymTask_promise_type_ >::default() ); exchange_17 ( LvalueRef ::bind ( & mut ( * o ) . h ) , RvalueRef ::bind ( & mut __tmp_77 ) , ) }   } );
    }
    pub unsafe fn await_ready(this: LvalueRef<Self>) -> bool {
        let this = this.as_ptr() as *mut SymTask;
        return false;
    }
    pub unsafe fn await_suspend(
        this: LvalueRef<Self>,
        mut c: std_coroutine_handle_void_,
    ) -> std_coroutine_handle_SymTask_promise_type_ {
        let this = this.as_ptr() as *mut SymTask;
        (*((std_coroutine_handle_SymTask_promise_type_::promise(LvalueRef::bind(
            &raw const (*this).h,
        )))
        .as_ptr() as *mut SymTask_promise_type))
            .cont = c;
        return (*this).h;
    }
    pub unsafe fn await_resume(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut SymTask;
        return (*((std_coroutine_handle_SymTask_promise_type_::promise(LvalueRef::bind(
            &raw const (*this).h,
        )))
        .as_ptr() as *mut SymTask_promise_type))
            .v;
    }
}
impl Destructible for SymTask {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut SymTask;
        if std_coroutine_handle_SymTask_promise_type_::to_bool(LvalueRef::bind(
            &raw const (*this).h,
        )) {
            std_coroutine_handle_SymTask_promise_type_::destroy(LvalueRef::bind(
                &raw const (*this).h,
            ));
        }
    }
}
pub unsafe fn depth_18(__return: *mut SymTask, mut n: i32) {
    let __promise = {
        let __p: *mut SymTask_promise_type =
            Box::leak(Box::new(<SymTask_promise_type>::zero_init()));
        SymTask_promise_type::constructor_1(__p);
        __p
    };
    let __frame = ::libcc2rs::coroutine::Handle::create((__promise) as *mut ::libc::c_void);
    SymTask_promise_type::get_return_object(LvalueRef::bind(&raw mut (*__promise)), __return);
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
                    temporary!(__tmp_78: std_suspend_always = ZeroInitialization::zero_init());
                    {
                        let __awaiter_35: *mut std_suspend_always = temporary!(
                            __tmp_78 = SymTask_promise_type::initial_suspend(LvalueRef::bind(
                                &raw mut (*__promise)
                            ),)
                        );
                        if !(std_suspend_always::await_ready(LvalueRef::bind(
                            &raw const (*__awaiter_35),
                        ))) {
                            let __await_suspend = {
                                move || unsafe {
                                    {
                                        temporary!(__tmp_79: std_coroutine_handle_SymTask_promise_type_ = ZeroInitialization::zero_init());
                                        std_suspend_always::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_35 ) ) , std_coroutine_handle_SymTask_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_79 = std_coroutine_handle_SymTask_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , )
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                        }
                        std_suspend_always::await_resume(LvalueRef::bind(
                            &raw const (*__awaiter_35),
                        ))
                    }
                };
                let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { unsafe { { if   ( n ) == ( 0 )   { SymTask_promise_type::return_value ( LvalueRef::bind(&raw mut ( * __promise ) ) , 0 , ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
} { temporary!(__tmp_80: SymTask = ZeroInitialization::zero_init());SymTask_promise_type::return_value ( LvalueRef::bind(&raw mut ( * __promise ) ) ,   ( 1 ) + ( { let __awaiter_36: *mut SymTask  = temporary!(__tmp_80, depth_18 ( &raw mut __tmp_80 ,   ( n ) - ( 1 )   , ) ) ;if !(SymTask::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_36 ) ) , ) ){ let __await_suspend = {  move || unsafe { ::libcc2rs::coroutine::Resumption::Transfer({ temporary!(__tmp_82: std_coroutine_handle_SymTask_promise_type_ = ZeroInitialization::zero_init());temporary!(__tmp_81: std_coroutine_handle_SymTask_promise_type_ = ZeroInitialization::zero_init());std_coroutine_handle_SymTask_promise_type_::address ( LvalueRef::bind(& ( * (temporary!(__tmp_81 = SymTask::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_36 ) ) , std_coroutine_handle_SymTask_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_82 = std_coroutine_handle_SymTask_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) ) ) ) ) , ) } ) } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } SymTask::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_36 ) ) , ) } )   , ) } ;
return ::libcc2rs::Flow::Return ( () ) ;
;
} ; ::libcc2rs::Flow::Next } }).await;
                if let Err(__caught) = __result {
                    ::libcc2rs::coroutine::unhandled(&__frame, __caught, || unsafe {
                        SymTask_promise_type::unhandled_exception(LvalueRef::bind(
                            &raw mut (*__promise),
                        ));
                    })
                    .await;
                }
                {
                    temporary!(__tmp_83: SymTask_promise_type_F = ZeroInitialization::zero_init());
                    {
                        let __awaiter_37: *mut SymTask_promise_type_F = temporary!(
                            __tmp_83 = SymTask_promise_type::final_suspend(LvalueRef::bind(
                                &raw mut (*__promise)
                            ),)
                        );
                        if !(SymTask_promise_type_F::await_ready(LvalueRef::bind(
                            &raw mut (*__awaiter_37),
                        ))) {
                            let __await_suspend = {
                                move || unsafe {
                                    ::libcc2rs::coroutine::Resumption::Transfer({
                                        temporary!(__tmp_84: std_coroutine_handle_void_ = ZeroInitialization::zero_init());
                                        std_coroutine_handle_void_::address ( LvalueRef::bind(& ( * (temporary!(__tmp_84 = SymTask_promise_type_F::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_37 ) ) , std_coroutine_handle_SymTask_promise_type_::from_address ( __frame , ) , ) ) ) ) ) , )
                                    })
                                }
                            };
                            ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend).await;
                        }
                        SymTask_promise_type_F::await_resume(LvalueRef::bind(
                            &raw mut (*__awaiter_37),
                        ))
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
    object!(s, Shared::constructor_1());
    add_10(LvalueRef::bind(&mut s), 1);
    add_10(LvalueRef::bind(&mut s), 10);
    drain_8();
    libc::printf(
        c"%d %s %d %d %zu\n".as_ptr() as *const libc::c_char,
        s.x,
        (s.s).as_ptr(),
        *(s.v).element(0_usize),
        *(s.v).element(1_usize),
        (s.v).size(),
    );
    object!(c, Chan::constructor_1());
    {
        let mut t: ChanTask = {
            temporary!(__tmp_85: Noisy = ZeroInitialization::zero_init());
            {
                let __object = &raw mut c;
                temporary!(
                    __tmp_85,
                    Noisy::constructor_1(&raw mut __tmp_85, c"arg".as_ptr())
                );
                Chan::run(
                    LvalueRef::bind(__object),
                    7,
                    ParameterObject::bind(&mut __tmp_85),
                )
            }
        };
        libc::puts(c"".as_ptr());
        'loop_: while !(std_coroutine_handle_ChanTask_promise_type_::done(LvalueRef::bind(
            &raw const t.h,
        ))) {
            std_coroutine_handle_ChanTask_promise_type_::resume(LvalueRef::bind(&raw const t.h));
        }
        libc::printf(
            c"%d %d\n".as_ptr() as *const libc::c_char,
            (*((std_coroutine_handle_ChanTask_promise_type_::promise(LvalueRef::bind(
                &raw const t.h,
            )))
            .as_ptr() as *mut ChanTask_promise_type))
                .n,
            (((*((std_coroutine_handle_ChanTask_promise_type_::promise(LvalueRef::bind(
                &raw const t.h,
            )))
            .as_ptr() as *mut ChanTask_promise_type))
                .c)
                == (&mut c as *mut Chan)) as i32,
        );
        std_coroutine_handle_ChanTask_promise_type_::destroy(LvalueRef::bind(&raw const t.h));
        libc::puts(c"".as_ptr());
    }
    {
        let mut t: ChanTask = {
            temporary!(__tmp_86: Noisy = ZeroInitialization::zero_init());
            {
                let __object = &raw mut c;
                temporary!(
                    __tmp_86,
                    Noisy::constructor_1(&raw mut __tmp_86, c"arg2".as_ptr())
                );
                Chan::run(
                    LvalueRef::bind(__object),
                    8,
                    ParameterObject::bind(&mut __tmp_86),
                )
            }
        };
        std_coroutine_handle_ChanTask_promise_type_::resume(LvalueRef::bind(&raw const t.h));
        std_coroutine_handle_ChanTask_promise_type_::destroy(LvalueRef::bind(&raw const t.h));
        libc::puts(c"".as_ptr());
    }
    {
        let mut t: ChanTask = Chan::thrower(LvalueRef::bind(&raw mut c), 8);
        std_coroutine_handle_ChanTask_promise_type_::resume(LvalueRef::bind(&raw const t.h));
        std_coroutine_handle_ChanTask_promise_type_::resume(LvalueRef::bind(&raw const t.h));
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            std_coroutine_handle_ChanTask_promise_type_::done(LvalueRef::bind(&raw const t.h))
                as i32,
        );
        std_coroutine_handle_ChanTask_promise_type_::destroy(LvalueRef::bind(&raw const t.h));
    }
    Chan::stat(1, 5);
    drain_8();
    let mut b: Box_std_basic_string_char__std_char_traits_char___std_allocator_char___ =
        Box_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
            t: std::slice::from_raw_parts(
                c"x".as_ptr(),
                (0..).take_while(|&i| *(c"x".as_ptr()).add(i) != 0).count() + 1,
            )
            .to_vec(),
        };
    let _dtor_b = DestroyGuard::new(&raw mut b);
    {
        temporary!(__tmp_87: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_87 = std::slice::from_raw_parts(
                    c"y".as_ptr(),
                    (0..).take_while(|&i| *(c"y".as_ptr()).add(i) != 0).count() + 1
                )
                .to_vec()
            );
            Box_std_basic_string_char__std_char_traits_char___std_allocator_char___::show(
                LvalueRef::bind(&raw mut b),
                ParameterObject::bind(&mut __tmp_87),
            )
        }
    };
    drain_8();
    all_12(Tick { v: 1 }, Tick { v: 2 }, Tick { v: 3 });
    drain_8();
    let mut fp: Option<unsafe fn(*const libc::c_char) -> Job> =
        Some(trailing_13 as unsafe fn(*const libc::c_char) -> Job);
    (fp).unwrap()(c"ptr".as_ptr());
    let mut r: [i32; 2] = [5, 6];
    {
        temporary!(__tmp_88: [i32; 3] = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_88 = [1, 2, 3,]);
            arrays_16(ParameterObject::bind(&mut __tmp_88), &mut r)
        }
    };
    drain_8();
    object!(d, SymTask, |d| depth_18(d, 2000,));
    std_coroutine_handle_SymTask_promise_type_::resume(LvalueRef::bind(&raw const d.h));
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (*((std_coroutine_handle_SymTask_promise_type_::promise(LvalueRef::bind(&raw const d.h)))
            .as_ptr() as *mut SymTask_promise_type))
            .v,
    );
    0
}
pub unsafe fn exchange_9(
    __return: *mut CxxVector<std_coroutine_handle_void_>,
    object: LvalueRef<CxxVector<std_coroutine_handle_void_>>,
    value: RvalueRef<CxxVector<std_coroutine_handle_void_>>,
) {
    let object = object.as_ptr() as *mut CxxVector<std_coroutine_handle_void_>;
    let value = value.as_ptr() as *mut CxxVector<std_coroutine_handle_void_>;
    object!(old, CxxVector<std_coroutine_handle_void_>, |old| {
        Constructor::construct(old, ((object).bind_rvalue(),))
    });
    MoveAssignable::move_assign((object).bind_lvalue(), (value).bind_rvalue()).as_ptr();
    Constructor::construct(__return, ((&mut old).bind_rvalue(),));
    return;
}
pub unsafe fn exchange_17(
    object: LvalueRef<std_coroutine_handle_SymTask_promise_type_>,
    value: RvalueRef<std_coroutine_handle_SymTask_promise_type_>,
) -> std_coroutine_handle_SymTask_promise_type_ {
    let object = object.as_ptr() as *mut std_coroutine_handle_SymTask_promise_type_;
    let value = value.as_ptr() as *mut std_coroutine_handle_SymTask_promise_type_;
    let mut old: std_coroutine_handle_SymTask_promise_type_ = *object;
    (*object) = *value;
    return old;
}
pub unsafe fn current_new_handler_19() -> LvalueRef<Option<unsafe fn()>> {
    return LvalueRef::bind(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut handler_20)));
}
pub unsafe fn get_new_handler_21() -> Option<unsafe fn()> {
    let _noexcept = ::libcc2rs::NoExcept::new();
    return *((current_new_handler_19()).as_ptr() as *mut Option<unsafe fn()>);
}
static mut handler_20: std::cell::LazyCell<Option<unsafe fn()>> =
    std::cell::LazyCell::new(|| unsafe { None });
pub unsafe fn throwing_allocator_allocate_22(
    self_: LvalueRef<CxxAllocator<std_coroutine_handle_void_>>,
    mut n: usize,
) -> *mut std_coroutine_handle_void_ {
    let self_ = self_.as_ptr() as *mut CxxAllocator<std_coroutine_handle_void_>;
    if (n)
        > ((9223372036854775807_usize as u64)
            .wrapping_div(::std::mem::size_of::<std_coroutine_handle_void_>() as u64)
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
            .wrapping_div(::std::mem::size_of::<std_coroutine_handle_void_>() as u64)
            as usize)
    {
        throwing___throw_bad_alloc_23();
    }
    return <CxxAllocator<std_coroutine_handle_void_> as Cpp17Allocator>::allocate(
        (self_).bind_lvalue(),
        n,
    );
}
pub unsafe fn throwing_allocator_allocate_24(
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
        throwing___throw_bad_alloc_23();
    }
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn throwing___throw_out_of_range_25(mut what: *const libc::c_char) {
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
pub unsafe fn throwing___throw_bad_alloc_23() {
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
pub unsafe fn throwing_operator_New_26(mut size: usize) -> *mut ::libc::c_void {
    'loop_: while true {
        let mut p: *mut ::libc::c_void = if ((size) >> (47)) == (0_usize) {
            c_malloc(if (size) != (0_usize) { size } else { 1_usize })
        } else {
            std::ptr::null_mut()
        };
        if !((p).is_null()) {
            return p;
        }
        let mut handler: Option<unsafe fn()> = get_new_handler_21();
        if (handler).is_none() {
            throwing___throw_bad_alloc_23();
        }
        (handler).unwrap()();
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn allocator_operator_EqualEqual_27(
    _a0: LvalueRef<Const<CxxAllocator<i32>>>,
    _a1: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<i32>;
    return true;
}
pub unsafe fn allocator_operator_EqualEqual_28(
    _a0: LvalueRef<Const<CxxAllocator<std_coroutine_handle_void_>>>,
    _a1: LvalueRef<Const<CxxAllocator<std_coroutine_handle_void_>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<std_coroutine_handle_void_>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<std_coroutine_handle_void_>;
    return true;
}
pub unsafe fn throwing_vector_at_11(
    self_: LvalueRef<CxxVector<i32>>,
    mut n: usize,
) -> LvalueRef<i32> {
    let self_ = self_.as_ptr() as *mut CxxVector<i32>;
    if (n) >= ((*self_).size()) {
        {
            temporary!(__tmp_90: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_91: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_89: Vec<libc::c_char> = ZeroInitialization::zero_init());
            throwing___throw_out_of_range_25(
                (*temporary!(
                    __tmp_89 = {
                        let mut __tmp2 = {
                            let mut __s = {
                                let mut __tmp2 = {
                                    let mut __s = ::std::slice::from_raw_parts(
                                        c"vector::_M_range_check: __n (which is ".as_ptr(),
                                        libc::strlen(
                                            c"vector::_M_range_check: __n (which is ".as_ptr(),
                                        ),
                                    )
                                    .to_vec();
                                    __s.extend_from_slice(
                                        &(*temporary!(
                                            __tmp_90 = u64::format_into(
                                                n as u64,
                                                &mut std::fmt::NumBuffer::new()
                                            )
                                            .bytes()
                                            .map(|__b| __b as libc::c_char)
                                            .chain([0])
                                            .collect::<Vec<_>>()
                                        )),
                                    );
                                    __s
                                };
                                __tmp2.pop();
                                __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                                    c") >= this->size() (which is ".as_ptr(),
                                    (0..)
                                        .position(|i| {
                                            *(c") >= this->size() (which is ".as_ptr()).add(i) == 0
                                        })
                                        .unwrap(),
                                ));
                                __tmp2.push(0);
                                __tmp2
                            };
                            __s.append_chars(
                                (*temporary!(
                                    __tmp_91 = u64::format_into(
                                        ((*self_).size()) as u64,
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
    return LvalueRef::bind(&mut (*(*self_).element(n)));
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std_coroutine_handle_void_ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_coroutine_handle_void_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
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
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const __cpp2rust_noop_promise_5);
    std::cell::LazyCell::force(&*&raw const ready_7);
}
