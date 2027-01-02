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
pub struct std_in_place_t {
    __empty: EmptyObject,
}
pub static mut in_place_0: std::cell::LazyCell<std_in_place_t> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_t>::default() });
pub unsafe fn __cpp2rust_construct_1(object: LvalueRef<Noisy>, args: RvalueRef<Noisy>) {
    let object = object.as_ptr() as *mut Noisy;
    let args = args.as_ptr() as *mut Noisy;
    construct_at_2(object, RvalueRef::bind(args));
}
pub unsafe fn __cpp2rust_construct_3(
    object: LvalueRef<Vec<libc::c_char>>,
    args: RvalueRef<Vec<libc::c_char>>,
) {
    let object = object.as_ptr() as *mut Vec<libc::c_char>;
    let args = args.as_ptr() as *mut Vec<libc::c_char>;
    construct_at_4(object, RvalueRef::bind(args));
}
pub unsafe fn __cpp2rust_construct_5(
    object: LvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    args: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
) {
    let object = object.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
    let args = args.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
    construct_at_6(object, RvalueRef::bind(args));
}
pub unsafe fn __cpp2rust_construct_7(object: LvalueRef<i32>, args: RvalueRef<i32>) {
    let object = object.as_ptr() as *mut i32;
    let args = args.as_ptr() as *mut i32;
    construct_at_8(object, RvalueRef::bind(args));
}
pub unsafe fn __cpp2rust_construct_9(
    object: LvalueRef<Vec<libc::c_char>>,
    args: RvalueRef<*const libc::c_char>,
) {
    let object = object.as_ptr() as *mut Vec<libc::c_char>;
    let args = args.as_ptr() as *mut *const libc::c_char;
    construct_at_10(object, RvalueRef::bind(args));
}
pub unsafe fn __cpp2rust_construct_11(object: LvalueRef<i64>, args: RvalueRef<i32>) {
    let object = object.as_ptr() as *mut i64;
    let args = args.as_ptr() as *mut i32;
    construct_at_12(object, RvalueRef::bind(args));
}
pub unsafe fn __invoke_13(
    __return: *mut std_expected_double__ParseError_,
    f: RvalueRef<FnPtr<fn(*mut std_expected_double__ParseError_, f64)>>,
    args: RvalueRef<f64>,
) {
    let f = f.as_ptr() as *mut FnPtr<fn(*mut std_expected_double__ParseError_, f64)>;
    let args = args.as_ptr() as *mut f64;
    {
        (*f).call(__return, *args);
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_14(f: RvalueRef<FnPtr<fn(f64) -> f64>>, args: RvalueRef<f64>) -> f64 {
    let f = f.as_ptr() as *mut FnPtr<fn(f64) -> f64>;
    let args = args.as_ptr() as *mut f64;
    {
        return (*f).call(*args);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_15(
    __return: *mut Vec<libc::c_char>,
    f: RvalueRef<FnPtr<fn(*mut Vec<libc::c_char>, ParameterObject<ParseError>)>>,
    args: RvalueRef<ParseError>,
) {
    let f = f.as_ptr() as *mut FnPtr<fn(*mut Vec<libc::c_char>, ParameterObject<ParseError>)>;
    let args = args.as_ptr() as *mut ParseError;
    {
        {
            temporary!(__tmp_0: ParseError = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_0,
                    ParseError::constructor_3(&raw mut __tmp_0, RvalueRef::bind(args))
                );
                (*f).call(__return, ParameterObject::bind(&mut __tmp_0))
            }
        };
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_16(
    f: RvalueRef<FnPtr<fn(LvalueRef<Const<ParseError>>) -> std_expected_double__int_>>,
    args: RvalueRef<ParseError>,
) -> std_expected_double__int_ {
    let f = f.as_ptr() as *mut FnPtr<fn(LvalueRef<Const<ParseError>>) -> std_expected_double__int_>;
    let args = args.as_ptr() as *mut ParseError;
    {
        return (*f).call(LvalueRef::bind(args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_17(
    __return: *mut std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___,
    f: RvalueRef<FnPtr<fn(*mut std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ ,)> >,
) {
    let f =  f.as_ptr() as *mut FnPtr<fn(*mut std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ ,)>  ;
    {
        (*f).call(__return);
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_18(f: RvalueRef<FnPtr<fn(i32)>>, args: RvalueRef<i32>) {
    let f = f.as_ptr() as *mut FnPtr<fn(i32)>;
    let args = args.as_ptr() as *mut i32;
    {
        (*f).call(*args);
        return;
    }
}
impl std_unexpected_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_3_1(this: *mut Self, error: RvalueRef<Vec<libc::c_char>>) {
        let error = error.as_ptr() as *mut Vec<libc::c_char>;
        (&raw mut (*this).error_).write(std::mem::replace(&mut (*error), vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).error_));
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
pub struct std_unexpected_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    error_: Vec<libc::c_char>,
}
impl std_unexpected_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: RvalueRef<
            std_unexpected_std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
    ) {
        let _a0 =  _a0.as_ptr() as *mut std_unexpected_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        (&raw mut (*this).error_).write(std::mem::replace(&mut (*_a0).error_, vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).error_));
            }
        });
    }
    pub unsafe fn error_8(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Vec<libc::c_char>>> {
        let this =  this.as_ptr() as *const std_unexpected_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        return LvalueRef::bind(&(*this).error_);
    }
}
impl std_unexpected_const_char_ptr_ {
    pub unsafe fn constructor_3_1(this: *mut Self, error: *const [libc::c_char; 9]) {
        (&raw mut (*this).error_).write((*error).as_ptr());
    }
}
impl std_unexpected_const_char_ptr_ {
    pub unsafe fn constructor_3_2(this: *mut Self, error: *const [libc::c_char; 5]) {
        (&raw mut (*this).error_).write((*error).as_ptr());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_unexpected_const_char_ptr_ {
    error_: *const libc::c_char,
}
impl std_unexpected_const_char_ptr_ {
    pub unsafe fn error_11(this: RvalueRef<Self>) -> RvalueRef<*const libc::c_char> {
        let this = this.as_ptr() as *mut std_unexpected_const_char_ptr_;
        return RvalueRef::bind(&mut (*this).error_);
    }
}
impl std_unexpected_ParseError_ {
    pub unsafe fn constructor_3_1(this: *mut Self, error: RvalueRef<ParseError>) {
        let error = error.as_ptr() as *mut ParseError;
        ParseError::constructor_3(&raw mut (*this).error_, RvalueRef::bind(error));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).error_));
            }
        });
    }
}
impl std_unexpected_ParseError_ {
    pub unsafe fn constructor_4_2(
        this: *mut Self,
        mut _a0: std_in_place_t,
        args_1: RvalueRef<i32>,
        args_2: *const [libc::c_char; 13],
    ) {
        let args_1 = args_1.as_ptr() as *mut i32;
        (&raw mut (*this).error_).write(ParseError {
            pos: (*args_1),
            what: {
                let mut __tmp_1 = { (*args_2).as_ptr() };
                std::slice::from_raw_parts(
                    __tmp_1,
                    (0..).take_while(|&i| *(__tmp_1).add(i) != 0).count() + 1,
                )
                .to_vec()
            },
        });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).error_));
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
pub struct std_unexpected_ParseError_ {
    error_: ParseError,
}
impl std_unexpected_ParseError_ {
    pub unsafe fn constructor_2(this: *mut Self, _a0: RvalueRef<std_unexpected_ParseError_>) {
        let _a0 = _a0.as_ptr() as *mut std_unexpected_ParseError_;
        ParseError::constructor_3(&raw mut (*this).error_, RvalueRef::bind(&mut (*_a0).error_));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).error_));
            }
        });
    }
    pub unsafe fn error_11(this: RvalueRef<Self>) -> RvalueRef<ParseError> {
        let this = this.as_ptr() as *mut std_unexpected_ParseError_;
        return RvalueRef::bind(&mut (*this).error_);
    }
}
impl std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_9_1(
        this: *mut Self,
        other: RvalueRef<std_unexpected_const_char_ptr_>,
    ) {
        let other = other.as_ptr() as *mut std_unexpected_const_char_ptr_;
        std_cpp2rust_expected_storage_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_4_1(&raw mut (*this).__base,  *std::cell::LazyCell::force_mut(&mut *&raw mut unexpect_20)  , RvalueRef::bind( (std_unexpected_const_char_ptr_::error_11 ( RvalueRef::bind(&raw mut ( * other ) ) , ) ).as_ptr() as *mut *const libc::c_char   )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
impl std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_10_2(
        this: *mut Self,
        mut _a0: std_in_place_t,
        args: RvalueRef<Vec<libc::c_char>>,
    ) {
        let args = args.as_ptr() as *mut Vec<libc::c_char>;
        std_cpp2rust_expected_storage_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_2_2(&raw mut (*this).__base,  *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_0)  , RvalueRef::bind(args )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
static mut trivial__22: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) && (false) });
static mut copies__25: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut moves__28: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut copy_assigns__31: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && ((true) || (true)) });
static mut move_assigns__36: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && ((true) || (true)) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub __base : std_cpp2rust_expected_storage_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char____false_ , }
impl std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
    ) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this =  this.as_ptr() as *mut std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        let other =  other.as_ptr() as *mut std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        if ( std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(( this ) .cast_const() ) , ) ) && ( std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(&raw const ( * other ) ) , ) ) { swap((&raw mut (*(&raw const ( * this ) . __base . anon_21 . value_ ).cast_mut().cast::<Noisy >()) ).bind_lvalue(), (&raw mut (*(&raw const ( * other ) . __base . anon_21 . value_ ).cast_mut().cast::<Noisy >()) ).bind_lvalue()) ;
} else if ( ! ( std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(( this ) .cast_const() ) , ) ) ) && ( ! ( std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(&raw const ( * other ) ) , ) ) ) { swap((&raw mut (*(&raw const ( * this ) . __base . anon_21 . error_ ).cast_mut().cast::<Vec<libc::c_char> >()) ).bind_lvalue(), (&raw mut (*(&raw const ( * other ) . __base . anon_21 . error_ ).cast_mut().cast::<Vec<libc::c_char> >()) ).bind_lvalue()) ;
} else if ! ( std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(( this ) .cast_const() ) , ) ) { std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::swap ( LvalueRef::bind(&raw mut ( * other ) ) , LvalueRef ::bind ( & mut ( * this ) ) , ) ;
} else { let mut error : Vec<libc::c_char> = std::mem::replace( &mut (*(&raw const ( * other ) . __base . anon_21 . error_ ).cast_mut().cast::<Vec<libc::c_char> >())  , vec![0]) ;
;
let _dtor_error = DestroyGuard::new(&raw mut error) ;
;
std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
match ::libcc2rs::catch::<()>(&["...", ], || unsafe { std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::construct_value_61_struct_Noisy ( LvalueRef::bind(&raw mut ( * other ) ) , RvalueRef ::bind ( & mut (*(&raw const ( * this ) . __base . anon_21 . value_ ).cast_mut().cast::<Noisy >()) ) , ) ;
; ::libcc2rs::Flow::Next }) { Ok(::libcc2rs::Flow::Next) => {} Err(__caught) => { { std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::construct_error_62_class_std_basic_string_char_ ( LvalueRef::bind(&raw mut ( * other ) ) , RvalueRef ::bind ( & mut error ) , ) ;
::libcc2rs::rethrow() ;
} } _ => unreachable!(), } ;
std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::clear ( LvalueRef::bind(this ) , ) ;
std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::construct_error_62_class_std_basic_string_char_ ( LvalueRef::bind(this ) , RvalueRef ::bind ( & mut error ) , ) ;
}
    }
    pub unsafe fn operator_arrow_26(this: LvalueRef<Self>) -> *mut Noisy {
        let this =  this.as_ptr() as *mut std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        return &raw mut (*(&raw const (*this).__base.anon_21.value_)
            .cast_mut()
            .cast::<Noisy>());
    }
    pub unsafe fn operator_deref_28(this: LvalueRef<Self>) -> LvalueRef<Noisy> {
        let this =  this.as_ptr() as *mut std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        return LvalueRef::bind(
            &mut (*(&raw const (*this).__base.anon_21.value_)
                .cast_mut()
                .cast::<Noisy>()),
        );
    }
    pub unsafe fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this =  this.as_ptr() as *const std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        return ((*this).__base.state_ as i32)
            == (std_cpp2rust_expected_state_cpp2rust_expected_value as i32);
    }
    pub unsafe fn error_38(this: LvalueRef<Self>) -> LvalueRef<Vec<libc::c_char>> {
        let this =  this.as_ptr() as *mut std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        return LvalueRef::bind(
            &mut (*(&raw const (*this).__base.anon_21.error_)
                .cast_mut()
                .cast::<Vec<libc::c_char>>()),
        );
    }
    unsafe fn clear(this: LvalueRef<Self>) {
        let this =  this.as_ptr() as *mut std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        let mut state: std_cpp2rust_expected_state = (*this).__base.state_;
        (*this).__base.state_ = std_cpp2rust_expected_state_cpp2rust_expected_none;
        if (state as i32) == (std_cpp2rust_expected_state_cpp2rust_expected_value as i32) {
            <Noisy as Destructible>::destroy(LvalueRef::bind(
                &raw mut (*(&raw const (*this).__base.anon_21.value_)
                    .cast_mut()
                    .cast::<Noisy>()),
            ));
        } else {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                &raw mut (*(&raw const (*this).__base.anon_21.error_)
                    .cast_mut()
                    .cast::<Vec<libc::c_char>>()),
            ));
        }
    }
    pub unsafe fn operator_assign_19_struct_Noisy(
        this: LvalueRef<Self>,
        value: RvalueRef<Noisy>,
    ) -> LvalueRef<
        std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___,
    > {
        let this =  this.as_ptr() as *mut std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        let value = value.as_ptr() as *mut Noisy;
        std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::assign_value_64_struct_Noisy ( LvalueRef::bind(this ) , RvalueRef ::bind ( value ) , ) ;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_assign_21_const_char_ptr(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unexpected_const_char_ptr_>,
    ) -> LvalueRef<
        std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___,
    > {
        let this =  this.as_ptr() as *mut std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        let other = other.as_ptr() as *mut std_unexpected_const_char_ptr_;
        std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::assign_error_65_const_char_ptr ( LvalueRef::bind(this ) , RvalueRef ::bind (  (std_unexpected_const_char_ptr_::error_11 ( RvalueRef::bind(&raw mut ( * other ) ) , ) ).as_ptr() as *mut *const libc::c_char   ) , ) ;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn error_or_43_const_char__ref_arr5arr(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
        other: *const [libc::c_char; 5],
    ) {
        let this =  this.as_ptr() as *const std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        if ! ( std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(this ) , ) ) { __return .write ( ( *(&raw const ( * this ) . __base . anon_21 . error_ ).cast_mut().cast::<Vec<libc::c_char> >()  ).clone() ) ;
return ;
;
}
        __return.write({
            let mut __tmp_2 = { (*other).as_ptr() };
            std::slice::from_raw_parts(
                __tmp_2,
                (0..).take_while(|&i| *(__tmp_2).add(i) != 0).count() + 1,
            )
            .to_vec()
        });
        return;
    }
    unsafe fn construct_value_61_struct_Noisy(this: LvalueRef<Self>, args: RvalueRef<Noisy>) {
        let this =  this.as_ptr() as *mut std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        let args = args.as_ptr() as *mut Noisy;
        __cpp2rust_construct_1(
            LvalueRef::bind(
                &mut (*(&raw const (*this).__base.anon_21.value_)
                    .cast_mut()
                    .cast::<Noisy>()),
            ),
            RvalueRef::bind(args),
        );
        (*this).__base.state_ = std_cpp2rust_expected_state_cpp2rust_expected_value;
    }
    unsafe fn construct_error_62_class_std_basic_string_char_(
        this: LvalueRef<Self>,
        args: RvalueRef<Vec<libc::c_char>>,
    ) {
        let this =  this.as_ptr() as *mut std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        let args = args.as_ptr() as *mut Vec<libc::c_char>;
        __cpp2rust_construct_3(
            LvalueRef::bind(
                &mut (*(&raw const (*this).__base.anon_21.error_)
                    .cast_mut()
                    .cast::<Vec<libc::c_char>>()),
            ),
            RvalueRef::bind(args),
        );
        (*this).__base.state_ = std_cpp2rust_expected_state_cpp2rust_expected_error;
    }
    unsafe fn assign_value_64_const_struct_Noisy_ref(
        this: LvalueRef<Self>,
        value: LvalueRef<Const<Noisy>>,
    ) {
        let this =  this.as_ptr() as *mut std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        let value = value.as_ptr() as *const Noisy;
        if std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(( this ) .cast_const() ) , ) { assign!((*(&raw const ( * this ) . __base . anon_21 . value_ ).cast_mut().cast::<Noisy >())  =   * value   ) ;
} else { { object!(object, Noisy::constructor_2(LvalueRef::bind(value ))); ;
;
std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::clear ( LvalueRef::bind(this ) , ) ;
std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::construct_value_61_struct_Noisy ( LvalueRef::bind(this ) , RvalueRef ::bind ( & mut object ) , ) ;
} }
    }
    unsafe fn assign_value_64_struct_Noisy(this: LvalueRef<Self>, value: RvalueRef<Noisy>) {
        let this =  this.as_ptr() as *mut std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        let value = value.as_ptr() as *mut Noisy;
        if std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(( this ) .cast_const() ) , ) { assign!((*(&raw const ( * this ) . __base . anon_21 . value_ ).cast_mut().cast::<Noisy >())  = RvalueRef(  * value   )) ;
} else { std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::clear ( LvalueRef::bind(this ) , ) ;
std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::construct_value_61_struct_Noisy ( LvalueRef::bind(this ) , RvalueRef ::bind ( value ) , ) ;
}
    }
    unsafe fn assign_error_65_const_class_std_basic_string_char__ref(
        this: LvalueRef<Self>,
        error: LvalueRef<Const<Vec<libc::c_char>>>,
    ) {
        let this =  this.as_ptr() as *mut std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        let error = error.as_ptr() as *const Vec<libc::c_char>;
        if ! ( std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(( this ) .cast_const() ) , ) ) { {(*(&raw const ( * this ) . __base . anon_21 . error_ ).cast_mut().cast::<Vec<libc::c_char> >()) =  (  * error   ).clone()  ;
} ;
} else { { let mut object : Vec<libc::c_char> = (  * error   ).clone() ;
;
let _dtor_object = DestroyGuard::new(&raw mut object) ;
;
std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::clear ( LvalueRef::bind(this ) , ) ;
std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::construct_error_62_class_std_basic_string_char_ ( LvalueRef::bind(this ) , RvalueRef ::bind ( & mut object ) , ) ;
} }
    }
    unsafe fn assign_error_65_const_char_ptr(
        this: LvalueRef<Self>,
        error: RvalueRef<*const libc::c_char>,
    ) {
        let this =  this.as_ptr() as *mut std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        let error = error.as_ptr() as *mut *const libc::c_char;
        if ! ( std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(( this ) .cast_const() ) , ) ) { { let mut __tmp_3 = {   * error    }; let mut __s = ::std::slice::from_raw_parts( __tmp_3  , libc::strlen( __tmp_3  )).to_vec(); __s.push(0); ( *(&raw const ( * this ) . __base . anon_21 . error_ ).cast_mut().cast::<Vec<libc::c_char> >()  ) = __s; } ;
} else { { let mut object : Vec<libc::c_char> = { let mut __tmp_4 = {   * error    }; std::slice::from_raw_parts( __tmp_4  , (0..).take_while(|&i| *(__tmp_4 ).add(i) != 0).count() + 1).to_vec() } ;
;
let _dtor_object = DestroyGuard::new(&raw mut object) ;
;
std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::clear ( LvalueRef::bind(this ) , ) ;
std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::construct_error_62_class_std_basic_string_char_ ( LvalueRef::bind(this ) , RvalueRef ::bind ( & mut object ) , ) ;
} }
    }
}
impl CopyAssignable
    for std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___ >>,
    ) -> LvalueRef<
        std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___,
    > {
        let this =  this.as_ptr() as *mut std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        let other =  other.as_ptr() as *const std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        if ((this).cast_const()) == (other) {
            return LvalueRef::bind(&mut (*this));
        }
        if std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(&raw const ( * other ) ) , ) { std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::assign_value_64_const_struct_Noisy_ref ( LvalueRef::bind(this ) , LvalueRef ::bind ( & (*(&raw const ( * other ) . __base . anon_21 . value_ ).cast_mut().cast::<Noisy >()) ) , ) ;
} else { std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::assign_error_65_const_class_std_basic_string_char__ref ( LvalueRef::bind(this ) , LvalueRef ::bind ( & (*(&raw const ( * other ) . __base . anon_21 . error_ ).cast_mut().cast::<Vec<libc::c_char> >()) ) , ) ;
}
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_expected_double__ParseError_ {
    pub unsafe fn constructor_7_1(this: *mut Self, value: RvalueRef<f64>) {
        let value = value.as_ptr() as *mut f64;
        std_cpp2rust_expected_storage_double__ParseError__false_::constructor_2_1(
            &raw mut (*this).__base,
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_0),
            RvalueRef::bind(value),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
impl std_expected_double__ParseError_ {
    pub unsafe fn constructor_9_2(this: *mut Self, other: RvalueRef<std_unexpected_ParseError_>) {
        let other = other.as_ptr() as *mut std_unexpected_ParseError_;
        std_cpp2rust_expected_storage_double__ParseError__false_::constructor_4_2(
            &raw mut (*this).__base,
            *std::cell::LazyCell::force_mut(&mut *&raw mut unexpect_20),
            RvalueRef::bind(
                (std_unexpected_ParseError_::error_11(RvalueRef::bind(&raw mut (*other)))).as_ptr()
                    as *mut ParseError,
            ),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
impl std_expected_double__ParseError_ {
    pub unsafe fn constructor_12_3(
        this: *mut Self,
        mut _a0: std_unexpect_t,
        args: RvalueRef<ParseError>,
    ) {
        let args = args.as_ptr() as *mut ParseError;
        std_cpp2rust_expected_storage_double__ParseError__false_::constructor_4_2(
            &raw mut (*this).__base,
            *std::cell::LazyCell::force_mut(&mut *&raw mut unexpect_20),
            RvalueRef::bind(args),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
impl std_expected_double__ParseError_ {
    pub unsafe fn constructor_14_4(
        this: *mut Self,
        mut _a0: std_cpp2rust_invoke_value_t,
        f: RvalueRef<FnPtr<fn(f64) -> f64>>,
        args: RvalueRef<f64>,
    ) {
        let f = f.as_ptr() as *mut FnPtr<fn(f64) -> f64>;
        let args = args.as_ptr() as *mut f64;
        std_cpp2rust_expected_storage_double__ParseError__false_::constructor_3_3(
            &raw mut (*this).__base,
            <std_cpp2rust_invoke_value_t>::default(),
            RvalueRef::bind(f),
            RvalueRef::bind(args),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
static mut trivial__40: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (false) });
static mut copies__43: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut moves__46: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut copy_assigns__49: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && ((true) || (true)) });
static mut move_assigns__54: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && ((true) || (true)) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_expected_double__ParseError_ {
    pub __base: std_cpp2rust_expected_storage_double__ParseError__false_,
}
impl std_expected_double__ParseError_ {
    pub unsafe fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_expected_double__ParseError_;
        return ((*this).__base.state_ as i32)
            == (std_cpp2rust_expected_state_cpp2rust_expected_value as i32);
    }
    pub unsafe fn value_36(this: RvalueRef<Self>) -> RvalueRef<f64> {
        let this = this.as_ptr() as *mut std_expected_double__ParseError_;
        if !(std_expected_double__ParseError_::has_value(LvalueRef::bind((this).cast_const()))) {
            {
                temporary!(__tmp_5: ParseError = ZeroInitialization::zero_init());
                ::libcc2rs::throw_unsafe(
                    {
                        let __p: *mut std_bad_expected_access_ParseError_ =
                            Box::leak(Box::new(<std_bad_expected_access_ParseError_>::zero_init()));
                        std_bad_expected_access_ParseError_::constructor_1(
                            __p,
                            ParameterObject::bind(temporary!(
                                __tmp_5,
                                ParseError::constructor_3(
                                    &raw mut __tmp_5,
                                    RvalueRef::bind(
                                        &mut (*(&raw const (*this).__base.anon_39.error_)
                                            .cast_mut()
                                            .cast::<ParseError>())
                                    )
                                )
                            )),
                        );
                        __p
                    },
                    "bad_expected_access<ParseError>",
                    [
                        ("St19bad_expected_accessI10ParseErrorE", |__p| Box::new(__p)),
                        ("St19bad_expected_accessIvE", |__p| {
                            Box::new(base_ptr!(__p, __base) as *mut std_bad_expected_access_void_)
                        }),
                        ("St9exception", |__p| {
                            Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                        }),
                    ],
                )
            };
        }
        return RvalueRef::bind(&mut (*this).__base.anon_39.value_);
    }
    pub unsafe fn and_then_53_class__lambda_at_expected_values_cpp_67_28_(
        this: RvalueRef<Self>,
        __return: *mut std_expected_double__ParseError_,
        f: RvalueRef<FnPtr<fn(*mut std_expected_double__ParseError_, f64)>>,
    ) {
        let this = this.as_ptr() as *mut std_expected_double__ParseError_;
        let f = f.as_ptr() as *mut FnPtr<fn(*mut std_expected_double__ParseError_, f64)>;
        const _: () = assert!(
            true,
            "cpp2rust_is_expected<Result>::value &&\n                  is_same_v<typename Result::error_type, E>"
        );;
        if std_expected_double__ParseError_::has_value(LvalueRef::bind((this).cast_const())) {
            __invoke_13(
                __return,
                RvalueRef::bind(f),
                RvalueRef::bind(&mut (*this).__base.anon_39.value_),
            );
            return;
        }
        std_expected_double__ParseError_::constructor_12_3(
            __return,
            *std::cell::LazyCell::force_mut(&mut *&raw mut unexpect_20),
            RvalueRef::bind(
                &mut (*(&raw const (*this).__base.anon_39.error_)
                    .cast_mut()
                    .cast::<ParseError>()),
            ),
        );
        return;
    }
    pub unsafe fn or_else_54_class__lambda_at_expected_values_cpp_78_7_(
        this: RvalueRef<Self>,
        f: RvalueRef<FnPtr<fn(LvalueRef<Const<ParseError>>) -> std_expected_double__int_>>,
    ) -> std_expected_double__int_ {
        let this = this.as_ptr() as *mut std_expected_double__ParseError_;
        let f =
            f.as_ptr() as *mut FnPtr<fn(LvalueRef<Const<ParseError>>) -> std_expected_double__int_>;
        const _: () = assert!(
            true,
            "cpp2rust_is_expected<Result>::value &&\n                  is_same_v<typename Result::value_type, T>"
        );;
        if std_expected_double__ParseError_::has_value(LvalueRef::bind((this).cast_const())) {
            return {
                let mut __v: std_expected_double__int_ = ZeroInitialization::zero_init();
                std_expected_double__int_::constructor_10_1(
                    &raw mut __v,
                    *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_0),
                    RvalueRef::bind(&mut (*this).__base.anon_39.value_),
                );
                __v
            };
        }
        return __invoke_16(
            RvalueRef::bind(f),
            RvalueRef::bind(
                &mut (*(&raw const (*this).__base.anon_39.error_)
                    .cast_mut()
                    .cast::<ParseError>()),
            ),
        );
    }
    pub unsafe fn transform_55_class__lambda_at_expected_values_cpp_68_29_(
        this: RvalueRef<Self>,
        __return: *mut std_expected_double__ParseError_,
        f: RvalueRef<FnPtr<fn(f64) -> f64>>,
    ) {
        let this = this.as_ptr() as *mut std_expected_double__ParseError_;
        let f = f.as_ptr() as *mut FnPtr<fn(f64) -> f64>;
        if std_expected_double__ParseError_::has_value(LvalueRef::bind((this).cast_const())) {
            std_expected_double__ParseError_::constructor_14_4(
                __return,
                <std_cpp2rust_invoke_value_t>::default(),
                RvalueRef::bind(f),
                RvalueRef::bind(&mut (*this).__base.anon_39.value_),
            );
            return;
        }
        std_expected_double__ParseError_::constructor_12_3(
            __return,
            *std::cell::LazyCell::force_mut(&mut *&raw mut unexpect_20),
            RvalueRef::bind(
                &mut (*(&raw const (*this).__base.anon_39.error_)
                    .cast_mut()
                    .cast::<ParseError>()),
            ),
        );
        return;
    }
    pub unsafe fn transform_error_56_class__lambda_at_expected_values_cpp_69_35_(
        this: RvalueRef<Self>,
        __return: *mut std_expected_double__std_basic_string_char__std_char_traits_char___std_allocator_char___,
        f: RvalueRef<FnPtr<fn(*mut Vec<libc::c_char>, ParameterObject<ParseError>)>>,
    ) {
        let this = this.as_ptr() as *mut std_expected_double__ParseError_;
        let f = f.as_ptr() as *mut FnPtr<fn(*mut Vec<libc::c_char>, ParameterObject<ParseError>)>;
        if std_expected_double__ParseError_::has_value(LvalueRef::bind((this).cast_const())) {
            std_expected_double__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_10_1(__return,  *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_0)  , RvalueRef::bind(& mut ( * this ) . __base . anon_39 . value_ )) ;
            return;
        }
        std_expected_double__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_15_2(__return, <std_cpp2rust_invoke_error_t >::default() , RvalueRef::bind(f ), RvalueRef::bind(& mut (*(&raw const ( * this ) . __base . anon_39 . error_ ).cast_mut().cast::<ParseError >()) )) ;
        return;
    }
}
impl std_expected_double__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_10_1(this: *mut Self, mut _a0: std_in_place_t, args: RvalueRef<f64>) {
        let args = args.as_ptr() as *mut f64;
        std_cpp2rust_expected_storage_double__std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_2_1(&raw mut (*this).__base,  *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_0)  , RvalueRef::bind(args )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
impl std_expected_double__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_15_2(
        this: *mut Self,
        mut _a0: std_cpp2rust_invoke_error_t,
        f: RvalueRef<FnPtr<fn(*mut Vec<libc::c_char>, ParameterObject<ParseError>)>>,
        error: RvalueRef<ParseError>,
    ) {
        let f = f.as_ptr() as *mut FnPtr<fn(*mut Vec<libc::c_char>, ParameterObject<ParseError>)>;
        let error = error.as_ptr() as *mut ParseError;
        std_cpp2rust_expected_storage_double__std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_5_2(&raw mut (*this).__base, <std_cpp2rust_invoke_error_t >::default() , RvalueRef::bind(f ), RvalueRef::bind(error )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
static mut trivial__58: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (false) });
static mut copies__59: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut moves__60: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut copy_assigns__61: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && ((true) || (true)) });
static mut move_assigns__62: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && ((true) || (true)) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_expected_double__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub __base : std_cpp2rust_expected_storage_double__std_basic_string_char__std_char_traits_char___std_allocator_char____false_ , }
impl std_expected_double__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn operator_deref_28(this: LvalueRef<Self>) -> LvalueRef<f64> {
        let this =  this.as_ptr() as *mut std_expected_double__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        return LvalueRef::bind(&mut (*this).__base.anon_57.value_);
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this =  this.as_ptr() as *const std_expected_double__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        return ((*this).__base.state_ as i32)
            == (std_cpp2rust_expected_state_cpp2rust_expected_value as i32);
    }
    pub unsafe fn error_38(this: LvalueRef<Self>) -> LvalueRef<Vec<libc::c_char>> {
        let this =  this.as_ptr() as *mut std_expected_double__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        return LvalueRef::bind(
            &mut (*(&raw const (*this).__base.anon_57.error_)
                .cast_mut()
                .cast::<Vec<libc::c_char>>()),
        );
    }
}
impl std_expected_double__int_ {
    pub unsafe fn constructor_7_2(this: *mut Self, value: RvalueRef<f64>) {
        let value = value.as_ptr() as *mut f64;
        std_cpp2rust_expected_storage_double__int__true_::constructor_2_1(
            &raw mut (*this).__base,
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_0),
            RvalueRef::bind(value),
        );
    }
}
impl std_expected_double__int_ {
    pub unsafe fn constructor_10_1(this: *mut Self, mut _a0: std_in_place_t, args: RvalueRef<f64>) {
        let args = args.as_ptr() as *mut f64;
        std_cpp2rust_expected_storage_double__int__true_::constructor_2_1(
            &raw mut (*this).__base,
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_0),
            RvalueRef::bind(args),
        );
    }
}
static mut trivial__64: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut copies__66: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut moves__68: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut copy_assigns__70: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && ((true) || (true)) });
static mut move_assigns__73: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && ((true) || (true)) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_expected_double__int_ {
    pub __base: std_cpp2rust_expected_storage_double__int__true_,
}
impl std_expected_double__int_ {
    pub unsafe fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_expected_double__int_;
        return ((*this).__base.state_ as i32)
            == (std_cpp2rust_expected_state_cpp2rust_expected_value as i32);
    }
    pub unsafe fn value_34(this: LvalueRef<Self>) -> LvalueRef<f64> {
        let this = this.as_ptr() as *mut std_expected_double__int_;
        if !(std_expected_double__int_::has_value(LvalueRef::bind((this).cast_const()))) {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_bad_expected_access_int_ =
                        Box::leak(Box::new(<std_bad_expected_access_int_>::zero_init()));
                    std_bad_expected_access_int_::constructor_1(__p, (*this).__base.anon_63.error_);
                    __p
                },
                "bad_expected_access<int>",
                [
                    ("St19bad_expected_accessIiE", |__p| Box::new(__p)),
                    ("St19bad_expected_accessIvE", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_bad_expected_access_void_)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                    }),
                ],
            );
        }
        return LvalueRef::bind(&mut (*this).__base.anon_63.value_);
    }
}
impl std_expected_std_unique_ptr_int__std_default_delete_int____int_ {
    pub unsafe fn constructor_7_1(
        this: *mut Self,
        value: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let value = value.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        std_cpp2rust_expected_storage_std_unique_ptr_int__std_default_delete_int____int__false_::constructor_2_1(&raw mut (*this).__base,  *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_0)  , RvalueRef::bind(value )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
static mut trivial__76: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) && (true) });
static mut copies__78: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) && (true) });
static mut moves__80: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut copy_assigns__82: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) && (false) && (true) && ((true) || (true)) });
static mut move_assigns__85: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && ((true) || (true)) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_expected_std_unique_ptr_int__std_default_delete_int____int_ {
    pub __base:
        std_cpp2rust_expected_storage_std_unique_ptr_int__std_default_delete_int____int__false_,
}
impl std_expected_std_unique_ptr_int__std_default_delete_int____int_ {
    pub unsafe fn constructor_4(
        this: *mut Self,
        other: RvalueRef<std_expected_std_unique_ptr_int__std_default_delete_int____int_>,
    ) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let other =
            other.as_ptr() as *mut std_expected_std_unique_ptr_int__std_default_delete_int____int_;
        std_cpp2rust_expected_storage_std_unique_ptr_int__std_default_delete_int____int__false_::constructor_1(&raw mut (*this).__base) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        if std_expected_std_unique_ptr_int__std_default_delete_int____int_::has_value(
            LvalueRef::bind(&raw const (*other)),
        ) {
            std_expected_std_unique_ptr_int__std_default_delete_int____int_::construct_value_61_class_std_unique_ptr_int_ ( LvalueRef::bind(this ) , RvalueRef ::bind ( & mut (*(&raw const ( * other ) . __base . anon_75 . value_ ).cast_mut().cast::<std_unique_ptr_int__std_default_delete_int__ >()) ) , ) ;
        } else {
            std_expected_std_unique_ptr_int__std_default_delete_int____int_::construct_error_62_int(
                LvalueRef::bind(this),
                RvalueRef::bind(&mut (*other).__base.anon_75.error_),
            );
        }
    }
    pub unsafe fn operator_deref_28(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__> {
        let this =
            this.as_ptr() as *mut std_expected_std_unique_ptr_int__std_default_delete_int____int_;
        return LvalueRef::bind(
            &mut (*(&raw const (*this).__base.anon_75.value_)
                .cast_mut()
                .cast::<std_unique_ptr_int__std_default_delete_int__>()),
        );
    }
    pub unsafe fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this =
            this.as_ptr() as *const std_expected_std_unique_ptr_int__std_default_delete_int____int_;
        return ((*this).__base.state_ as i32)
            == (std_cpp2rust_expected_state_cpp2rust_expected_value as i32);
    }
    pub unsafe fn value_34(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__> {
        let this =
            this.as_ptr() as *mut std_expected_std_unique_ptr_int__std_default_delete_int____int_;
        if !(std_expected_std_unique_ptr_int__std_default_delete_int____int_::has_value(
            LvalueRef::bind((this).cast_const()),
        )) {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_bad_expected_access_int_ =
                        Box::leak(Box::new(<std_bad_expected_access_int_>::zero_init()));
                    std_bad_expected_access_int_::constructor_1(__p, (*this).__base.anon_75.error_);
                    __p
                },
                "bad_expected_access<int>",
                [
                    ("St19bad_expected_accessIiE", |__p| Box::new(__p)),
                    ("St19bad_expected_accessIvE", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_bad_expected_access_void_)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                    }),
                ],
            );
        }
        return LvalueRef::bind(
            &mut (*(&raw const (*this).__base.anon_75.value_)
                .cast_mut()
                .cast::<std_unique_ptr_int__std_default_delete_int__>()),
        );
    }
    pub unsafe fn value_36(
        this: RvalueRef<Self>,
    ) -> RvalueRef<std_unique_ptr_int__std_default_delete_int__> {
        let this =
            this.as_ptr() as *mut std_expected_std_unique_ptr_int__std_default_delete_int____int_;
        if !(std_expected_std_unique_ptr_int__std_default_delete_int____int_::has_value(
            LvalueRef::bind((this).cast_const()),
        )) {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_bad_expected_access_int_ =
                        Box::leak(Box::new(<std_bad_expected_access_int_>::zero_init()));
                    std_bad_expected_access_int_::constructor_1(__p, (*this).__base.anon_75.error_);
                    __p
                },
                "bad_expected_access<int>",
                [
                    ("St19bad_expected_accessIiE", |__p| Box::new(__p)),
                    ("St19bad_expected_accessIvE", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_bad_expected_access_void_)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                    }),
                ],
            );
        }
        return RvalueRef::bind(
            &mut (*(&raw const (*this).__base.anon_75.value_)
                .cast_mut()
                .cast::<std_unique_ptr_int__std_default_delete_int__>()),
        );
    }
    unsafe fn construct_value_61_class_std_unique_ptr_int_(
        this: LvalueRef<Self>,
        args: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let this =
            this.as_ptr() as *mut std_expected_std_unique_ptr_int__std_default_delete_int____int_;
        let args = args.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        __cpp2rust_construct_5(
            LvalueRef::bind(
                &mut (*(&raw const (*this).__base.anon_75.value_)
                    .cast_mut()
                    .cast::<std_unique_ptr_int__std_default_delete_int__>()),
            ),
            RvalueRef::bind(args),
        );
        (*this).__base.state_ = std_cpp2rust_expected_state_cpp2rust_expected_value;
    }
    unsafe fn construct_error_62_int(this: LvalueRef<Self>, args: RvalueRef<i32>) {
        let this =
            this.as_ptr() as *mut std_expected_std_unique_ptr_int__std_default_delete_int____int_;
        let args = args.as_ptr() as *mut i32;
        __cpp2rust_construct_7(
            LvalueRef::bind(&mut (*this).__base.anon_75.error_),
            RvalueRef::bind(args),
        );
        (*this).__base.state_ = std_cpp2rust_expected_state_cpp2rust_expected_error;
    }
}
impl std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_10_1(
        this: *mut Self,
        mut _a0: std_unexpect_t,
        args: RvalueRef<Vec<libc::c_char>>,
    ) {
        let args = args.as_ptr() as *mut Vec<libc::c_char>;
        std_cpp2rust_expected_error_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_2_1(&raw mut (*this).__base,  *std::cell::LazyCell::force_mut(&mut *&raw mut unexpect_20)  , RvalueRef::bind(args )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
impl std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_12_2(
        this: *mut Self,
        mut _a0: std_cpp2rust_invoke_value_t,
        f: RvalueRef<FnPtr<fn(i32)>>,
        args: RvalueRef<i32>,
    ) {
        let f = f.as_ptr() as *mut FnPtr<fn(i32)>;
        let args = args.as_ptr() as *mut i32;
        std_cpp2rust_expected_error_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_1(&raw mut (*this).__base) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        __invoke_18(RvalueRef::bind(f), RvalueRef::bind(args));
    }
}
static mut trivial__88: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { false });
static mut copy_assigns__89: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut move_assigns__90: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub __base : std_cpp2rust_expected_error_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ , }
impl std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std_cpp2rust_expected_error_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_1(&raw mut (*this).__base) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
    pub unsafe fn emplace(this: LvalueRef<Self>) {
        let this =  this.as_ptr() as *mut std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        if (*this).__base.has_error_ {
            (*this).__base.has_error_ = false;
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                &raw mut (*(&raw const (*this).__base.anon_87.error_)
                    .cast_mut()
                    .cast::<Vec<libc::c_char>>()),
            ));
        }
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this =  this.as_ptr() as *const std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        return !((*this).__base.has_error_);
    }
    pub unsafe fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this =  this.as_ptr() as *const std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        return !((*this).__base.has_error_);
    }
    pub unsafe fn error_26(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Vec<libc::c_char>>> {
        let this =  this.as_ptr() as *const std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        return LvalueRef::bind(
            &(*(&raw const (*this).__base.anon_87.error_)
                .cast_mut()
                .cast::<Vec<libc::c_char>>()),
        );
    }
    pub unsafe fn error_27(this: LvalueRef<Self>) -> LvalueRef<Vec<libc::c_char>> {
        let this =  this.as_ptr() as *mut std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        return LvalueRef::bind(
            &mut (*(&raw const (*this).__base.anon_87.error_)
                .cast_mut()
                .cast::<Vec<libc::c_char>>()),
        );
    }
    pub unsafe fn operator_assign_18_const_char_ptr(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unexpected_const_char_ptr_>,
    ) -> LvalueRef<
        std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___,
    > {
        let this =  this.as_ptr() as *mut std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        let other = other.as_ptr() as *mut std_unexpected_const_char_ptr_;
        std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___::assign_error_48_const_char_ptr ( LvalueRef::bind(this ) , RvalueRef ::bind (  (std_unexpected_const_char_ptr_::error_11 ( RvalueRef::bind(&raw mut ( * other ) ) , ) ).as_ptr() as *mut *const libc::c_char   ) , ) ;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn and_then_32_class__lambda_at_expected_values_cpp_95_23_(
        this: LvalueRef<Self>,
        __return: *mut std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___,
        f: RvalueRef<FnPtr<fn(*mut std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ ,)> >,
    ) {
        let this =  this.as_ptr() as *mut std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        let f =  f.as_ptr() as *mut FnPtr<fn(*mut std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ ,)>  ;
        const _: () = assert!(
            true,
            "cpp2rust_is_expected<Result>::value &&\n                  is_same_v<typename Result::error_type, E>"
        );;
        if !((*this).__base.has_error_) {
            __invoke_17(__return, RvalueRef::bind(f));
            return;
        }
        std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_12_1(__return,  *std::cell::LazyCell::force_mut(&mut *&raw mut unexpect_20)  , LvalueRef::bind(& mut (*(&raw const ( * this ) . __base . anon_87 . error_ ).cast_mut().cast::<Vec<libc::c_char> >()) )) ;
        return;
    }
    unsafe fn assign_error_48_const_char_ptr(
        this: LvalueRef<Self>,
        error: RvalueRef<*const libc::c_char>,
    ) {
        let this =  this.as_ptr() as *mut std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        let error = error.as_ptr() as *mut *const libc::c_char;
        if (*this).__base.has_error_ {
            {
                let mut __tmp_6 = { *error };
                let mut __s = ::std::slice::from_raw_parts(__tmp_6, libc::strlen(__tmp_6)).to_vec();
                __s.push(0);
                (*(&raw const (*this).__base.anon_87.error_)
                    .cast_mut()
                    .cast::<Vec<libc::c_char>>()) = __s;
            };
        } else {
            std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___::construct_error_49_const_char_ptr ( LvalueRef::bind(this ) , RvalueRef ::bind ( error ) , ) ;
        }
    }
    unsafe fn construct_error_49_const_char_ptr(
        this: LvalueRef<Self>,
        args: RvalueRef<*const libc::c_char>,
    ) {
        let this =  this.as_ptr() as *mut std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        let args = args.as_ptr() as *mut *const libc::c_char;
        __cpp2rust_construct_9(
            LvalueRef::bind(
                &mut (*(&raw const (*this).__base.anon_87.error_)
                    .cast_mut()
                    .cast::<Vec<libc::c_char>>()),
            ),
            RvalueRef::bind(args),
        );
        (*this).__base.has_error_ = true;
    }
}
impl std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_7_2(this: *mut Self, value: RvalueRef<i32>) {
        let value = value.as_ptr() as *mut i32;
        std_cpp2rust_expected_storage_int__std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_2_1(&raw mut (*this).__base,  *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_0)  , RvalueRef::bind(value )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
impl std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_12_1(
        this: *mut Self,
        mut _a0: std_unexpect_t,
        args: LvalueRef<Vec<libc::c_char>>,
    ) {
        let args = args.as_ptr() as *mut Vec<libc::c_char>;
        std_cpp2rust_expected_storage_int__std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_4_2(&raw mut (*this).__base,  *std::cell::LazyCell::force_mut(&mut *&raw mut unexpect_20)  , LvalueRef::bind(args )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
static mut trivial__92: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (false) });
static mut copies__93: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut moves__94: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut copy_assigns__95: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && ((true) || (true)) });
static mut move_assigns__96: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && ((true) || (true)) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub __base : std_cpp2rust_expected_storage_int__std_basic_string_char__std_char_traits_char___std_allocator_char____false_ , }
impl std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this =  this.as_ptr() as *const std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        return ((*this).__base.state_ as i32)
            == (std_cpp2rust_expected_state_cpp2rust_expected_value as i32);
    }
    pub unsafe fn transform_55_class__lambda_at_expected_values_cpp_98_26_(
        this: RvalueRef<Self>,
        __return: *mut std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___,
        f: RvalueRef<FnPtr<fn(i32)>>,
    ) {
        let this =  this.as_ptr() as *mut std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        let f = f.as_ptr() as *mut FnPtr<fn(i32)>;
        if std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(( this ) .cast_const() ) , ) { std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_12_2(__return, <std_cpp2rust_invoke_value_t >::default() , RvalueRef::bind(f ), RvalueRef::bind(& mut ( * this ) . __base . anon_91 . value_ )) ;
return ;
;
}
        std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_10_1(__return,  *std::cell::LazyCell::force_mut(&mut *&raw mut unexpect_20)  , RvalueRef::bind(& mut (*(&raw const ( * this ) . __base . anon_91 . error_ ).cast_mut().cast::<Vec<libc::c_char> >()) )) ;
        return;
    }
}
impl std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_6_1(
        this: *mut Self,
        other: RvalueRef<std_expected_int__const_char_ptr_>,
    ) {
        let other = other.as_ptr() as *mut std_expected_int__const_char_ptr_;
        std_cpp2rust_expected_storage_long__std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_1(&raw mut (*this).__base) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        if std_expected_int__const_char_ptr_::has_value(LvalueRef::bind(&raw const (*other))) {
            std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___::construct_value_61_int ( LvalueRef::bind(this ) , RvalueRef ::bind ( & mut ( * ((std_expected_int__const_char_ptr_ :: operator_deref_30 ( RvalueRef::bind(&raw mut ( * other ) ) , ) ).as_ptr() as *mut i32 ) ) ) , ) ;
        } else {
            std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___::construct_error_62_const_char_ptr ( LvalueRef::bind(this ) , RvalueRef ::bind (  (std_expected_int__const_char_ptr_::error_40 ( RvalueRef::bind(&raw mut ( * other ) ) , ) ).as_ptr() as *mut *const libc::c_char   ) , ) ;
        }
    }
}
static mut trivial__98: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (false) });
static mut copies__100: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut moves__102: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut copy_assigns__104: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && ((true) || (true)) });
static mut move_assigns__107: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && ((true) || (true)) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub __base : std_cpp2rust_expected_storage_long__std_basic_string_char__std_char_traits_char___std_allocator_char____false_ , }
impl std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn operator_deref_27(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i64>> {
        let this =  this.as_ptr() as *const std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        return LvalueRef::bind(&(*this).__base.anon_97.value_);
    }
    pub unsafe fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this =  this.as_ptr() as *const std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        return ((*this).__base.state_ as i32)
            == (std_cpp2rust_expected_state_cpp2rust_expected_value as i32);
    }
    pub unsafe fn error_37(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Vec<libc::c_char>>> {
        let this =  this.as_ptr() as *const std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        return LvalueRef::bind(
            &(*(&raw const (*this).__base.anon_97.error_)
                .cast_mut()
                .cast::<Vec<libc::c_char>>()),
        );
    }
    unsafe fn construct_value_61_int(this: LvalueRef<Self>, args: RvalueRef<i32>) {
        let this =  this.as_ptr() as *mut std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        let args = args.as_ptr() as *mut i32;
        __cpp2rust_construct_11(
            LvalueRef::bind(&mut (*this).__base.anon_97.value_),
            RvalueRef::bind(args),
        );
        (*this).__base.state_ = std_cpp2rust_expected_state_cpp2rust_expected_value;
    }
    unsafe fn construct_error_62_const_char_ptr(
        this: LvalueRef<Self>,
        args: RvalueRef<*const libc::c_char>,
    ) {
        let this =  this.as_ptr() as *mut std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        let args = args.as_ptr() as *mut *const libc::c_char;
        __cpp2rust_construct_9(
            LvalueRef::bind(
                &mut (*(&raw const (*this).__base.anon_97.error_)
                    .cast_mut()
                    .cast::<Vec<libc::c_char>>()),
            ),
            RvalueRef::bind(args),
        );
        (*this).__base.state_ = std_cpp2rust_expected_state_cpp2rust_expected_error;
    }
}
impl std_expected_int__const_char_ptr_ {
    pub unsafe fn constructor_7_1(this: *mut Self, value: RvalueRef<i32>) {
        let value = value.as_ptr() as *mut i32;
        std_cpp2rust_expected_storage_int__const_char_ptr__true_::constructor_2_1(
            &raw mut (*this).__base,
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_0),
            RvalueRef::bind(value),
        );
    }
}
impl std_expected_int__const_char_ptr_ {
    pub unsafe fn constructor_12_2(
        this: *mut Self,
        mut _a0: std_unexpect_t,
        args: *const [libc::c_char; 2],
    ) {
        std_cpp2rust_expected_storage_int__const_char_ptr__true_::constructor_4_2(
            &raw mut (*this).__base,
            *std::cell::LazyCell::force_mut(&mut *&raw mut unexpect_20),
            args,
        );
    }
}
static mut trivial__110: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut copies__112: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut moves__114: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut copy_assigns__116: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && ((true) || (true)) });
static mut move_assigns__119: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && ((true) || (true)) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_expected_int__const_char_ptr_ {
    pub __base: std_cpp2rust_expected_storage_int__const_char_ptr__true_,
}
impl std_expected_int__const_char_ptr_ {
    pub unsafe fn operator_deref_30(this: RvalueRef<Self>) -> RvalueRef<i32> {
        let this = this.as_ptr() as *mut std_expected_int__const_char_ptr_;
        return RvalueRef::bind(&mut (*this).__base.anon_109.value_);
    }
    pub unsafe fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_expected_int__const_char_ptr_;
        return ((*this).__base.state_ as i32)
            == (std_cpp2rust_expected_state_cpp2rust_expected_value as i32);
    }
    pub unsafe fn error_40(this: RvalueRef<Self>) -> RvalueRef<*const libc::c_char> {
        let this = this.as_ptr() as *mut std_expected_int__const_char_ptr_;
        return RvalueRef::bind(&mut (*this).__base.anon_109.error_);
    }
}
impl std_expected_void__int_ {
    pub unsafe fn constructor_10_1(this: *mut Self, mut _a0: std_unexpect_t, args: RvalueRef<i32>) {
        let args = args.as_ptr() as *mut i32;
        std_cpp2rust_expected_error_storage_int__true_::constructor_2_1(
            &raw mut (*this).__base,
            *std::cell::LazyCell::force_mut(&mut *&raw mut unexpect_20),
            RvalueRef::bind(args),
        );
    }
}
static mut trivial__122: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { true });
static mut copy_assigns__123: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut move_assigns__124: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_expected_void__int_ {
    pub __base: std_cpp2rust_expected_error_storage_int__true_,
}
impl std_expected_void__int_ {
    pub unsafe fn value_25(this: RvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_expected_void__int_;
        if (*this).__base.has_error_ {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_bad_expected_access_int_ =
                        Box::leak(Box::new(<std_bad_expected_access_int_>::zero_init()));
                    std_bad_expected_access_int_::constructor_1(
                        __p,
                        (*this).__base.anon_121.error_,
                    );
                    __p
                },
                "bad_expected_access<int>",
                [
                    ("St19bad_expected_accessIiE", |__p| Box::new(__p)),
                    ("St19bad_expected_accessIvE", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_bad_expected_access_void_)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                    }),
                ],
            );
        }
    }
}
impl std_expected_std_vector_int__std_allocator_int____int_ {
    pub unsafe fn constructor_11_1(
        this: *mut Self,
        mut _a0: std_in_place_t,
        list: ParameterObject<CxxInitializerList<i32>>,
    ) {
        let list = list.as_ptr() as *mut CxxInitializerList<i32>;
        std_cpp2rust_expected_storage_std_vector_int__std_allocator_int____int__false_::constructor_2_1(&raw mut (*this).__base,  *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_0)  , LvalueRef::bind(list )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
static mut trivial__126: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) && (true) });
static mut copies__128: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut moves__130: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut copy_assigns__132: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && ((true) || (true)) });
static mut move_assigns__135: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && ((true) || (true)) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_expected_std_vector_int__std_allocator_int____int_ {
    pub __base: std_cpp2rust_expected_storage_std_vector_int__std_allocator_int____int__false_,
}
impl std_expected_std_vector_int__std_allocator_int____int_ {
    pub unsafe fn operator_arrow_26(this: LvalueRef<Self>) -> *mut CxxVector<i32> {
        let this = this.as_ptr() as *mut std_expected_std_vector_int__std_allocator_int____int_;
        return &raw mut (*(&raw const (*this).__base.anon_125.value_)
            .cast_mut()
            .cast::<CxxVector<i32>>());
    }
    pub unsafe fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_expected_std_vector_int__std_allocator_int____int_;
        return ((*this).__base.state_ as i32)
            == (std_cpp2rust_expected_state_cpp2rust_expected_value as i32);
    }
    pub unsafe fn value_or_41_class_std_vector_int_(
        this: LvalueRef<Const<Self>>,
        __return: *mut CxxVector<i32>,
        other: RvalueRef<CxxVector<i32>>,
    ) {
        let this = this.as_ptr() as *const std_expected_std_vector_int__std_allocator_int____int_;
        let other = other.as_ptr() as *mut CxxVector<i32>;
        if std_expected_std_vector_int__std_allocator_int____int_::has_value(LvalueRef::bind(this))
        {
            Constructor::construct(
                __return,
                ((&raw const (*(&raw const (*this).__base.anon_125.value_)
                    .cast_mut()
                    .cast::<CxxVector<i32>>()))
                    .bind_lvalue_const(),),
            );
            return;
        }
        Constructor::construct(__return, ((other).bind_rvalue(),));
        return;
    }
}
impl std_expected_bool__int_ {
    pub unsafe fn constructor_7_1(this: *mut Self, value: RvalueRef<bool>) {
        let value = value.as_ptr() as *mut bool;
        std_cpp2rust_expected_storage_bool__int__true_::constructor_2_1(
            &raw mut (*this).__base,
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_0),
            RvalueRef::bind(value),
        );
    }
}
static mut trivial__138: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut copies__140: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut moves__142: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut copy_assigns__144: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && ((true) || (true)) });
static mut move_assigns__147: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && ((true) || (true)) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_expected_bool__int_ {
    pub __base: std_cpp2rust_expected_storage_bool__int__true_,
}
impl std_expected_bool__int_ {
    pub unsafe fn operator_deref_28(this: LvalueRef<Self>) -> LvalueRef<bool> {
        let this = this.as_ptr() as *mut std_expected_bool__int_;
        return LvalueRef::bind(&mut (*this).__base.anon_137.value_);
    }
    pub unsafe fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_expected_bool__int_;
        return ((*this).__base.state_ as i32)
            == (std_cpp2rust_expected_state_cpp2rust_expected_value as i32);
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_bad_expected_access_void_ {
    pub __base: std_exception,
}
impl std_bad_expected_access_void_ {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_expected_access_void_>(c"St19bad_expected_accessIvE"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_bad_expected_access_void_, __base)
                as *mut std_bad_expected_access_void_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_bad_expected_access_void_>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_bad_expected_access_void_, __base)
                as *mut std_bad_expected_access_void_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_bad_expected_access_void_, __base)
                as *mut std_bad_expected_access_void_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_bad_expected_access_void_::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_bad_expected_access_void_,
                __base
            )
                as *const std_bad_expected_access_void_))
        },
    };
    pub unsafe fn what_virtual(
        this: LvalueRef<Const<std_bad_expected_access_void_>>,
    ) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std_bad_expected_access_void_,
            __base
        ) as *const std_exception))
    }
}
impl std_bad_expected_access_void_ {
    unsafe fn delete_virtual(__p: *mut std_bad_expected_access_void_) {
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_bad_expected_access_void_ {
    unsafe fn destroy_virtual(this: LvalueRef<std_bad_expected_access_void_>) {
        let __p = this.as_ptr() as *mut std_bad_expected_access_void_;
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_bad_expected_access_void_ {
    unsafe fn constructor_1(this: *mut Self) {
        std_exception::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std_bad_expected_access_void_::__VTABLE_0));
    }
    unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_bad_expected_access_void_>>) {
        let _a0 = _a0.as_ptr() as *const std_bad_expected_access_void_;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std_bad_expected_access_void_::__VTABLE_0));
    }
    unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std_bad_expected_access_void_>) {
        let _a0 = _a0.as_ptr() as *mut std_bad_expected_access_void_;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std_bad_expected_access_void_::__VTABLE_0));
    }
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_bad_expected_access_void_;
        return c"bad access to std::expected without expected value".as_ptr();
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_bad_expected_access_int_ {
    pub __base: std_bad_expected_access_void_,
    error_: i32,
}
impl std_bad_expected_access_int_ {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_expected_access_int_>(c"St19bad_expected_accessIiE"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_bad_expected_access_int_, __base.__base)
                as *mut std_bad_expected_access_int_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_bad_expected_access_int_>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_bad_expected_access_void_>() {
                return (base_ptr!(__p, __base) as *mut std_bad_expected_access_void_).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_bad_expected_access_int_, __base.__base)
                as *mut std_bad_expected_access_int_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_bad_expected_access_int_, __base.__base)
                as *mut std_bad_expected_access_int_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_bad_expected_access_void_::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_bad_expected_access_void_,
                __base
            )
                as *const std_bad_expected_access_void_))
        },
    };
}
impl std_bad_expected_access_int_ {
    unsafe fn delete_virtual(__p: *mut std_bad_expected_access_int_) {
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_bad_expected_access_int_ {
    unsafe fn destroy_virtual(this: LvalueRef<std_bad_expected_access_int_>) {
        let __p = this.as_ptr() as *mut std_bad_expected_access_int_;
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_bad_expected_access_int_ {
    pub unsafe fn constructor_1(this: *mut Self, mut error: i32) {
        std_bad_expected_access_void_::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr)
            .write(VPtr::new(&std_bad_expected_access_int_::__VTABLE_0));
        (&raw mut (*this).error_).write(error);
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std_bad_expected_access_int_>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std_bad_expected_access_int_;
        std_bad_expected_access_void_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr)
            .write(VPtr::new(&std_bad_expected_access_int_::__VTABLE_0));
        (&raw mut (*this).error_).write((*_a0).error_);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_bad_expected_access_int_>) {
        let _a0 = _a0.as_ptr() as *mut std_bad_expected_access_int_;
        std_bad_expected_access_void_::constructor_3(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr)
            .write(VPtr::new(&std_bad_expected_access_int_::__VTABLE_0));
        (&raw mut (*this).error_).write((*_a0).error_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_bad_expected_access_ParseError_ {
    pub __base: std_bad_expected_access_void_,
    error_: ParseError,
}
impl std_bad_expected_access_ParseError_ {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_expected_access_ParseError_>(
            c"St19bad_expected_accessI10ParseErrorE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_bad_expected_access_ParseError_, __base.__base)
                as *mut std_bad_expected_access_ParseError_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_bad_expected_access_ParseError_>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_bad_expected_access_void_>() {
                return (base_ptr!(__p, __base) as *mut std_bad_expected_access_void_).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_bad_expected_access_ParseError_, __base.__base)
                as *mut std_bad_expected_access_ParseError_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_bad_expected_access_ParseError_, __base.__base)
                as *mut std_bad_expected_access_ParseError_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_bad_expected_access_void_::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_bad_expected_access_void_,
                __base
            )
                as *const std_bad_expected_access_void_))
        },
    };
}
impl std_bad_expected_access_ParseError_ {
    unsafe fn delete_virtual(__p: *mut std_bad_expected_access_ParseError_) {
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_bad_expected_access_ParseError_ {
    unsafe fn destroy_virtual(this: LvalueRef<std_bad_expected_access_ParseError_>) {
        let __p = this.as_ptr() as *mut std_bad_expected_access_ParseError_;
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_bad_expected_access_ParseError_ {
    pub unsafe fn constructor_1(this: *mut Self, error: ParameterObject<ParseError>) {
        let error = error.as_ptr() as *mut ParseError;
        std_bad_expected_access_void_::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr)
            .write(VPtr::new(&std_bad_expected_access_ParseError_::__VTABLE_0));
        ParseError::constructor_3(&raw mut (*this).error_, RvalueRef::bind(error));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).error_));
            }
        });
    }
    pub unsafe fn error_3(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<ParseError>> {
        let this = this.as_ptr() as *const std_bad_expected_access_ParseError_;
        return LvalueRef::bind(&(*this).error_);
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std_bad_expected_access_ParseError_>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std_bad_expected_access_ParseError_;
        std_bad_expected_access_void_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr)
            .write(VPtr::new(&std_bad_expected_access_ParseError_::__VTABLE_0));
        (&raw mut (*this).error_).write((*_a0).error_.clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).error_));
            }
        });
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std_bad_expected_access_ParseError_>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std_bad_expected_access_ParseError_;
        std_bad_expected_access_void_::constructor_3(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr)
            .write(VPtr::new(&std_bad_expected_access_ParseError_::__VTABLE_0));
        ParseError::constructor_3(&raw mut (*this).error_, RvalueRef::bind(&mut (*_a0).error_));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).error_));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_unexpect_t {
    __empty: EmptyObject,
}
pub static mut unexpect_20: std::cell::LazyCell<std_unexpect_t> =
    std::cell::LazyCell::new(|| unsafe { <std_unexpect_t>::default() });
impl std_unexpected_std_basic_string_char__std_char_traits_char___std_allocator_char___ {}
impl std_unexpected_const_char_ptr_ {}
impl std_unexpected_const_char_ptr_ {}
impl std_unexpected_ParseError_ {}
impl std_unexpected_ParseError_ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_cpp2rust_expected_unusable_true_ {
    __empty: EmptyObject,
}
impl std_cpp2rust_expected_unusable_true_ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_cpp2rust_expected_unusable_false_ {
    __empty: EmptyObject,
}
impl std_cpp2rust_expected_unusable_false_ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_cpp2rust_invoke_value_t {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_cpp2rust_invoke_error_t {
    __empty: EmptyObject,
}
pub static mut cpp2rust_is_trivial_in_expected_23: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) && (false) && (false) && (false) && (false) });
pub static mut cpp2rust_is_trivial_in_expected_24: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) && (false) && (false) && (false) && (false) });
pub static mut cpp2rust_is_trivial_in_expected_41: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && (true) && (true) });
pub static mut cpp2rust_is_trivial_in_expected_42: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) && (false) && (false) && (false) && (false) });
pub static mut cpp2rust_is_trivial_in_expected_65: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && (true) && (true) });
pub static mut cpp2rust_is_trivial_in_expected_77: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) && (false) && (false) && (false) && (false) });
pub static mut cpp2rust_is_trivial_in_expected_111: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && (true) && (true) });
pub static mut cpp2rust_is_trivial_in_expected_99: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && (true) && (true) });
pub static mut cpp2rust_is_trivial_in_expected_127: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) && (false) && (false) && (false) && (false) });
pub static mut cpp2rust_is_trivial_in_expected_139: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && (true) && (true) });
pub type std_cpp2rust_expected_state = u8;
pub const std_cpp2rust_expected_state_cpp2rust_expected_error: std_cpp2rust_expected_state = 0;
pub const std_cpp2rust_expected_state_cpp2rust_expected_value: std_cpp2rust_expected_state = 1;
pub const std_cpp2rust_expected_state_cpp2rust_expected_none: std_cpp2rust_expected_state = 2;
impl std_cpp2rust_expected_storage_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { pub unsafe fn constructor_2_2(this: *mut Self, mut _a0: std_in_place_t , args: RvalueRef<Vec<libc::c_char> >, ) { let args =  args.as_ptr() as *mut Vec<libc::c_char>  ; (&raw mut (*this).anon_21).write(unsafe { std::mem::zeroed() }); { temporary!(__tmp_7: Vec<libc::c_char> = ZeroInitialization::zero_init());Noisy::constructor_1((&raw const (*(&raw mut (*this).anon_21)).value_).cast_mut().cast::<Noisy >(), ParameterObject::bind(temporary!(__tmp_7 = std::mem::replace( &mut ( * args )  , vec![0]) )) ) } ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_21));
 } }); (&raw mut (*this).state_).write(std_cpp2rust_expected_state_cpp2rust_expected_value ); } }
impl std_cpp2rust_expected_storage_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { pub unsafe fn constructor_4_1(this: *mut Self, mut _a0: std_unexpect_t , args: RvalueRef<*const libc::c_char >, ) { let args =  args.as_ptr() as *mut *const libc::c_char  ; (&raw mut (*this).anon_21).write(anon_21 { error_ : ::std::mem::ManuallyDrop::new ( { let mut __tmp_8 = {   * args    }; std::slice::from_raw_parts( __tmp_8  , (0..).take_while(|&i| *(__tmp_8 ).add(i) != 0).count() + 1).to_vec() } ) } ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_21));
 } }); (&raw mut (*this).state_).write(std_cpp2rust_expected_state_cpp2rust_expected_error ); } }
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
pub union anon_21 {
    pub none_: libc::c_char,
    pub value_: ::std::mem::ManuallyDrop<Noisy>,
    pub error_: ::std::mem::ManuallyDrop<Vec<libc::c_char>>,
}
impl Default for anon_21 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_cpp2rust_expected_storage_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char____false_
{
    pub anon_21: anon_21,
    pub state_: std_cpp2rust_expected_state,
}
impl std_cpp2rust_expected_storage_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { }
impl Destructible for std_cpp2rust_expected_storage_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std_cpp2rust_expected_storage_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char____false_  ; if   (   ( * this ) . state_ as i32   ) == (   std_cpp2rust_expected_state_cpp2rust_expected_value as i32   )   { <Noisy as Destructible>::destroy ( LvalueRef::bind(&raw mut (*(&raw const ( * this ) . anon_21 . value_ ).cast_mut().cast::<Noisy >()) ) , ) ;
} else if   (   ( * this ) . state_ as i32   ) == (   std_cpp2rust_expected_state_cpp2rust_expected_error as i32   )   { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*(&raw const ( * this ) . anon_21 . error_ ).cast_mut().cast::<Vec<libc::c_char> >()) )) ;
} Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_21));
} }
impl std_cpp2rust_expected_storage_double__ParseError__false_ {
    pub unsafe fn constructor_2_1(this: *mut Self, mut _a0: std_in_place_t, args: RvalueRef<f64>) {
        let args = args.as_ptr() as *mut f64;
        (&raw mut (*this).anon_39).write(anon_39 { value_: (*args) });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_39));
            }
        });
        (&raw mut (*this).state_).write(std_cpp2rust_expected_state_cpp2rust_expected_value);
    }
}
impl std_cpp2rust_expected_storage_double__ParseError__false_ {
    pub unsafe fn constructor_3_3(
        this: *mut Self,
        mut _a0: std_cpp2rust_invoke_value_t,
        f: RvalueRef<FnPtr<fn(f64) -> f64>>,
        args: RvalueRef<f64>,
    ) {
        let f = f.as_ptr() as *mut FnPtr<fn(f64) -> f64>;
        let args = args.as_ptr() as *mut f64;
        (&raw mut (*this).anon_39).write(anon_39 {
            value_: __invoke_14(RvalueRef::bind(f), RvalueRef::bind(args)),
        });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_39));
            }
        });
        (&raw mut (*this).state_).write(std_cpp2rust_expected_state_cpp2rust_expected_value);
    }
}
impl std_cpp2rust_expected_storage_double__ParseError__false_ {
    pub unsafe fn constructor_4_2(
        this: *mut Self,
        mut _a0: std_unexpect_t,
        args: RvalueRef<ParseError>,
    ) {
        let args = args.as_ptr() as *mut ParseError;
        (&raw mut (*this).anon_39).write(unsafe { std::mem::zeroed() });
        ParseError::constructor_3(
            (&raw const (*(&raw mut (*this).anon_39)).error_)
                .cast_mut()
                .cast::<ParseError>(),
            RvalueRef::bind(args),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_39));
            }
        });
        (&raw mut (*this).state_).write(std_cpp2rust_expected_state_cpp2rust_expected_error);
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
pub union anon_39 {
    pub none_: libc::c_char,
    pub value_: f64,
    pub error_: ::std::mem::ManuallyDrop<ParseError>,
}
impl Default for anon_39 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_cpp2rust_expected_storage_double__ParseError__false_ {
    pub anon_39: anon_39,
    pub state_: std_cpp2rust_expected_state,
}
impl std_cpp2rust_expected_storage_double__ParseError__false_ {}
impl Destructible for std_cpp2rust_expected_storage_double__ParseError__false_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_cpp2rust_expected_storage_double__ParseError__false_;
        if ((*this).state_ as i32) == (std_cpp2rust_expected_state_cpp2rust_expected_value as i32) {
        } else if ((*this).state_ as i32)
            == (std_cpp2rust_expected_state_cpp2rust_expected_error as i32)
        {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                &raw mut (*(&raw const (*this).anon_39.error_)
                    .cast_mut()
                    .cast::<ParseError>()),
            ));
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_39));
    }
}
impl std_cpp2rust_expected_storage_double__std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { pub unsafe fn constructor_2_1(this: *mut Self, mut _a0: std_in_place_t , args: RvalueRef<f64 >, ) { let args =  args.as_ptr() as *mut f64  ; (&raw mut (*this).anon_57).write(anon_57 { value_ : ( * args ) } ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_57));
 } }); (&raw mut (*this).state_).write(std_cpp2rust_expected_state_cpp2rust_expected_value ); } }
impl std_cpp2rust_expected_storage_double__std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { pub unsafe fn constructor_5_2(this: *mut Self, mut _a0: std_cpp2rust_invoke_error_t , f: RvalueRef<FnPtr<fn(*mut Vec<libc::c_char> ,ParameterObject<ParseError >,)> >, error: RvalueRef<ParseError >, ) { let f =  f.as_ptr() as *mut FnPtr<fn(*mut Vec<libc::c_char> ,ParameterObject<ParseError >,)>  ; let error =  error.as_ptr() as *mut ParseError  ; (&raw mut (*this).anon_57).write(unsafe { std::mem::zeroed() }); __invoke_15 ( (&raw const (*(&raw mut (*this).anon_57)).error_).cast_mut().cast::<Vec<libc::c_char> >() , RvalueRef ::bind ( f ) , RvalueRef ::bind ( error ) , ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_57));
 } }); (&raw mut (*this).state_).write(std_cpp2rust_expected_state_cpp2rust_expected_error ); } }
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
pub union anon_57 {
    pub none_: libc::c_char,
    pub value_: f64,
    pub error_: ::std::mem::ManuallyDrop<Vec<libc::c_char>>,
}
impl Default for anon_57 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_cpp2rust_expected_storage_double__std_basic_string_char__std_char_traits_char___std_allocator_char____false_
{
    pub anon_57: anon_57,
    pub state_: std_cpp2rust_expected_state,
}
impl std_cpp2rust_expected_storage_double__std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { }
impl Destructible for std_cpp2rust_expected_storage_double__std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std_cpp2rust_expected_storage_double__std_basic_string_char__std_char_traits_char___std_allocator_char____false_  ; if   (   ( * this ) . state_ as i32   ) == (   std_cpp2rust_expected_state_cpp2rust_expected_value as i32   )   { ;
} else if   (   ( * this ) . state_ as i32   ) == (   std_cpp2rust_expected_state_cpp2rust_expected_error as i32   )   { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*(&raw const ( * this ) . anon_57 . error_ ).cast_mut().cast::<Vec<libc::c_char> >()) )) ;
} Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_57));
} }
impl std_cpp2rust_expected_storage_double__int__true_ {
    pub unsafe fn constructor_2_1(this: *mut Self, mut _a0: std_in_place_t, args: RvalueRef<f64>) {
        let args = args.as_ptr() as *mut f64;
        (&raw mut (*this).anon_63).write(anon_63 { value_: (*args) });
        (&raw mut (*this).state_).write(std_cpp2rust_expected_state_cpp2rust_expected_value);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union anon_63 {
    pub none_: libc::c_char,
    pub value_: f64,
    pub error_: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_cpp2rust_expected_storage_double__int__true_ {
    pub anon_63: anon_63,
    pub state_: std_cpp2rust_expected_state,
}
impl std_cpp2rust_expected_storage_double__int__true_ {}
impl std_cpp2rust_expected_storage_std_unique_ptr_int__std_default_delete_int____int__false_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std_in_place_t,
        args: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let args = args.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        (&raw mut (*this).anon_75).write(unsafe { std::mem::zeroed() });
        std_unique_ptr_int__std_default_delete_int__::constructor_6(
            (&raw const (*(&raw mut (*this).anon_75)).value_)
                .cast_mut()
                .cast::<std_unique_ptr_int__std_default_delete_int__>(),
            RvalueRef::bind(args),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_75));
            }
        });
        (&raw mut (*this).state_).write(std_cpp2rust_expected_state_cpp2rust_expected_value);
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
pub union anon_75 {
    pub none_: libc::c_char,
    pub value_: ::std::mem::ManuallyDrop<std_unique_ptr_int__std_default_delete_int__>,
    pub error_: i32,
}
impl Default for anon_75 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_cpp2rust_expected_storage_std_unique_ptr_int__std_default_delete_int____int__false_ {
    pub anon_75: anon_75,
    pub state_: std_cpp2rust_expected_state,
}
impl std_cpp2rust_expected_storage_std_unique_ptr_int__std_default_delete_int____int__false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).anon_75).write(anon_75 {
            none_: (0 as libc::c_char),
        });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_75));
            }
        });
        (&raw mut (*this).state_).write(std_cpp2rust_expected_state_cpp2rust_expected_none);
    }
}
impl Destructible
    for std_cpp2rust_expected_storage_std_unique_ptr_int__std_default_delete_int____int__false_
{
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this =  this.as_ptr() as *mut std_cpp2rust_expected_storage_std_unique_ptr_int__std_default_delete_int____int__false_  ;
        if ((*this).state_ as i32) == (std_cpp2rust_expected_state_cpp2rust_expected_value as i32) {
            <std_unique_ptr_int__std_default_delete_int__ as Destructible>::destroy(
                LvalueRef::bind(
                    &raw mut (*(&raw const (*this).anon_75.value_)
                        .cast_mut()
                        .cast::<std_unique_ptr_int__std_default_delete_int__>()),
                ),
            );
        } else if ((*this).state_ as i32)
            == (std_cpp2rust_expected_state_cpp2rust_expected_error as i32)
        {
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_75));
    }
}
impl std_cpp2rust_expected_storage_int__std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { pub unsafe fn constructor_2_1(this: *mut Self, mut _a0: std_in_place_t , args: RvalueRef<i32 >, ) { let args =  args.as_ptr() as *mut i32  ; (&raw mut (*this).anon_91).write(anon_91 { value_ : ( * args ) } ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_91));
 } }); (&raw mut (*this).state_).write(std_cpp2rust_expected_state_cpp2rust_expected_value ); } }
impl std_cpp2rust_expected_storage_int__std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { pub unsafe fn constructor_4_2(this: *mut Self, mut _a0: std_unexpect_t , args: LvalueRef<Vec<libc::c_char> >, ) { let args =  args.as_ptr() as *mut Vec<libc::c_char>  ; (&raw mut (*this).anon_91).write(anon_91 { error_ : ::std::mem::ManuallyDrop::new ( (  * args   ).clone() ) } ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_91));
 } }); (&raw mut (*this).state_).write(std_cpp2rust_expected_state_cpp2rust_expected_error ); } }
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
pub union anon_91 {
    pub none_: libc::c_char,
    pub value_: i32,
    pub error_: ::std::mem::ManuallyDrop<Vec<libc::c_char>>,
}
impl Default for anon_91 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_cpp2rust_expected_storage_int__std_basic_string_char__std_char_traits_char___std_allocator_char____false_
{
    pub anon_91: anon_91,
    pub state_: std_cpp2rust_expected_state,
}
impl std_cpp2rust_expected_storage_int__std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { }
impl Destructible for std_cpp2rust_expected_storage_int__std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std_cpp2rust_expected_storage_int__std_basic_string_char__std_char_traits_char___std_allocator_char____false_  ; if   (   ( * this ) . state_ as i32   ) == (   std_cpp2rust_expected_state_cpp2rust_expected_value as i32   )   { ;
} else if   (   ( * this ) . state_ as i32   ) == (   std_cpp2rust_expected_state_cpp2rust_expected_error as i32   )   { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*(&raw const ( * this ) . anon_91 . error_ ).cast_mut().cast::<Vec<libc::c_char> >()) )) ;
} Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_91));
} }
impl std_cpp2rust_expected_storage_int__const_char_ptr__true_ {
    pub unsafe fn constructor_2_1(this: *mut Self, mut _a0: std_in_place_t, args: RvalueRef<i32>) {
        let args = args.as_ptr() as *mut i32;
        (&raw mut (*this).anon_109).write(anon_109 { value_: (*args) });
        (&raw mut (*this).state_).write(std_cpp2rust_expected_state_cpp2rust_expected_value);
    }
}
impl std_cpp2rust_expected_storage_int__const_char_ptr__true_ {
    pub unsafe fn constructor_4_2(
        this: *mut Self,
        mut _a0: std_unexpect_t,
        args: *const [libc::c_char; 2],
    ) {
        (&raw mut (*this).anon_109).write(anon_109 {
            error_: (*args).as_ptr(),
        });
        (&raw mut (*this).state_).write(std_cpp2rust_expected_state_cpp2rust_expected_error);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union anon_109 {
    pub none_: libc::c_char,
    pub value_: i32,
    pub error_: *const libc::c_char,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_cpp2rust_expected_storage_int__const_char_ptr__true_ {
    pub anon_109: anon_109,
    pub state_: std_cpp2rust_expected_state,
}
impl std_cpp2rust_expected_storage_int__const_char_ptr__true_ {}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
pub union anon_97 {
    pub none_: libc::c_char,
    pub value_: i64,
    pub error_: ::std::mem::ManuallyDrop<Vec<libc::c_char>>,
}
impl Default for anon_97 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_cpp2rust_expected_storage_long__std_basic_string_char__std_char_traits_char___std_allocator_char____false_
{
    pub anon_97: anon_97,
    pub state_: std_cpp2rust_expected_state,
}
impl std_cpp2rust_expected_storage_long__std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).anon_97).write(anon_97 { none_ : (0 as libc::c_char) } ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_97));
 } }); (&raw mut (*this).state_).write(std_cpp2rust_expected_state_cpp2rust_expected_none ); } }
impl Destructible for std_cpp2rust_expected_storage_long__std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std_cpp2rust_expected_storage_long__std_basic_string_char__std_char_traits_char___std_allocator_char____false_  ; if   (   ( * this ) . state_ as i32   ) == (   std_cpp2rust_expected_state_cpp2rust_expected_value as i32   )   { ;
} else if   (   ( * this ) . state_ as i32   ) == (   std_cpp2rust_expected_state_cpp2rust_expected_error as i32   )   { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*(&raw const ( * this ) . anon_97 . error_ ).cast_mut().cast::<Vec<libc::c_char> >()) )) ;
} Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_97));
} }
impl std_cpp2rust_expected_storage_std_vector_int__std_allocator_int____int__false_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std_in_place_t,
        args: LvalueRef<CxxInitializerList<i32>>,
    ) {
        let args = args.as_ptr() as *mut CxxInitializerList<i32>;
        (&raw mut (*this).anon_125).write(unsafe { std::mem::zeroed() });
        Constructor::construct(
            (&raw const (*(&raw mut (*this).anon_125)).value_)
                .cast_mut()
                .cast::<CxxVector<i32>>(),
            ((&mut ((*args).clone())).bind_parameter_object(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_125));
            }
        });
        (&raw mut (*this).state_).write(std_cpp2rust_expected_state_cpp2rust_expected_value);
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
pub union anon_125 {
    pub none_: libc::c_char,
    pub value_: ::std::mem::ManuallyDrop<CxxVector<i32>>,
    pub error_: i32,
}
impl Default for anon_125 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_cpp2rust_expected_storage_std_vector_int__std_allocator_int____int__false_ {
    pub anon_125: anon_125,
    pub state_: std_cpp2rust_expected_state,
}
impl std_cpp2rust_expected_storage_std_vector_int__std_allocator_int____int__false_ {}
impl Destructible
    for std_cpp2rust_expected_storage_std_vector_int__std_allocator_int____int__false_
{
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_cpp2rust_expected_storage_std_vector_int__std_allocator_int____int__false_;
        if ((*this).state_ as i32) == (std_cpp2rust_expected_state_cpp2rust_expected_value as i32) {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                &raw mut (*(&raw const (*this).anon_125.value_)
                    .cast_mut()
                    .cast::<CxxVector<i32>>()),
            ));
        } else if ((*this).state_ as i32)
            == (std_cpp2rust_expected_state_cpp2rust_expected_error as i32)
        {
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_125));
    }
}
impl std_cpp2rust_expected_storage_bool__int__true_ {
    pub unsafe fn constructor_2_1(this: *mut Self, mut _a0: std_in_place_t, args: RvalueRef<bool>) {
        let args = args.as_ptr() as *mut bool;
        (&raw mut (*this).anon_137).write(anon_137 { value_: (*args) });
        (&raw mut (*this).state_).write(std_cpp2rust_expected_state_cpp2rust_expected_value);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union anon_137 {
    pub none_: libc::c_char,
    pub value_: bool,
    pub error_: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_cpp2rust_expected_storage_bool__int__true_ {
    pub anon_137: anon_137,
    pub state_: std_cpp2rust_expected_state,
}
impl std_cpp2rust_expected_storage_bool__int__true_ {}
impl std_cpp2rust_expected_error_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { pub unsafe fn constructor_2_1(this: *mut Self, mut _a0: std_unexpect_t , args: RvalueRef<Vec<libc::c_char> >, ) { let args =  args.as_ptr() as *mut Vec<libc::c_char>  ; (&raw mut (*this).anon_87).write(anon_87 { error_ : ::std::mem::ManuallyDrop::new ( std::mem::replace( &mut ( * args )  , vec![0]) ) } ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_87));
 } }); (&raw mut (*this).has_error_).write(true ); } }
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
pub union anon_87 {
    pub none_: libc::c_char,
    pub error_: ::std::mem::ManuallyDrop<Vec<libc::c_char>>,
}
impl Default for anon_87 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_cpp2rust_expected_error_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_
{
    pub anon_87: anon_87,
    pub has_error_: bool,
}
impl std_cpp2rust_expected_error_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).anon_87).write(anon_87 { none_ : (0 as libc::c_char) } ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_87));
 } }); (&raw mut (*this).has_error_).write(false ); } }
impl Destructible for std_cpp2rust_expected_error_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std_cpp2rust_expected_error_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_  ; if ( * this ) . has_error_ { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*(&raw const ( * this ) . anon_87 . error_ ).cast_mut().cast::<Vec<libc::c_char> >()) )) ;
} Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_87));
} }
impl std_cpp2rust_expected_error_storage_int__true_ {
    pub unsafe fn constructor_2_1(this: *mut Self, mut _a0: std_unexpect_t, args: RvalueRef<i32>) {
        let args = args.as_ptr() as *mut i32;
        (&raw mut (*this).anon_121).write(anon_121 { error_: (*args) });
        (&raw mut (*this).has_error_).write(true);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union anon_121 {
    pub none_: libc::c_char,
    pub error_: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_cpp2rust_expected_error_storage_int__true_ {
    pub anon_121: anon_121,
    pub has_error_: bool,
}
impl std_cpp2rust_expected_error_storage_int__true_ {}
impl std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___ {}
impl std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___ {}
impl std_expected_double__ParseError_ {}
impl std_expected_double__ParseError_ {}
impl std_expected_double__ParseError_ {}
impl std_expected_double__ParseError_ {}
impl std_expected_double__std_basic_string_char__std_char_traits_char___std_allocator_char___ {}
impl std_expected_double__std_basic_string_char__std_char_traits_char___std_allocator_char___ {}
impl std_expected_double__int_ {}
impl std_expected_double__int_ {}
impl std_expected_std_unique_ptr_int__std_default_delete_int____int_ {}
impl std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ {}
impl std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ {}
impl std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ {}
impl std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ {}
impl std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___ {}
impl std_expected_int__const_char_ptr_ {}
impl std_expected_int__const_char_ptr_ {}
impl std_expected_void__int_ {}
impl std_expected_std_vector_int__std_allocator_int____int_ {}
impl std_expected_bool__int_ {}
pub unsafe fn operator_eq_199(
    a: LvalueRef<
        Const<
            std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
    >,
    b: LvalueRef<
        Const<
            std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
    >,
) -> bool {
    let a =  a.as_ptr() as *const std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
    let b =  b.as_ptr() as *const std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
    if   (   std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(&raw const ( * a ) ) , ) as i32   ) != (   std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(&raw const ( * b ) ) , ) as i32   )   { return false ;
}
    return if std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(&raw const ( * a ) ) , ) {   (   * ((std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_deref_27 ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *const i64 )   ) == (   * ((std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_deref_27 ( LvalueRef::bind(&raw const ( * b ) ) , ) ).as_ptr() as *const i64 )   )   } else { (&( * ((std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___::error_37 ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) ) == (&( * ((std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___::error_37 ( LvalueRef::bind(&raw const ( * b ) ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) ) } ;
}
pub unsafe fn operator_eq_200(
    a: LvalueRef<
        Const<
            std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
    >,
    b: LvalueRef<Const<i64>>,
) -> bool {
    let a =  a.as_ptr() as *const std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
    let b = b.as_ptr() as *const i64;
    return ( std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(&raw const ( * a ) ) , ) ) && (   (   * ((std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_deref_27 ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *const i64 )   ) == (   * b   )   ) ;
}
pub unsafe fn operator_eq_201(
    a: LvalueRef<
        Const<
            std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
    >,
    b: LvalueRef<
        Const<std_unexpected_std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    >,
) -> bool {
    let a =  a.as_ptr() as *const std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
    let b =  b.as_ptr() as *const std_unexpected_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
    return ( ! ( std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(&raw const ( * a ) ) , ) ) ) && ( (&( * ((std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___::error_26 ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) ) == (&( * ((std_unexpected_std_basic_string_char__std_char_traits_char___std_allocator_char___::error_8 ( LvalueRef::bind(&raw const ( * b ) ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) ) ) ;
}
pub unsafe fn operator_eq_202(
    a: LvalueRef<
        Const<
            std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
    >,
    b: LvalueRef<
        Const<std_unexpected_std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    >,
) -> bool {
    let a =  a.as_ptr() as *const std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
    let b =  b.as_ptr() as *const std_unexpected_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
    return ( ! ( std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(&raw const ( * a ) ) , ) ) ) && ( (&( * ((std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___::error_37 ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) ) == (&( * ((std_unexpected_std_basic_string_char__std_char_traits_char___std_allocator_char___::error_8 ( LvalueRef::bind(&raw const ( * b ) ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) ) ) ;
}
pub unsafe fn swap_203(
    a: LvalueRef<
        std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___,
    >,
    b: LvalueRef<
        std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___,
    >,
) {
    let a =  a.as_ptr() as *mut std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
    let b =  b.as_ptr() as *mut std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
    std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::swap(
        LvalueRef::bind(&raw mut (*a)),
        LvalueRef::bind(b),
    );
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
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut i32) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut i32) {
        let this =
            this.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_;
        let mut deleter: std_default_delete_int_ = <std_default_delete_int_>::default();
        std_default_delete_int_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut i32) {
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
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.as_ptr() as *const std_unique_ptr_int__std_default_delete_int__;
        return LvalueRef::bind(&mut (*(*this).data_.pointer_));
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
pub unsafe fn operator_eq_204(
    p: LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
    mut _a1: *mut ::libc::c_void,
) -> bool {
    let p = p.as_ptr() as *const std_unique_ptr_int__std_default_delete_int__;
    return !(std_unique_ptr_int__std_default_delete_int__::to_bool(LvalueRef::bind(
        &raw const (*p),
    )));
}
pub unsafe fn make_unique_205(
    __return: *mut std_unique_ptr_int__std_default_delete_int__,
    args: RvalueRef<i32>,
) {
    let args = args.as_ptr() as *mut i32;
    std_unique_ptr_int__std_default_delete_int__::constructor_3_1(
        __return,
        Box::leak(Box::new(*args)) as *mut i32,
    );
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Noisy {
    pub n: Vec<libc::c_char>,
}
impl Noisy {
    pub unsafe fn constructor_1(this: *mut Self, s: ParameterObject<Vec<libc::c_char>>) {
        let s = s.as_ptr() as *mut Vec<libc::c_char>;
        (&raw mut (*this).n).write(std::mem::replace(&mut (*s), vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).n));
            }
        });
        {
            {
                {
                    (*libcc2rs::cout_unsafe()).put_c_str((c"+".as_ptr()) as *const libc::c_char);
                };
                {
                    (*libcc2rs::cout_unsafe()).put_str(&string_bytes(&(*this).n));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_c_str((c" ".as_ptr()) as *const libc::c_char);
            }
        };
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<Noisy>>) {
        let o = o.as_ptr() as *const Noisy;
        (&raw mut (*this).n).write(((*o).n).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).n));
            }
        });
        {
            {
                {
                    (*libcc2rs::cout_unsafe()).put_c_str((c"c".as_ptr()) as *const libc::c_char);
                };
                {
                    (*libcc2rs::cout_unsafe()).put_str(&string_bytes(&(*this).n));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_c_str((c" ".as_ptr()) as *const libc::c_char);
            }
        };
    }
    pub unsafe fn constructor_3(this: *mut Self, o: RvalueRef<Noisy>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let o = o.as_ptr() as *mut Noisy;
        (&raw mut (*this).n).write(std::mem::replace(&mut (*o).n, vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).n));
            }
        });
        {
            {
                {
                    (*libcc2rs::cout_unsafe()).put_c_str((c"m".as_ptr()) as *const libc::c_char);
                };
                {
                    (*libcc2rs::cout_unsafe()).put_str(&string_bytes(&(*this).n));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_c_str((c" ".as_ptr()) as *const libc::c_char);
            }
        };
    }
}
impl Destructible for Noisy {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut Noisy;
        {
            {
                {
                    (*libcc2rs::cout_unsafe()).put_c_str((c"-".as_ptr()) as *const libc::c_char);
                };
                {
                    (*libcc2rs::cout_unsafe()).put_str(&string_bytes(&(*this).n));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_c_str((c" ".as_ptr()) as *const libc::c_char);
            }
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).n));
    }
}
pub unsafe fn make_206(
    __return: *mut std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___,
    mut i: i32,
) {
    if (i) < (0) {
        {
            temporary!(__tmp_9: std_unexpected_const_char_ptr_ = ZeroInitialization::zero_init());
            std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_9_1(__return, RvalueRef::bind(temporary!(__tmp_9, std_unexpected_const_char_ptr_::constructor_3_1(&raw mut __tmp_9, & std::mem::transmute(*b"negative\0") ) ) ))
        };
        return;
    }
    {
        temporary!(__tmp_11: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_10: Vec<libc::c_char> = ZeroInitialization::zero_init());
        std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_10_2(__return,  *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_0)  , RvalueRef::bind(temporary!(__tmp_10 = {let mut __s = ::std::slice::from_raw_parts( c"n" .as_ptr()  , libc::strlen( c"n" .as_ptr()  )).to_vec(); __s.extend_from_slice( &(*temporary!(__tmp_11 = i32::format_into( i  , &mut std::fmt::NumBuffer::new()).bytes().map(|__b| __b as libc::c_char).chain([0]).collect::<Vec<_>>() ) )  ); __s} ) ))
    };
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct ParseError {
    pub pos: i32,
    pub what: Vec<libc::c_char>,
}
impl ParseError {
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<ParseError>>,
    ) -> bool {
        let this = this.as_ptr() as *const ParseError;
        let _a0 = _a0.as_ptr() as *const ParseError;
        return (((*this).pos) == ((*_a0).pos)) && ((&(*this).what) == (&(*_a0).what));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<ParseError>) {
        let _a0 = _a0.as_ptr() as *mut ParseError;
        (&raw mut (*this).pos).write((*_a0).pos);
        (&raw mut (*this).what).write(std::mem::replace(&mut (*_a0).what, vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).what));
            }
        });
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).pos).write(0_i32);
        (&raw mut (*this).what).write(vec![0]);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).what));
            }
        });
    }
}
pub unsafe fn number_207(
    __return: *mut std_expected_double__ParseError_,
    s: LvalueRef<Const<Vec<libc::c_char>>>,
) {
    let s = s.as_ptr() as *const Vec<libc::c_char>;
    match ::libcc2rs::catch::<()>(&["St16invalid_argument"], || unsafe {
        let mut n: usize = 0_usize;
        let mut d: f64 = stod_208(LvalueRef::bind(s), &mut n as *mut usize);
        if (n) != ((*s).len() - 1) {
            {
                temporary!(__tmp_13: ParseError = ZeroInitialization::zero_init());
                temporary!(__tmp_12: std_unexpected_ParseError_ = ZeroInitialization::zero_init());
                std_expected_double__ParseError_::constructor_9_2(
                    __return,
                    RvalueRef::bind(temporary!(
                        __tmp_12,
                        std_unexpected_ParseError_::constructor_3_1(
                            &raw mut __tmp_12,
                            RvalueRef::bind(temporary!(
                                __tmp_13 = ParseError {
                                    pos: (n as i32),
                                    what: std::slice::from_raw_parts(
                                        c"trailing".as_ptr(),
                                        (0..)
                                            .take_while(|&i| *(c"trailing".as_ptr()).add(i) != 0)
                                            .count()
                                            + 1
                                    )
                                    .to_vec(),
                                }
                            ))
                        )
                    )),
                )
            };
            return ::libcc2rs::Flow::Return(());
        }
        std_expected_double__ParseError_::constructor_7_1(__return, RvalueRef::bind(&mut d));
        return ::libcc2rs::Flow::Return(());
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Ok(::libcc2rs::Flow::Return(__value)) => {
            return __value;
        }
        Err(__caught) => {
            if let Some(__thrown) =
                __caught.get::<*mut std_invalid_argument>("St16invalid_argument")
            {
                {
                    temporary!(__tmp_15: i32 = ZeroInitialization::zero_init());
                    temporary!(__tmp_14: std_unexpected_ParseError_ = ZeroInitialization::zero_init());
                    std_expected_double__ParseError_::constructor_9_2(
                        __return,
                        RvalueRef::bind(temporary!(
                            __tmp_14,
                            std_unexpected_ParseError_::constructor_4_2(
                                &raw mut __tmp_14,
                                *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_0),
                                RvalueRef::bind(temporary!(__tmp_15 = 0)),
                                &std::mem::transmute(*b"not a number\0")
                            )
                        )),
                    )
                };
                return;
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn divide_209(__return: *mut std_expected_double__ParseError_, mut a: f64, mut b: f64) {
    if (b) == (0_f64) {
        {
            temporary!(__tmp_17: ParseError = ZeroInitialization::zero_init());
            temporary!(__tmp_16: std_unexpected_ParseError_ = ZeroInitialization::zero_init());
            std_expected_double__ParseError_::constructor_9_2(
                __return,
                RvalueRef::bind(temporary!(
                    __tmp_16,
                    std_unexpected_ParseError_::constructor_3_1(
                        &raw mut __tmp_16,
                        RvalueRef::bind(temporary!(
                            __tmp_17 = ParseError {
                                pos: -1_i32,
                                what: std::slice::from_raw_parts(
                                    c"zero".as_ptr(),
                                    (0..)
                                        .take_while(|&i| *(c"zero".as_ptr()).add(i) != 0)
                                        .count()
                                        + 1
                                )
                                .to_vec(),
                            }
                        ))
                    )
                )),
            )
        };
        return;
    }
    {
        temporary!(__tmp_18: f64 = ZeroInitialization::zero_init());
        std_expected_double__ParseError_::constructor_7_1(
            __return,
            RvalueRef::bind(temporary!(__tmp_18 = (a) / (b))),
        )
    };
    return;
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
            a,
            std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___,
            |a| make_206(a, 1,)
        );
        object!(
            b,
            std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___,
            |b| make_206(b, -1_i32,)
        );
        {
            match ({
                {
                    ( *libcc2rs::cout_unsafe()  ).put_str(&string_bytes( &( * std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_arrow_26 ( LvalueRef::bind(&raw mut a ) , ) ) . n  ));
                };
                {
                    (*libcc2rs::cout_unsafe()).put_c_str((c" ".as_ptr()) as *const libc::c_char);
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream,)
            {
                (__tmp_19,) => {
                    (  * __tmp_19   ).put_str(&string_bytes( &( * ((std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::error_38 ( LvalueRef::bind(&raw mut b ) , ) ).as_ptr() as *mut Vec<libc::c_char> ) )  ));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_c_str((c"\n".as_ptr()) as *const libc::c_char);
            }
        };
        swap_203(LvalueRef::bind(&mut a), LvalueRef::bind(&mut b));
        {
            match ({
                match ({
                    (*libcc2rs::cout_unsafe()).put_c_str((c"| ".as_ptr()) as *const libc::c_char);
                    &raw mut (*libcc2rs::cout_unsafe())
                } as *mut Stream,)
                {
                    (__tmp_21,) => {
                        (  * __tmp_21   ).put_str(&string_bytes( &( * std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_arrow_26 ( LvalueRef::bind(&raw mut b ) , ) ) . n  ));
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put_c_str((c" ".as_ptr()) as *const libc::c_char);
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream,)
            {
                (__tmp_20,) => {
                    (  * __tmp_20   ).put_str(&string_bytes( &( * ((std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::error_38 ( LvalueRef::bind(&raw mut a ) , ) ).as_ptr() as *mut Vec<libc::c_char> ) )  ));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_c_str((c"\n".as_ptr()) as *const libc::c_char);
            }
        };
        assign!(a = b);
        {
            temporary!(__tmp_22: std_unexpected_const_char_ptr_ = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_22,
                    std_unexpected_const_char_ptr_::constructor_3_2(
                        &raw mut __tmp_22,
                        &std::mem::transmute(*b"gone\0")
                    )
                );
                std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_assign_21_const_char_ptr ( LvalueRef::bind(&raw mut b ) , RvalueRef ::bind ( & mut __tmp_22 ) , )
            }
        };
        {
            temporary!(__tmp_26: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_27: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                match ({
                    match ({
                        match ({
                            (*libcc2rs::cout_unsafe())
                                .put_c_str((c"| ".as_ptr()) as *const libc::c_char);
                            &raw mut (*libcc2rs::cout_unsafe())
                        } as *mut Stream,)
                        {
                            (__tmp_25,) => {
                                (  * __tmp_25   ).put_str(&string_bytes( &(   * ((std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_deref_28 ( LvalueRef::bind(&raw mut a ) , ) ).as_ptr() as *mut Noisy )   ) . n  ));
                            }
                        };
                        {
                            (*libcc2rs::cout_unsafe())
                                .put_c_str((c" ".as_ptr()) as *const libc::c_char);
                            &raw mut (*libcc2rs::cout_unsafe())
                        }
                    } as *mut Stream,)
                    {
                        (__tmp_24,) => {
                            (  * __tmp_24   ).put_str(&string_bytes( &(*temporary!(__tmp_26, std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::error_or_43_const_char__ref_arr5arr ( LvalueRef::bind(&raw const b ) , &raw mut __tmp_26 , & std::mem::transmute(*b"none\0") , ) ) )  ));
                        }
                    };
                    {
                        (*libcc2rs::cout_unsafe())
                            .put_c_str((c" ".as_ptr()) as *const libc::c_char);
                        &raw mut (*libcc2rs::cout_unsafe())
                    }
                } as *mut Stream,)
                {
                    (__tmp_23,) => {
                        (  * __tmp_23   ).put_str(&string_bytes( &(*temporary!(__tmp_27, std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::error_or_43_const_char__ref_arr5arr ( LvalueRef::bind(&raw const a ) , &raw mut __tmp_27 , & std::mem::transmute(*b"none\0") , ) ) )  ));
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put_c_str((c"\n".as_ptr()) as *const libc::c_char);
                }
            }
        };
        {
            temporary!(__tmp_29: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_28: Noisy = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_28,
                    Noisy::constructor_1(
                        &raw mut __tmp_28,
                        ParameterObject::bind(temporary!(
                            __tmp_29 = std::slice::from_raw_parts(
                                c"fresh".as_ptr(),
                                (0..)
                                    .take_while(|&i| *(c"fresh".as_ptr()).add(i) != 0)
                                    .count()
                                    + 1
                            )
                            .to_vec()
                        ))
                    )
                );
                std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_assign_19_struct_Noisy ( LvalueRef::bind(&raw mut a ) , RvalueRef ::bind ( & mut __tmp_28 ) , )
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put_c_str((c"| ".as_ptr()) as *const libc::c_char);
        };
    }
    {
        (*libcc2rs::cout_unsafe()).put_c_str((c"\n".as_ptr()) as *const libc::c_char);
    };
    {
        temporary!(__tmp_31: [ *const libc::c_char ; 4] = ZeroInitialization::zero_init());
        temporary!(__tmp_30: CxxInitializerList<*const libc::c_char> = ZeroInitialization::zero_init());
        let __range1: *mut CxxInitializerList<*const libc::c_char> = temporary!(
            __tmp_30 = CxxInitializerList::new(
                temporary!(
                    __tmp_31 = [
                        c"1.5".as_ptr(),
                        c"2x".as_ptr(),
                        c"zz".as_ptr(),
                        c"0".as_ptr(),
                    ]
                ) as *const *const libc::c_char,
                4
            )
        );
        let mut __begin1: *const *const libc::c_char = (*__range1).begin();
        let mut __end1: *const *const libc::c_char = (*__range1).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut s: *const libc::c_char = *__begin1;
            object!(r,  std_expected_double__std_basic_string_char__std_char_traits_char___std_allocator_char___  , |r| { temporary!(__tmp_35: Vec<libc::c_char> = ZeroInitialization::zero_init());temporary!(__tmp_34: std_expected_double__ParseError_ = ZeroInitialization::zero_init());temporary!(__tmp_36: FnPtr<fn(*mut std_expected_double__ParseError_ ,f64 ,)> = ZeroInitialization::zero_init());temporary!(__tmp_33: std_expected_double__ParseError_ = ZeroInitialization::zero_init());temporary!(__tmp_37: FnPtr<fn(f64 ,) -> f64 > = ZeroInitialization::zero_init());temporary!(__tmp_32: std_expected_double__ParseError_ = ZeroInitialization::zero_init());temporary!(__tmp_38: FnPtr<fn(*mut Vec<libc::c_char> ,ParameterObject<ParseError >,)> = ZeroInitialization::zero_init());  { let __object = &mut ( * (temporary!(__tmp_32,   { let __object = &mut ( * (temporary!(__tmp_33,   { let __object = &mut ( * (temporary!(__tmp_34,   { temporary!(__tmp_35 = std::slice::from_raw_parts( s  , (0..).take_while(|&i| *(s ).add(i) != 0).count() + 1).to_vec() ); number_207 ( &raw mut __tmp_34 , LvalueRef ::bind ( & mut __tmp_35 ) , ) }   ) ) ) ; temporary!(__tmp_36 = FnPtr::<fn(*mut std_expected_double__ParseError_ ,f64 ,)>::new ( | __return: *mut std_expected_double__ParseError_ , mut d : f64 , | { unsafe { divide_209 ( __return , 3_f64 , d , ) ;
return ;
;
} } ) ); std_expected_double__ParseError_::and_then_53_class__lambda_at_expected_values_cpp_67_28_ ( RvalueRef::bind(__object) , &raw mut __tmp_33 , RvalueRef ::bind ( & mut __tmp_36 ) , ) }   ) ) ) ; temporary!(__tmp_37 = FnPtr::<fn(f64 ,) -> f64 >::new ( | mut d : f64 , | -> f64 { unsafe { return   ( d ) + ( 1_f64 )   ;
} } ) ); std_expected_double__ParseError_::transform_55_class__lambda_at_expected_values_cpp_68_29_ ( RvalueRef::bind(__object) , &raw mut __tmp_32 , RvalueRef ::bind ( & mut __tmp_37 ) , ) }   ) ) ) ; temporary!(__tmp_38 = FnPtr::<fn(*mut Vec<libc::c_char> ,ParameterObject<ParseError >,)>::new ( | __return: *mut Vec<libc::c_char> , e : ParameterObject<ParseError > , | { unsafe { let e =  e.as_ptr() as *mut ParseError  ; __return .write ( { temporary!(__tmp_39: Vec<libc::c_char> = ZeroInitialization::zero_init());{let mut __s =  {let mut __tmp2 =  (( * e ) . what ).clone() ; __tmp2.pop(); __tmp2.extend_from_slice(::std::slice::from_raw_parts(  c"@" .as_ptr()  , (0..).position(|i| *(c"@" .as_ptr() ).add(i) == 0).unwrap(), )); __tmp2.push(0); __tmp2}  ; __s.append_chars(( *temporary!(__tmp_39 = i32::format_into( ( * e ) . pos  , &mut std::fmt::NumBuffer::new()).bytes().map(|__b| __b as libc::c_char).chain([0]).collect::<Vec<_>>() )   ).chars()); __s} } ) ;
return ;
;
} } ) ); std_expected_double__ParseError_::transform_error_56_class__lambda_at_expected_values_cpp_69_35_ ( RvalueRef::bind(__object) , r , RvalueRef ::bind ( & mut __tmp_38 ) , ) }    });
            if std_expected_double__std_basic_string_char__std_char_traits_char___std_allocator_char___::to_bool ( LvalueRef::bind(&raw const r ) , ) { { { let mut __tmp_40 = {   * ((std_expected_double__std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_deref_28 ( LvalueRef::bind(&raw mut r ) , ) ).as_ptr() as *mut f64 )    }; ( *libcc2rs::cout_unsafe()  ).put( __tmp_40  ); } ;
 {( *libcc2rs::cout_unsafe()  ).put_c_str((c"\n" .as_ptr() ) as *const libc::c_char);} } ;
} else { { {( *libcc2rs::cout_unsafe()  ).put_str(&string_bytes( &( * ((std_expected_double__std_basic_string_char__std_char_traits_char___std_allocator_char___::error_38 ( LvalueRef::bind(&raw mut r ) , ) ).as_ptr() as *mut Vec<libc::c_char> ) )  ));} ;
 {( *libcc2rs::cout_unsafe()  ).put_c_str((c"\n" .as_ptr() ) as *const libc::c_char);} } ;
}
        }
    }
    let mut fixed: std_expected_double__int_ = {
        temporary!(__tmp_42: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_41: std_expected_double__ParseError_ = ZeroInitialization::zero_init());
        temporary!(__tmp_43: FnPtr<fn(LvalueRef<Const<ParseError >>,) -> std_expected_double__int_ > = ZeroInitialization::zero_init());
        {
            let __object = &mut (*(temporary!(__tmp_41, {
                temporary!(
                    __tmp_42 = std::slice::from_raw_parts(
                        c"q".as_ptr(),
                        (0..).take_while(|&i| *(c"q".as_ptr()).add(i) != 0).count() + 1
                    )
                    .to_vec()
                );
                number_207(&raw mut __tmp_41, LvalueRef::bind(&mut __tmp_42))
            })));
            temporary!(
                __tmp_43 =
                    FnPtr::<fn(LvalueRef<Const<ParseError>>) -> std_expected_double__int_>::new(
                        |e: LvalueRef<Const<ParseError>>| -> std_expected_double__int_ {
                            unsafe {
                                let e = e.as_ptr() as *const ParseError;
                                return {
                                    temporary!(__tmp_44: f64 = ZeroInitialization::zero_init());
                                    {
                                        let mut __v: std_expected_double__int_ =
                                            ZeroInitialization::zero_init();
                                        std_expected_double__int_::constructor_7_2(
                                            &raw mut __v,
                                            RvalueRef::bind(temporary!(
                                                __tmp_44 = ((*e).pos as f64) + (0.5_f64)
                                            )),
                                        );
                                        __v
                                    }
                                };
                            }
                        }
                    )
            );
            std_expected_double__ParseError_::or_else_54_class__lambda_at_expected_values_cpp_78_7_(
                RvalueRef::bind(__object),
                RvalueRef::bind(&mut __tmp_43),
            )
        }
    };
    {
        {
            let mut __tmp_45 = {
                *((std_expected_double__int_::value_34(LvalueRef::bind(&raw mut fixed))).as_ptr()
                    as *mut f64)
            };
            (*libcc2rs::cout_unsafe()).put(__tmp_45);
        };
        {
            (*libcc2rs::cout_unsafe()).put_c_str((c"\n".as_ptr()) as *const libc::c_char);
        }
    };
    object!(
        p,
        std_expected_std_unique_ptr_int__std_default_delete_int____int_,
        |p| {
            temporary!(__tmp_47: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_46: std_unique_ptr_int__std_default_delete_int__ = ZeroInitialization::zero_init());
            std_expected_std_unique_ptr_int__std_default_delete_int____int_::constructor_7_1(
                p,
                RvalueRef::bind(temporary!(__tmp_46, {
                    temporary!(__tmp_47 = 4);
                    make_unique_205(&raw mut __tmp_46, RvalueRef::bind(&mut __tmp_47))
                })),
            )
        }
    );
    object!(
        q,
        std_expected_std_unique_ptr_int__std_default_delete_int____int_::constructor_4(
            RvalueRef::bind(&mut p)
        )
    );
    {
        match ({
            {
                let mut __tmp_49 = {
                    * ((std_unique_ptr_int__std_default_delete_int__ :: operator_deref ( LvalueRef::bind(&raw const ( * ((std_expected_std_unique_ptr_int__std_default_delete_int____int_ :: operator_deref_28 ( LvalueRef::bind(&raw mut q ) , ) ).as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__ ) ) ) , ) ).as_ptr() as *mut i32 )
                };
                (*libcc2rs::cout_unsafe()).put(__tmp_49);
            };
            {
                (*libcc2rs::cout_unsafe()).put_c_str((c" ".as_ptr()) as *const libc::c_char);
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream,)
        {
            (__tmp_48,) => {
                (*__tmp_48).put({
                    let _p: *const std_unique_ptr_int__std_default_delete_int__ =
                        (std_expected_std_unique_ptr_int__std_default_delete_int____int_::value_34(
                            LvalueRef::bind(&raw mut p),
                        ))
                        .as_ptr()
                            as *mut std_unique_ptr_int__std_default_delete_int__;
                    operator_eq_204(LvalueRef::bind(_p), std::ptr::null_mut())
                });
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put_c_str((c"\n".as_ptr()) as *const libc::c_char);
        }
    };
    object!(
        taken,
        std_unique_ptr_int__std_default_delete_int__::constructor_6(RvalueRef::bind(
            (std_expected_std_unique_ptr_int__std_default_delete_int____int_::value_36(
                RvalueRef::bind(&raw mut q),
            ))
            .as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__
        ))
    );
    {
        {
            let mut __tmp_50 = {
                *((std_unique_ptr_int__std_default_delete_int__::operator_deref(LvalueRef::bind(
                    &raw const taken,
                )))
                .as_ptr() as *mut i32)
            };
            (*libcc2rs::cout_unsafe()).put(__tmp_50);
        };
        {
            (*libcc2rs::cout_unsafe()).put_c_str((c"\n".as_ptr()) as *const libc::c_char);
        }
    };
    object!(v, std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1());
    {
        let mut __tmp_51 = {
            std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(&raw const v ) , )
        };
        (*libcc2rs::cout_unsafe()).put(__tmp_51);
    };
    {
        temporary!(__tmp_52: std_unexpected_const_char_ptr_ = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_52,
                std_unexpected_const_char_ptr_::constructor_3_2(
                    &raw mut __tmp_52,
                    &std::mem::transmute(*b"oops\0")
                )
            );
            std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_assign_18_const_char_ptr ( LvalueRef::bind(&raw mut v ) , RvalueRef ::bind ( & mut __tmp_52 ) , )
        }
    };
    {
        temporary!(__tmp_57: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_56: std_unexpected_std_basic_string_char__std_char_traits_char___std_allocator_char___ = ZeroInitialization::zero_init());
        match (match ({
            let mut __tmp_55 = {
                std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(&raw const v ) , )
            };
            {
                (*libcc2rs::cout_unsafe()).put(__tmp_55);
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream,)
        {
            (__tmp_54,) => {
                (  * __tmp_54   ).put_str(&string_bytes( &( * ((std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___::error_27 ( LvalueRef::bind(&raw mut v ) , ) ).as_ptr() as *mut Vec<libc::c_char> ) )  ));
                &raw mut (*__tmp_54)
            }
        } as *mut Stream,)
        {
            (__tmp_53,) => {
                (  * __tmp_53   ).put(     { let _a: *const std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___  = & v ; temporary!(__tmp_56, std_unexpected_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_3_1(&raw mut __tmp_56, RvalueRef::bind(temporary!(__tmp_57 = std::slice::from_raw_parts( c"oops" .as_ptr()  , (0..).take_while(|&i| *(c"oops" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ) )) ); operator_eq_201 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_56 ) , ) }      );
            }
        }
    };
    std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___::emplace(
        LvalueRef::bind(&raw mut v),
    );
    {
        {
            let mut __tmp_58 = {
                std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___::to_bool ( LvalueRef::bind(&raw const v ) , )
            };
            (*libcc2rs::cout_unsafe()).put(__tmp_58);
        };
        {
            (*libcc2rs::cout_unsafe()).put_c_str((c"\n".as_ptr()) as *const libc::c_char);
        }
    };
    let mut calls: i32 = 0;
    object!(
        w,
        std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___,
        |w| {
            temporary!(__tmp_60: FnPtr<fn(*mut std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ ,)> = ZeroInitialization::zero_init());
            temporary!(__tmp_59: std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ = ZeroInitialization::zero_init());
            temporary!(__tmp_62: FnPtr<fn(i32 ,)> = ZeroInitialization::zero_init());
            {
                let __object = &mut (*(temporary!(__tmp_59, {
                    let __object = &raw mut v;
                    temporary!(__tmp_60 = lambda! ( { let calls : *mut i32 = & mut calls ;
} , | __return: *mut std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ , | { ( * calls ) .prefix_inc() ;
{ temporary!(__tmp_61: i32 = ZeroInitialization::zero_init());std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_7_2(__return, RvalueRef::bind(temporary!(__tmp_61 = 9 ) )) } ;
return ;
;
} ) );
                    std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___::and_then_32_class__lambda_at_expected_values_cpp_95_23_ ( LvalueRef::bind(__object) , &raw mut __tmp_59 , RvalueRef ::bind ( & mut __tmp_60 ) , )
                })));
                temporary!(
                    __tmp_62 = lambda!(
                        {
                            let calls: *mut i32 = &mut calls;
                        },
                        |mut x: i32| {
                            (*calls) += x;
                        }
                    )
                );
                std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::transform_55_class__lambda_at_expected_values_cpp_98_26_ ( RvalueRef::bind(__object) , w , RvalueRef ::bind ( & mut __tmp_62 ) , )
            }
        }
    );
    {
        {
            {
                let mut __tmp_63 = {
                    std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(&raw const w ) , )
                };
                (*libcc2rs::cout_unsafe()).put(__tmp_63);
            };
            {
                (*libcc2rs::cout_unsafe()).put(calls);
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put_c_str((c"\n".as_ptr()) as *const libc::c_char);
        }
    };
    object!(
        widened,
        std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___,
        |widened| {
            temporary!(__tmp_65: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_64: std_expected_int__const_char_ptr_ = ZeroInitialization::zero_init());
            std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_6_1(widened, RvalueRef::bind(temporary!(__tmp_64, std_expected_int__const_char_ptr_::constructor_7_1(&raw mut __tmp_64, RvalueRef::bind(temporary!(__tmp_65 = 5 ) )) ) ))
        }
    );
    object!(
        widened2,
        std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___,
        |widened2| {
            temporary!(__tmp_66: std_expected_int__const_char_ptr_ = ZeroInitialization::zero_init());
            std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_6_1(widened2, RvalueRef::bind(temporary!(__tmp_66, std_expected_int__const_char_ptr_::constructor_12_2(&raw mut __tmp_66,  *std::cell::LazyCell::force_mut(&mut *&raw mut unexpect_20)  , & std::mem::transmute(*b"e\0") ) ) ))
        }
    );
    {
        temporary!(__tmp_71: i64 = ZeroInitialization::zero_init());
        temporary!(__tmp_73: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_72: std_unexpected_std_basic_string_char__std_char_traits_char___std_allocator_char___ = ZeroInitialization::zero_init());
        temporary!(__tmp_74: i64 = ZeroInitialization::zero_init());
        {
            match (match (match ({
                let mut __tmp_70 = {
                    {
                        let _a: *const std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___  = & widened ;
                        temporary!(__tmp_71 = 5_i64);
                        operator_eq_200(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_71))
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put(__tmp_70);
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream,)
            {
                (__tmp_69,) => {
                    (  * __tmp_69   ).put(     { let _a: *const std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___  = & widened ; operator_eq_199 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & widened2 ) , ) }      );
                    &raw mut (*__tmp_69)
                }
            } as *mut Stream,)
            {
                (__tmp_68,) => {
                    (  * __tmp_68   ).put(     { let _a: *const std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___  = & widened2 ; temporary!(__tmp_72, std_unexpected_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_3_1(&raw mut __tmp_72, RvalueRef::bind(temporary!(__tmp_73 = std::slice::from_raw_parts( c"e" .as_ptr()  , (0..).take_while(|&i| *(c"e" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ) )) ); operator_eq_202 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_72 ) , ) }      );
                    &raw mut (*__tmp_68)
                }
            } as *mut Stream,)
            {
                (__tmp_67,) => {
                    (  * __tmp_67   ).put(   ! (   { let _a: *const std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___  = & widened ; temporary!(__tmp_74 = 6_i64 ); operator_eq_200 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_74 ) , ) }   )    );
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_c_str((c"\n".as_ptr()) as *const libc::c_char);
            }
        }
    };
    match ::libcc2rs::catch::<()>(&["St19bad_expected_accessI10ParseErrorE"], || unsafe {
        {
            temporary!(__tmp_76: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_75: std_expected_double__ParseError_ = ZeroInitialization::zero_init());
            std_expected_double__ParseError_::value_36(RvalueRef::bind(
                &mut (*(temporary!(__tmp_75, {
                    temporary!(
                        __tmp_76 = std::slice::from_raw_parts(
                            c"w".as_ptr(),
                            (0..).take_while(|&i| *(c"w".as_ptr()).add(i) != 0).count() + 1
                        )
                        .to_vec()
                    );
                    number_207(&raw mut __tmp_75, LvalueRef::bind(&mut __tmp_76))
                }))),
            ))
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_bad_expected_access_ParseError_>(
                "St19bad_expected_accessI10ParseErrorE",
            ) {
                let e: *const std_bad_expected_access_ParseError_ = __thrown;
                {
                    match ({
                        {
                            (*libcc2rs::cout_unsafe()).put_str(&string_bytes(
                                &(*((std_bad_expected_access_ParseError_::error_3(LvalueRef::bind(
                                    &raw const (*e),
                                )))
                                .as_ptr()
                                    as *const ParseError))
                                    .what,
                            ));
                        };
                        {
                            (*libcc2rs::cout_unsafe())
                                .put_c_str((c"|".as_ptr()) as *const libc::c_char);
                            &raw mut (*libcc2rs::cout_unsafe())
                        }
                    } as *mut Stream,)
                    {
                        (__tmp_77,) => {
                            (*__tmp_77).put_c_str(
                                (std_bad_expected_access_void_::what_virtual(LvalueRef::bind(
                                    &raw const (*e).__base,
                                ))) as *const libc::c_char,
                            );
                        }
                    };
                    {
                        (*libcc2rs::cout_unsafe())
                            .put_c_str((c"\n".as_ptr()) as *const libc::c_char);
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["St19bad_expected_accessIvE"], || unsafe {
        {
            temporary!(__tmp_79: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_78: std_expected_void__int_ = ZeroInitialization::zero_init());
            std_expected_void__int_::value_25(RvalueRef::bind(
                &mut (*(temporary!(
                    __tmp_78,
                    std_expected_void__int_::constructor_10_1(
                        &raw mut __tmp_78,
                        *std::cell::LazyCell::force_mut(&mut *&raw mut unexpect_20),
                        RvalueRef::bind(temporary!(__tmp_79 = 3))
                    )
                ))),
            ))
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) =
                __caught.get::<*mut std_bad_expected_access_void_>("St19bad_expected_accessIvE")
            {
                let e: *const std_bad_expected_access_void_ = __thrown;
                {
                    {
                        let mut __tmp_80 = {
                            std_bad_expected_access_void_::what_virtual(LvalueRef::bind(
                                &raw const (*e),
                            ))
                        };
                        (*libcc2rs::cout_unsafe()).put_c_str((__tmp_80) as *const libc::c_char);
                    };
                    {
                        (*libcc2rs::cout_unsafe())
                            .put_c_str((c"\n".as_ptr()) as *const libc::c_char);
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    object!(
        list,
        std_expected_std_vector_int__std_allocator_int____int_,
        |list| {
            temporary!(__tmp_82: [ i32 ; 3] = ZeroInitialization::zero_init());
            temporary!(__tmp_81: CxxInitializerList<i32> = ZeroInitialization::zero_init());
            std_expected_std_vector_int__std_allocator_int____int_::constructor_11_1(
                list,
                *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_0),
                ParameterObject::bind(temporary!(
                    __tmp_81 =
                        CxxInitializerList::new(temporary!(__tmp_82 = [1, 2, 3,]) as *const i32, 3)
                )),
            )
        }
    );
    {
        temporary!(__tmp_86: CxxVector<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_85: CxxVector<i32> = ZeroInitialization::zero_init());
        {
            match ({
                {
                    let mut __tmp_84 = {
                        ( (  * ( std_expected_std_vector_int__std_allocator_int____int_ :: operator_arrow_26 ( LvalueRef::bind(&raw mut list ) , ) ) .cast_const()   ).size() ) as u64
                    };
                    (*libcc2rs::cout_unsafe()).put(__tmp_84);
                };
                {
                    (*libcc2rs::cout_unsafe()).put_c_str((c" ".as_ptr()) as *const libc::c_char);
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream,)
            {
                (__tmp_83,) => {
                    (  * __tmp_83   ).put(  *( *temporary!(__tmp_85,   { temporary!(__tmp_86, Constructor::construct( &raw mut __tmp_86 , ()) ); std_expected_std_vector_int__std_allocator_int____int_::value_or_41_class_std_vector_int_ ( LvalueRef::bind(&raw const list ) , &raw mut __tmp_85 , RvalueRef ::bind ( & mut __tmp_86 ) , ) }   )   ).back()   );
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_c_str((c"\n".as_ptr()) as *const libc::c_char);
            }
        }
    };
    object!(flag, std_expected_bool__int_, |flag| {
        temporary!(__tmp_87: bool = ZeroInitialization::zero_init());
        std_expected_bool__int_::constructor_7_1(
            flag,
            RvalueRef::bind(temporary!(__tmp_87 = false)),
        )
    });
    {
        match ({
            let mut __tmp_89 =
                { std_expected_bool__int_::has_value(LvalueRef::bind(&raw const flag)) };
            {
                (*libcc2rs::cout_unsafe()).put(__tmp_89);
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream,)
        {
            (__tmp_88,) => {
                (*__tmp_88).put(
                    *((std_expected_bool__int_::operator_deref_28(LvalueRef::bind(&raw mut flag)))
                        .as_ptr() as *mut bool),
                );
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put_c_str((c"\n".as_ptr()) as *const libc::c_char);
        }
    };
    0
}
pub unsafe fn raw_address_210(object: LvalueRef<Noisy>) -> *mut ::libc::c_void {
    let object = object.as_ptr() as *mut Noisy;
    return ((object) as *const ::libc::c_void).cast_mut();
}
pub unsafe fn raw_address_211(object: LvalueRef<Vec<libc::c_char>>) -> *mut ::libc::c_void {
    let object = object.as_ptr() as *mut Vec<libc::c_char>;
    return ((object) as *const ::libc::c_void).cast_mut();
}
pub unsafe fn raw_address_212(
    object: LvalueRef<std_unique_ptr_int__std_default_delete_int__>,
) -> *mut ::libc::c_void {
    let object = object.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
    return ((object) as *const ::libc::c_void).cast_mut();
}
pub unsafe fn raw_address_213(object: LvalueRef<i32>) -> *mut ::libc::c_void {
    let object = object.as_ptr() as *mut i32;
    return ((object) as *const ::libc::c_void).cast_mut();
}
pub unsafe fn raw_address_214(object: LvalueRef<i64>) -> *mut ::libc::c_void {
    let object = object.as_ptr() as *mut i64;
    return ((object) as *const ::libc::c_void).cast_mut();
}
pub unsafe fn construct_at_2(mut location: *mut Noisy, args: RvalueRef<Noisy>) -> *mut Noisy {
    let args = args.as_ptr() as *mut Noisy;
    {
        return {
            let __p: *mut Noisy = (raw_address_210(LvalueRef::bind(&mut (*location)))).cast();
            Noisy::constructor_3(__p, RvalueRef::bind(args));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn construct_at_4(
    mut location: *mut Vec<libc::c_char>,
    args: RvalueRef<Vec<libc::c_char>>,
) -> *mut Vec<libc::c_char> {
    let args = args.as_ptr() as *mut Vec<libc::c_char>;
    {
        return {
            let __p: *mut Vec<libc::c_char> =
                (raw_address_211(LvalueRef::bind(&mut (*location)))).cast();
            (__p).write(std::mem::replace(&mut (*args), vec![0]));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn construct_at_6(
    mut location: *mut std_unique_ptr_int__std_default_delete_int__,
    args: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
) -> *mut std_unique_ptr_int__std_default_delete_int__ {
    let args = args.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
    {
        return {
            let __p: *mut std_unique_ptr_int__std_default_delete_int__ =
                (raw_address_212(LvalueRef::bind(&mut (*location)))).cast();
            std_unique_ptr_int__std_default_delete_int__::constructor_6(__p, RvalueRef::bind(args));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn construct_at_8(mut location: *mut i32, args: RvalueRef<i32>) -> *mut i32 {
    let args = args.as_ptr() as *mut i32;
    {
        return {
            let __p: *mut i32 = (raw_address_213(LvalueRef::bind(&mut (*location)))).cast();
            (__p).write(*args);
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn construct_at_10(
    mut location: *mut Vec<libc::c_char>,
    args: RvalueRef<*const libc::c_char>,
) -> *mut Vec<libc::c_char> {
    let args = args.as_ptr() as *mut *const libc::c_char;
    {
        return {
            let __p: *mut Vec<libc::c_char> =
                (raw_address_211(LvalueRef::bind(&mut (*location)))).cast();
            (__p).write({
                let mut __tmp_90 = { *args };
                std::slice::from_raw_parts(
                    __tmp_90,
                    (0..).take_while(|&i| *(__tmp_90).add(i) != 0).count() + 1,
                )
                .to_vec()
            });
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn construct_at_12(mut location: *mut i64, args: RvalueRef<i32>) -> *mut i64 {
    let args = args.as_ptr() as *mut i32;
    {
        return {
            let __p: *mut i64 = (raw_address_214(LvalueRef::bind(&mut (*location)))).cast();
            (__p).write((*args) as i64);
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn throwing_allocator_allocate_215(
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
        throwing___throw_bad_alloc_216();
    }
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn throwing___throw_invalid_argument_217(mut what: *const libc::c_char) {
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
pub unsafe fn throwing___throw_out_of_range_218(mut what: *const libc::c_char) {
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
pub unsafe fn throwing___throw_bad_alloc_216() {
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
pub unsafe fn stod_208(string: LvalueRef<Const<Vec<libc::c_char>>>, mut end: *mut usize) -> f64 {
    let string = string.as_ptr() as *const Vec<libc::c_char>;
    let mut begin: *const libc::c_char = (*string).as_ptr();
    let mut after: *mut libc::c_char = std::ptr::null_mut();
    let mut saved: i32 = *libcc2rs::cpp2rust_errno_unsafe();
    (*libcc2rs::cpp2rust_errno_unsafe()) = 0;
    let mut value: f64 = libc::strtod(begin, &mut after as *mut *mut libc::c_char);
    if ((after).cast_const()) == (begin) {
        throwing___throw_invalid_argument_217(c"stod".as_ptr());
    }
    if (*libcc2rs::cpp2rust_errno_unsafe()) == (libc::ERANGE) {
        throwing___throw_out_of_range_218(c"stod".as_ptr());
    }
    (*libcc2rs::cpp2rust_errno_unsafe()) = saved;
    if !((end).is_null()) {
        (*end) = (((after as usize).wrapping_sub(begin as usize).cast_signed()
            / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64)
            as usize;
    }
    return value;
}
impl Constructor<(RvalueRef<Self>,)> for Noisy {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        Noisy::constructor_3(__return, RvalueRef::bind(args));
    }
}
impl MoveAssignable
    for std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_expected_Noisy__std_basic_string_char__std_char_traits_char___std_allocator_char___::move_assign is never defined"
        )
    }
}
impl CopyAssignable for std_expected_double__ParseError_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_expected_double__ParseError_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_expected_double__ParseError_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_expected_double__ParseError_::move_assign is never defined")
    }
}
impl CopyAssignable
    for std_expected_double__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_expected_double__std_basic_string_char__std_char_traits_char___std_allocator_char___::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_expected_double__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_expected_double__std_basic_string_char__std_char_traits_char___std_allocator_char___::move_assign is never defined"
        )
    }
}
impl CopyAssignable
    for std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::move_assign is never defined"
        )
    }
}
impl CopyAssignable
    for std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_expected_long__std_basic_string_char__std_char_traits_char___std_allocator_char___::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_expected_std_unique_ptr_int__std_default_delete_int____int_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_expected_std_unique_ptr_int__std_default_delete_int____int_::move_assign is never defined"
        )
    }
}
impl CopyAssignable for std_expected_std_vector_int__std_allocator_int____int_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_expected_std_vector_int__std_allocator_int____int_::copy_assign is never defined"
        )
    }
}
impl MoveAssignable for std_expected_std_vector_int__std_allocator_int____int_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_expected_std_vector_int__std_allocator_int____int_::move_assign is never defined"
        )
    }
}
impl CopyAssignable
    for std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_expected_void__std_basic_string_char__std_char_traits_char___std_allocator_char___::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_int__std_default_delete_int__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_int__std_default_delete_int__::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_0);
    std::cell::LazyCell::force(&*&raw const trivial__22);
    std::cell::LazyCell::force(&*&raw const copies__25);
    std::cell::LazyCell::force(&*&raw const moves__28);
    std::cell::LazyCell::force(&*&raw const copy_assigns__31);
    std::cell::LazyCell::force(&*&raw const move_assigns__36);
    std::cell::LazyCell::force(&*&raw const trivial__40);
    std::cell::LazyCell::force(&*&raw const copies__43);
    std::cell::LazyCell::force(&*&raw const moves__46);
    std::cell::LazyCell::force(&*&raw const copy_assigns__49);
    std::cell::LazyCell::force(&*&raw const move_assigns__54);
    std::cell::LazyCell::force(&*&raw const trivial__58);
    std::cell::LazyCell::force(&*&raw const copies__59);
    std::cell::LazyCell::force(&*&raw const moves__60);
    std::cell::LazyCell::force(&*&raw const copy_assigns__61);
    std::cell::LazyCell::force(&*&raw const move_assigns__62);
    std::cell::LazyCell::force(&*&raw const trivial__64);
    std::cell::LazyCell::force(&*&raw const copies__66);
    std::cell::LazyCell::force(&*&raw const moves__68);
    std::cell::LazyCell::force(&*&raw const copy_assigns__70);
    std::cell::LazyCell::force(&*&raw const move_assigns__73);
    std::cell::LazyCell::force(&*&raw const trivial__76);
    std::cell::LazyCell::force(&*&raw const copies__78);
    std::cell::LazyCell::force(&*&raw const moves__80);
    std::cell::LazyCell::force(&*&raw const copy_assigns__82);
    std::cell::LazyCell::force(&*&raw const move_assigns__85);
    std::cell::LazyCell::force(&*&raw const trivial__88);
    std::cell::LazyCell::force(&*&raw const copy_assigns__89);
    std::cell::LazyCell::force(&*&raw const move_assigns__90);
    std::cell::LazyCell::force(&*&raw const trivial__92);
    std::cell::LazyCell::force(&*&raw const copies__93);
    std::cell::LazyCell::force(&*&raw const moves__94);
    std::cell::LazyCell::force(&*&raw const copy_assigns__95);
    std::cell::LazyCell::force(&*&raw const move_assigns__96);
    std::cell::LazyCell::force(&*&raw const trivial__98);
    std::cell::LazyCell::force(&*&raw const copies__100);
    std::cell::LazyCell::force(&*&raw const moves__102);
    std::cell::LazyCell::force(&*&raw const copy_assigns__104);
    std::cell::LazyCell::force(&*&raw const move_assigns__107);
    std::cell::LazyCell::force(&*&raw const trivial__110);
    std::cell::LazyCell::force(&*&raw const copies__112);
    std::cell::LazyCell::force(&*&raw const moves__114);
    std::cell::LazyCell::force(&*&raw const copy_assigns__116);
    std::cell::LazyCell::force(&*&raw const move_assigns__119);
    std::cell::LazyCell::force(&*&raw const trivial__122);
    std::cell::LazyCell::force(&*&raw const copy_assigns__123);
    std::cell::LazyCell::force(&*&raw const move_assigns__124);
    std::cell::LazyCell::force(&*&raw const trivial__126);
    std::cell::LazyCell::force(&*&raw const copies__128);
    std::cell::LazyCell::force(&*&raw const moves__130);
    std::cell::LazyCell::force(&*&raw const copy_assigns__132);
    std::cell::LazyCell::force(&*&raw const move_assigns__135);
    std::cell::LazyCell::force(&*&raw const trivial__138);
    std::cell::LazyCell::force(&*&raw const copies__140);
    std::cell::LazyCell::force(&*&raw const moves__142);
    std::cell::LazyCell::force(&*&raw const copy_assigns__144);
    std::cell::LazyCell::force(&*&raw const move_assigns__147);
    std::cell::LazyCell::force(&*&raw const unexpect_20);
    std::cell::LazyCell::force(&*&raw const cpp2rust_is_trivial_in_expected_23);
    std::cell::LazyCell::force(&*&raw const cpp2rust_is_trivial_in_expected_24);
    std::cell::LazyCell::force(&*&raw const cpp2rust_is_trivial_in_expected_41);
    std::cell::LazyCell::force(&*&raw const cpp2rust_is_trivial_in_expected_42);
    std::cell::LazyCell::force(&*&raw const cpp2rust_is_trivial_in_expected_65);
    std::cell::LazyCell::force(&*&raw const cpp2rust_is_trivial_in_expected_77);
    std::cell::LazyCell::force(&*&raw const cpp2rust_is_trivial_in_expected_111);
    std::cell::LazyCell::force(&*&raw const cpp2rust_is_trivial_in_expected_99);
    std::cell::LazyCell::force(&*&raw const cpp2rust_is_trivial_in_expected_127);
    std::cell::LazyCell::force(&*&raw const cpp2rust_is_trivial_in_expected_139);
}
