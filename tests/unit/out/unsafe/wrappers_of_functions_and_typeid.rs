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
pub struct std_bad_function_call {
    pub __base: std_exception,
}
impl std_bad_function_call {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_function_call>(c"St17bad_function_call"),
        __cast: |__this, __type| unsafe {
            let __p =
                derived_ptr!(__this, std_bad_function_call, __base) as *mut std_bad_function_call;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_bad_function_call>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p =
                derived_ptr!(__this, std_bad_function_call, __base) as *mut std_bad_function_call;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p =
                derived_ptr!(__this, std_bad_function_call, __base) as *mut std_bad_function_call;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_bad_function_call::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_bad_function_call,
                __base
            )
                as *const std_bad_function_call))
        },
    };
    pub unsafe fn what_virtual(
        this: LvalueRef<Const<std_bad_function_call>>,
    ) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std_bad_function_call,
            __base
        ) as *const std_exception))
    }
}
impl std_bad_function_call {
    unsafe fn delete_virtual(__p: *mut std_bad_function_call) {
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_bad_function_call {
    unsafe fn destroy_virtual(this: LvalueRef<std_bad_function_call>) {
        let __p = this.as_ptr() as *mut std_bad_function_call;
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_bad_function_call {
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_bad_function_call;
        return c"bad_function_call".as_ptr();
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_bad_function_call>>) {
        let _a0 = _a0.as_ptr() as *const std_bad_function_call;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_function_call::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std_bad_function_call>) {
        let _a0 = _a0.as_ptr() as *mut std_bad_function_call;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_function_call::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_exception::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_function_call::__VTABLE_0));
    }
}
impl std_function_int__int__ {
    pub unsafe fn constructor_5_1(this: *mut Self, f: RvalueRef<FnPtr<fn(i32) -> i32>>) {
        let f = f.as_ptr() as *mut FnPtr<fn(i32) -> i32>;
        (&raw mut (*this).callable_).write(std_function_int__int__::make_17_class__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10_ ( RvalueRef ::bind ( f ) , ) );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_function_int__int__ {
    callable_: *mut std___cpp2rust_callable_base_int__int_,
}
impl std_function_int__int__ {
    pub unsafe fn constructor_3(this: *mut Self, other: LvalueRef<Const<std_function_int__int__>>) {
        let other = other.as_ptr() as *const std_function_int__int__;
        (&raw mut (*this).callable_).write(std::ptr::null_mut());
        if !(((*other).callable_).is_null()) {
            (*this).callable_ = std___cpp2rust_callable_base_int__int_::clone_virtual(
                LvalueRef::bind(&raw const (*((*other).callable_).cast_const())),
            );
        }
    }
    pub unsafe fn constructor_4(this: *mut Self, other: RvalueRef<std_function_int__int__>) {
        let other = other.as_ptr() as *mut std_function_int__int__;
        (&raw mut (*this).callable_).write((*other).callable_);
        (*other).callable_ = std::ptr::null_mut();
    }
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut args: i32) -> i32 {
        let this = this.as_ptr() as *const std_function_int__int__;
        if ((*this).callable_).is_null() {
            throwing___throw_bad_function_call_0();
        }
        return std___cpp2rust_callable_base_int__int_::call_virtual(
            LvalueRef::bind(&raw mut (*(*this).callable_)),
            args,
        );
    }
    unsafe fn make_17_class__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10_(
        f: RvalueRef<FnPtr<fn(i32) -> i32>>,
    ) -> *mut std___cpp2rust_callable_base_int__int_ {
        let f = f.as_ptr() as *mut FnPtr<fn(i32) -> i32>;
        {}
        return base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_  = Box::leak(Box::new(<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_ >::zero_init()));
                std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_::constructor_2(__p, RvalueRef::bind(f )) ;
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_int__int_;
    }
}
impl Destructible for std_function_int__int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_function_int__int__;
        {
            let __p = (*this).callable_;
            if !__p.is_null() {
                let __p = __p as *mut std___cpp2rust_callable_base_int__int_;
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
}
impl std_function_void__std_function_int__int____ {
    pub unsafe fn constructor_5_1(
        this: *mut Self,
        f: RvalueRef<FnPtr<fn(ParameterObject<std_function_int__int__>)>>,
    ) {
        let f = f.as_ptr() as *mut FnPtr<fn(ParameterObject<std_function_int__int__>)>;
        (&raw mut (*this).callable_).write(std_function_void__std_function_int__int____::make_17_class__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10_ ( RvalueRef ::bind ( f ) , ) );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_function_void__std_function_int__int____ {
    callable_: *mut std___cpp2rust_callable_base_void__std_function_int__int___,
}
impl std_function_void__std_function_int__int____ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        args: ParameterObject<std_function_int__int__>,
    ) {
        let args = args.as_ptr() as *mut std_function_int__int__;
        let this = this.as_ptr() as *const std_function_void__std_function_int__int____;
        if ((*this).callable_).is_null() {
            throwing___throw_bad_function_call_0();
        }
        std___cpp2rust_callable_base_void__std_function_int__int___::call_virtual(
            LvalueRef::bind(&raw mut (*(*this).callable_)),
            RvalueRef::bind(args),
        );
        return;
    }
    unsafe fn make_17_class__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10_(
        f: RvalueRef<FnPtr<fn(ParameterObject<std_function_int__int__>)>>,
    ) -> *mut std___cpp2rust_callable_base_void__std_function_int__int___ {
        let f = f.as_ptr() as *mut FnPtr<fn(ParameterObject<std_function_int__int__>)>;
        {}
        return base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___  = Box::leak(Box::new(<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___ >::zero_init()));
                std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___::constructor_2(__p, RvalueRef::bind(f )) ;
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_void__std_function_int__int___;
    }
}
impl Destructible for std_function_void__std_function_int__int____ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_function_void__std_function_int__int____;
        {
            let __p = (*this).callable_;
            if !__p.is_null() {
                let __p = __p as *mut std___cpp2rust_callable_base_void__std_function_int__int___;
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
}
impl std_function_Vec_2__double___std_function_int__int____ {
    pub unsafe fn constructor_5_1(
        this: *mut Self,
        f: RvalueRef<FnPtr<fn(ParameterObject<std_function_int__int__>) -> Vec_2__double_>>,
    ) {
        let f = f.as_ptr()
            as *mut FnPtr<fn(ParameterObject<std_function_int__int__>) -> Vec_2__double_>;
        (&raw mut (*this).callable_).write(std_function_Vec_2__double___std_function_int__int____::make_17_class__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7_ ( RvalueRef ::bind ( f ) , ) );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_function_Vec_2__double___std_function_int__int____ {
    callable_: *mut std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___,
}
impl std_function_Vec_2__double___std_function_int__int____ {
    pub unsafe fn constructor_3(
        this: *mut Self,
        other: LvalueRef<Const<std_function_Vec_2__double___std_function_int__int____>>,
    ) {
        let other = other.as_ptr() as *const std_function_Vec_2__double___std_function_int__int____;
        (&raw mut (*this).callable_).write(std::ptr::null_mut());
        if !(((*other).callable_).is_null()) {
            ( * this ) . callable_ = std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___::clone_virtual ( LvalueRef::bind(&raw const ( * ( ( * other ) . callable_ ) .cast_const() ) ) , ) ;
        }
    }
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        args: ParameterObject<std_function_int__int__>,
    ) -> Vec_2__double_ {
        let args = args.as_ptr() as *mut std_function_int__int__;
        let this = this.as_ptr() as *const std_function_Vec_2__double___std_function_int__int____;
        if ((*this).callable_).is_null() {
            throwing___throw_bad_function_call_0();
        }
        return std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___::call_virtual(
            LvalueRef::bind(&raw mut (*(*this).callable_)),
            RvalueRef::bind(args),
        );
    }
    unsafe fn make_17_class__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7_(
        f: RvalueRef<FnPtr<fn(ParameterObject<std_function_int__int__>) -> Vec_2__double_>>,
    ) -> *mut std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___ {
        let f = f.as_ptr()
            as *mut FnPtr<fn(ParameterObject<std_function_int__int__>) -> Vec_2__double_>;
        {}
        return base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___  = Box::leak(Box::new(<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___ >::zero_init()));
                std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___::constructor_2(__p, RvalueRef::bind(f )) ;
                __p
            },
            __base
        )
            as *mut std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___;
    }
}
impl Destructible for std_function_Vec_2__double___std_function_int__int____ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_function_Vec_2__double___std_function_int__int____;
        {
            let __p = (*this).callable_;
            if !__p.is_null() {
                let __p = __p
                    as *mut std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___;
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std___cpp2rust_callable_base_void__std_function_int__int___ {
    pub __vptr: VPtr<std___cpp2rust_callable_base_void__std_function_int__int____VTable>,
}
pub struct std___cpp2rust_callable_base_void__std_function_int__int____VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(
        *mut std___cpp2rust_callable_base_void__std_function_int__int___,
        ::std::any::TypeId,
    ) -> *mut (),
    pub __delete: unsafe fn(*mut std___cpp2rust_callable_base_void__std_function_int__int___),
    pub __destroy: unsafe fn(*mut std___cpp2rust_callable_base_void__std_function_int__int___),
    pub call: unsafe fn(
        LvalueRef<std___cpp2rust_callable_base_void__std_function_int__int___>,
        RvalueRef<std_function_int__int__>,
    ),
    pub clone: unsafe fn(
        LvalueRef<Const<std___cpp2rust_callable_base_void__std_function_int__int___>>,
    ) -> *mut std___cpp2rust_callable_base_void__std_function_int__int___,
    pub type_: unsafe fn(
        LvalueRef<Const<std___cpp2rust_callable_base_void__std_function_int__int___>>,
    ) -> LvalueRef<Const<std_type_info>>,
}
impl std___cpp2rust_callable_base_void__std_function_int__int___ {
    const __VTABLE_0: std___cpp2rust_callable_base_void__std_function_int__int____VTable =
        std___cpp2rust_callable_base_void__std_function_int__int____VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_base_void__std_function_int__int___>(
                c"St24__cpp2rust_callable_baseIvJSt8functionIFiiEEEE",
            ),
            __cast: |__this, __type| unsafe {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                ::core::ptr::null_mut()
            },
            __delete: |_| pure_virtual_call(),
            __destroy: |_| pure_virtual_call(),
            call: |__this, __a0| pure_virtual_call(),
            clone: |__this| pure_virtual_call(),
            type_: |__this| pure_virtual_call(),
        };
    pub unsafe fn call_virtual(
        this: LvalueRef<std___cpp2rust_callable_base_void__std_function_int__int___>,
        __a0: RvalueRef<std_function_int__int__>,
    ) {
        let __f = (*(this.as_ptr()
            as *mut std___cpp2rust_callable_base_void__std_function_int__int___))
            .__vptr
            .get()
            .call;
        __f(this, __a0)
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_void__std_function_int__int___>>,
    ) -> *mut std___cpp2rust_callable_base_void__std_function_int__int___ {
        let __f = (*(this.as_ptr()
            as *const std___cpp2rust_callable_base_void__std_function_int__int___))
            .__vptr
            .get()
            .clone;
        __f(this)
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_void__std_function_int__int___>>,
    ) -> LvalueRef<Const<std_type_info>> {
        let __f = (*(this.as_ptr()
            as *const std___cpp2rust_callable_base_void__std_function_int__int___))
            .__vptr
            .get()
            .type_;
        __f(this)
    }
}
impl std___cpp2rust_callable_base_void__std_function_int__int___ {
    unsafe fn delete_virtual(
        __p: *mut std___cpp2rust_callable_base_void__std_function_int__int___,
    ) {
        let __p = __p as *mut std___cpp2rust_callable_base_void__std_function_int__int___;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_void__std_function_int__int___ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_callable_base_void__std_function_int__int___>,
    ) {
        let __p = this.as_ptr() as *mut std___cpp2rust_callable_base_void__std_function_int__int___;
        let __p = __p as *mut std___cpp2rust_callable_base_void__std_function_int__int___;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_void__std_function_int__int___ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_callable_base_void__std_function_int__int___>>,
    ) {
        let _a0 =
            _a0.as_ptr() as *const std___cpp2rust_callable_base_void__std_function_int__int___;
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_void__std_function_int__int___::__VTABLE_0,
        ));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_void__std_function_int__int___::__VTABLE_0,
        ));
    }
}
impl Destructible for std___cpp2rust_callable_base_void__std_function_int__int___ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this =
            this.as_ptr() as *mut std___cpp2rust_callable_base_void__std_function_int__int___;
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_void__std_function_int__int___::__VTABLE_0,
        ));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std___cpp2rust_callable_base_int__int_ {
    pub __vptr: VPtr<std___cpp2rust_callable_base_int__int__VTable>,
}
pub struct std___cpp2rust_callable_base_int__int__VTable {
    pub __type: TypeInfo,
    pub __cast:
        unsafe fn(*mut std___cpp2rust_callable_base_int__int_, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std___cpp2rust_callable_base_int__int_),
    pub __destroy: unsafe fn(*mut std___cpp2rust_callable_base_int__int_),
    pub call: unsafe fn(LvalueRef<std___cpp2rust_callable_base_int__int_>, i32) -> i32,
    pub clone: unsafe fn(
        LvalueRef<Const<std___cpp2rust_callable_base_int__int_>>,
    ) -> *mut std___cpp2rust_callable_base_int__int_,
    pub type_: unsafe fn(
        LvalueRef<Const<std___cpp2rust_callable_base_int__int_>>,
    ) -> LvalueRef<Const<std_type_info>>,
}
impl std___cpp2rust_callable_base_int__int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__int__VTable =
        std___cpp2rust_callable_base_int__int__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_base_int__int_>(
                c"St24__cpp2rust_callable_baseIiJiEE",
            ),
            __cast: |__this, __type| unsafe {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                ::core::ptr::null_mut()
            },
            __delete: |_| pure_virtual_call(),
            __destroy: |_| pure_virtual_call(),
            call: |__this, __a0| pure_virtual_call(),
            clone: |__this| pure_virtual_call(),
            type_: |__this| pure_virtual_call(),
        };
    pub unsafe fn call_virtual(
        this: LvalueRef<std___cpp2rust_callable_base_int__int_>,
        __a0: i32,
    ) -> i32 {
        let __f = (*(this.as_ptr() as *mut std___cpp2rust_callable_base_int__int_))
            .__vptr
            .get()
            .call;
        __f(this, __a0)
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_int__int_>>,
    ) -> *mut std___cpp2rust_callable_base_int__int_ {
        let __f = (*(this.as_ptr() as *const std___cpp2rust_callable_base_int__int_))
            .__vptr
            .get()
            .clone;
        __f(this)
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_int__int_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        let __f = (*(this.as_ptr() as *const std___cpp2rust_callable_base_int__int_))
            .__vptr
            .get()
            .type_;
        __f(this)
    }
}
impl std___cpp2rust_callable_base_int__int_ {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_callable_base_int__int_) {
        let __p = __p as *mut std___cpp2rust_callable_base_int__int_;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_int__int_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_base_int__int_>) {
        let __p = this.as_ptr() as *mut std___cpp2rust_callable_base_int__int_;
        let __p = __p as *mut std___cpp2rust_callable_base_int__int_;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_int__int_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_callable_base_int__int_>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___cpp2rust_callable_base_int__int_;
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_int__int_::__VTABLE_0,
        ));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_int__int_::__VTABLE_0,
        ));
    }
}
impl Destructible for std___cpp2rust_callable_base_int__int_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_callable_base_int__int_;
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_int__int_::__VTABLE_0,
        ));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___ {
    pub __vptr: VPtr<std___cpp2rust_callable_base_Vec_2__double___std_function_int__int____VTable>,
}
pub struct std___cpp2rust_callable_base_Vec_2__double___std_function_int__int____VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(
        *mut std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___,
        ::std::any::TypeId,
    ) -> *mut (),
    pub __delete:
        unsafe fn(*mut std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___),
    pub __destroy:
        unsafe fn(*mut std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___),
    pub call: unsafe fn(
        LvalueRef<std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___>,
        RvalueRef<std_function_int__int__>,
    ) -> Vec_2__double_,
    pub clone:
        unsafe fn(
            LvalueRef<Const<std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___>>,
        )
            -> *mut std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___,
    pub type_: unsafe fn(
        LvalueRef<Const<std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___>>,
    ) -> LvalueRef<Const<std_type_info>>,
}
impl std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___ {
    const __VTABLE_0: std___cpp2rust_callable_base_Vec_2__double___std_function_int__int____VTable =
        std___cpp2rust_callable_base_Vec_2__double___std_function_int__int____VTable {
            __type: TypeInfo::of::<
                std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___,
            >(c"St24__cpp2rust_callable_baseI3VecILi2EdEJSt8functionIFiiEEEE"),
            __cast: |__this, __type| unsafe {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                ::core::ptr::null_mut()
            },
            __delete: |_| pure_virtual_call(),
            __destroy: |_| pure_virtual_call(),
            call: |__this, __a0| pure_virtual_call(),
            clone: |__this| pure_virtual_call(),
            type_: |__this| pure_virtual_call(),
        };
    pub unsafe fn call_virtual(
        this: LvalueRef<std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___>,
        __a0: RvalueRef<std_function_int__int__>,
    ) -> Vec_2__double_ {
        let __f = (*(this.as_ptr()
            as *mut std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___))
            .__vptr
            .get()
            .call;
        __f(this, __a0)
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<
            Const<std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___>,
        >,
    ) -> *mut std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___ {
        let __f = (*(this.as_ptr()
            as *const std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___))
            .__vptr
            .get()
            .clone;
        __f(this)
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<
            Const<std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___>,
        >,
    ) -> LvalueRef<Const<std_type_info>> {
        let __f = (*(this.as_ptr()
            as *const std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___))
            .__vptr
            .get()
            .type_;
        __f(this)
    }
}
impl std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___ {
    unsafe fn delete_virtual(
        __p: *mut std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___,
    ) {
        let __p = __p as *mut std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___>,
    ) {
        let __p = this.as_ptr()
            as *mut std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___;
        let __p = __p as *mut std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<
            Const<std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___>,
        >,
    ) {
        let _a0 = _a0.as_ptr()
            as *const std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___;
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___::__VTABLE_0,
        ));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___::__VTABLE_0,
        ));
    }
}
impl Destructible for std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___;
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___::__VTABLE_0,
        ));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___
{
    pub __base: std___cpp2rust_callable_base_void__std_function_int__int___,
    f_: FnPtr<fn(ParameterObject<std_function_int__int__>)>,
}
impl std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___ { const __VTABLE_0: std___cpp2rust_callable_base_void__std_function_int__int____VTable = std___cpp2rust_callable_base_void__std_function_int__int____VTable {__type: TypeInfo::of::<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___>(c"St19__cpp2rust_callableIZ4wrapIdESt8functionIFvS1_IFiiEEEES1_IF3VecILi2ET_ES3_EERS8_EUlS3_E_vJS3_EE"),__cast: |__this, __type| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___, __base) as *mut std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___  ; if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___>() { return __p.cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___, __base) as *mut std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)); ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___, __base) as *mut std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },call: |__this, __a0,| unsafe { std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___::call(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std___cpp2rust_callable_base_void__std_function_int__int___  , std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___, __base) as *mut std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___  ), __a0,) },clone: |__this, | unsafe { std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___::clone(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *const std___cpp2rust_callable_base_void__std_function_int__int___  , std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___, __base) as *const std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___  ), ) },type_: |__this, | unsafe { std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___::type_(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *const std___cpp2rust_callable_base_void__std_function_int__int___  , std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___, __base) as *const std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___  ), ) },}; pub unsafe fn call_virtual(this: LvalueRef<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___>, __a0: RvalueRef<std_function_int__int__ >,) { std___cpp2rust_callable_base_void__std_function_int__int___::call_virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___  , __base) as *mut std___cpp2rust_callable_base_void__std_function_int__int___  ), __a0,) } pub unsafe fn clone_virtual(this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___>>, )  -> *mut std___cpp2rust_callable_base_void__std_function_int__int___ { std___cpp2rust_callable_base_void__std_function_int__int___::clone_virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *const std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___  , __base) as *const std___cpp2rust_callable_base_void__std_function_int__int___  ), ) } pub unsafe fn type__virtual(this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___>>, )  -> LvalueRef<Const<std_type_info >> { std___cpp2rust_callable_base_void__std_function_int__int___::type__virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *const std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___  , __base) as *const std___cpp2rust_callable_base_void__std_function_int__int___  ), ) } }
impl std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___ { unsafe fn delete_virtual(__p: *mut std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___ ) { let __p =  base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_void__std_function_int__int___  ; let __f = (*__p).__vptr.get().__delete; __f(__p); } }
impl std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___ { unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___>) { let __p =  this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___  ; let __p =  base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_void__std_function_int__int___  ; let __f = (*__p).__vptr.get().__destroy; __f(__p); } }
impl std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___ { pub unsafe fn constructor_1(this: *mut Self, f: LvalueRef<Const<FnPtr<fn(ParameterObject<std_function_int__int__ >,)> >>, ) { let f =  f.as_ptr() as *const FnPtr<fn(ParameterObject<std_function_int__int__ >,)>  ; std___cpp2rust_callable_base_void__std_function_int__int___::constructor_1(&raw mut (*this).__base) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___::__VTABLE_0)); (&raw mut (*this).f_).write(( * f ) .copy_from() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).f_));
 } }); } pub unsafe fn constructor_2(this: *mut Self, f: RvalueRef<FnPtr<fn(ParameterObject<std_function_int__int__ >,)> >, ) { let f =  f.as_ptr() as *mut FnPtr<fn(ParameterObject<std_function_int__int__ >,)>  ; std___cpp2rust_callable_base_void__std_function_int__int___::constructor_1(&raw mut (*this).__base) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___::__VTABLE_0)); (&raw mut (*this).f_).write(( * f ) .move_from() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).f_));
 } }); } pub unsafe fn call ( this: LvalueRef<Self> , args: RvalueRef<std_function_int__int__ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___  ; let args =  args.as_ptr() as *mut std_function_int__int__  ; { { temporary!(__tmp_0: std_function_int__int__ = ZeroInitialization::zero_init());  { temporary!(__tmp_0, std_function_int__int__::constructor_4(&raw mut __tmp_0, RvalueRef::bind(args )) ); ( * this ) . f_ .call ( ParameterObject::bind(& mut __tmp_0) , ) }   } ;
return ;
;
} } pub unsafe fn clone ( this: LvalueRef<Const<Self>> , ) -> *mut std___cpp2rust_callable_base_void__std_function_int__int___ { let this =  this.as_ptr() as *const std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___  ; return  base_ptr!({ let __p: *mut std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___  = Box::leak(Box::new(<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___ >::zero_init())); std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___::constructor_1(__p, LvalueRef::bind(& ( * this ) . f_ )) ;
__p } , __base) as *mut std___cpp2rust_callable_base_void__std_function_int__int___   ;
} pub unsafe fn type_ ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_type_info >> { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *const std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___  ; return LvalueRef ::bind (  (type_info_of_1 ( c"Z4wrapIdESt8functionIFvS0_IFiiEEEES0_IF3VecILi2ET_ES2_EERS7_EUlS2_E_" .as_ptr() , ) ).as_ptr() as *const std_type_info   ) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___ >>, ) { let _a0 =  _a0.as_ptr() as *const std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___  ; std___cpp2rust_callable_base_void__std_function_int__int___::constructor_2(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___::__VTABLE_0)); (&raw mut (*this).f_).write(( * _a0 ) . f_ .copy_from() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).f_));
 } }); } pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___  ; std___cpp2rust_callable_base_void__std_function_int__int___::constructor_2(&raw mut (*this).__base, LvalueRef::bind(& mut ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___::__VTABLE_0)); (&raw mut (*this).f_).write(( * _a0 ) . f_ .move_from() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).f_));
 } }); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___
{
    pub __base: std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___,
    f_: FnPtr<fn(ParameterObject<std_function_int__int__>) -> Vec_2__double_>,
}
impl std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___ { const __VTABLE_0: std___cpp2rust_callable_base_Vec_2__double___std_function_int__int____VTable = std___cpp2rust_callable_base_Vec_2__double___std_function_int__int____VTable {__type: TypeInfo::of::<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___>(c"St19__cpp2rust_callableIZ4mainE3$_03VecILi2EdEJSt8functionIFiiEEEE"),__cast: |__this, __type| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___, __base) as *mut std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___  ; if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___>() { return __p.cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___, __base) as *mut std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)); ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___, __base) as *mut std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },call: |__this, __a0,| unsafe { std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___::call(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___  , std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___, __base) as *mut std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___  ), __a0,) },clone: |__this, | unsafe { std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___::clone(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *const std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___  , std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___, __base) as *const std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___  ), ) },type_: |__this, | unsafe { std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___::type_(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *const std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___  , std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___, __base) as *const std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___  ), ) },}; pub unsafe fn call_virtual(this: LvalueRef<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___>, __a0: RvalueRef<std_function_int__int__ >,)  -> Vec_2__double_ { std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___::call_virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___  , __base) as *mut std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___  ), __a0,) } pub unsafe fn clone_virtual(this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___>>, )  -> *mut std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___ { std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___::clone_virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *const std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___  , __base) as *const std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___  ), ) } pub unsafe fn type__virtual(this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___>>, )  -> LvalueRef<Const<std_type_info >> { std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___::type__virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *const std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___  , __base) as *const std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___  ), ) } }
impl std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___ { unsafe fn delete_virtual(__p: *mut std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___ ) { let __p =  base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___  ; let __f = (*__p).__vptr.get().__delete; __f(__p); } }
impl std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___ { unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___>) { let __p =  this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___  ; let __p =  base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___  ; let __f = (*__p).__vptr.get().__destroy; __f(__p); } }
impl std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___ { pub unsafe fn constructor_1(this: *mut Self, f: LvalueRef<Const<FnPtr<fn(ParameterObject<std_function_int__int__ >,) -> Vec_2__double_ > >>, ) { let f =  f.as_ptr() as *const FnPtr<fn(ParameterObject<std_function_int__int__ >,) -> Vec_2__double_ >  ; std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___::constructor_1(&raw mut (*this).__base) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___::__VTABLE_0)); (&raw mut (*this).f_).write(( * f ) .copy_from() ); } pub unsafe fn constructor_2(this: *mut Self, f: RvalueRef<FnPtr<fn(ParameterObject<std_function_int__int__ >,) -> Vec_2__double_ > >, ) { let f =  f.as_ptr() as *mut FnPtr<fn(ParameterObject<std_function_int__int__ >,) -> Vec_2__double_ >  ; std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___::constructor_1(&raw mut (*this).__base) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___::__VTABLE_0)); (&raw mut (*this).f_).write(( * f ) .move_from() ); } pub unsafe fn call ( this: LvalueRef<Self> , args: RvalueRef<std_function_int__int__ >, ) -> Vec_2__double_ { let this =  this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___  ; let args =  args.as_ptr() as *mut std_function_int__int__  ; { return { temporary!(__tmp_1: std_function_int__int__ = ZeroInitialization::zero_init());  { temporary!(__tmp_1, std_function_int__int__::constructor_4(&raw mut __tmp_1, RvalueRef::bind(args )) ); ( * this ) . f_ .call ( ParameterObject::bind(& mut __tmp_1) , ) }   } ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn clone ( this: LvalueRef<Const<Self>> , ) -> *mut std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___ { let this =  this.as_ptr() as *const std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___  ; return  base_ptr!({ let __p: *mut std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___  = Box::leak(Box::new(<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___ >::zero_init())); std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___::constructor_1(__p, LvalueRef::bind(& ( * this ) . f_ )) ;
__p } , __base) as *mut std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___   ;
} pub unsafe fn type_ ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_type_info >> { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *const std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___  ; return LvalueRef ::bind (  (type_info_of_1 ( c"Z4mainE3$_0" .as_ptr() , ) ).as_ptr() as *const std_type_info   ) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___ >>, ) { let _a0 =  _a0.as_ptr() as *const std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___  ; std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___::constructor_2(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___::__VTABLE_0)); (&raw mut (*this).f_).write(( * _a0 ) . f_ .copy_from() ); } pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___  ; std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___::constructor_2(&raw mut (*this).__base, LvalueRef::bind(& mut ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___::__VTABLE_0)); (&raw mut (*this).f_).write(( * _a0 ) . f_ .move_from() ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_
{
    pub __base: std___cpp2rust_callable_base_int__int_,
    f_: FnPtr<fn(i32) -> i32>,
}
impl std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__int__VTable = std___cpp2rust_callable_base_int__int__VTable {__type: TypeInfo::of::<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_>(c"St19__cpp2rust_callableIZ4mainE3$_0iJiEE"),__cast: |__this, __type| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_, __base) as *mut std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_  ; if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_>() { return __p.cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_, __base) as *mut std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)); ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_, __base) as *mut std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },call: |__this, __a0,| unsafe { std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_::call(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std___cpp2rust_callable_base_int__int_  , std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_, __base) as *mut std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_  ), __a0,) },clone: |__this, | unsafe { std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_::clone(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *const std___cpp2rust_callable_base_int__int_  , std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_, __base) as *const std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_  ), ) },type_: |__this, | unsafe { std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_::type_(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *const std___cpp2rust_callable_base_int__int_  , std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_, __base) as *const std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_  ), ) },};
    pub unsafe fn call_virtual(
        this: LvalueRef<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_>,
        __a0: i32,
    ) -> i32 {
        std___cpp2rust_callable_base_int__int_::call_virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_  , __base) as *mut std___cpp2rust_callable_base_int__int_  ), __a0,)
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_>>,
    ) -> *mut std___cpp2rust_callable_base_int__int_ {
        std___cpp2rust_callable_base_int__int_::clone_virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *const std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_  , __base) as *const std___cpp2rust_callable_base_int__int_  ), )
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_int__int_::type__virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *const std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_  , __base) as *const std___cpp2rust_callable_base_int__int_  ), )
    }
}
impl std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_ {
    unsafe fn delete_virtual(
        __p: *mut std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_,
    ) {
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__int_;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_>,
    ) {
        let __p =  this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_  ;
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__int_;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_ {
    pub unsafe fn constructor_1(this: *mut Self, f: LvalueRef<Const<FnPtr<fn(i32) -> i32>>>) {
        let f = f.as_ptr() as *const FnPtr<fn(i32) -> i32>;
        std___cpp2rust_callable_base_int__int_::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_::__VTABLE_0));
        (&raw mut (*this).f_).write((*f).copy_from());
    }
    pub unsafe fn constructor_2(this: *mut Self, f: RvalueRef<FnPtr<fn(i32) -> i32>>) {
        let f = f.as_ptr() as *mut FnPtr<fn(i32) -> i32>;
        std___cpp2rust_callable_base_int__int_::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_::__VTABLE_0));
        (&raw mut (*this).f_).write((*f).move_from());
    }
    pub unsafe fn call(this: LvalueRef<Self>, mut args: i32) -> i32 {
        let this =  this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_  ;
        {
            return (*this).f_.call(args);
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn clone(
        this: LvalueRef<Const<Self>>,
    ) -> *mut std___cpp2rust_callable_base_int__int_ {
        let this =  this.as_ptr() as *const std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_  ;
        return base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_  = Box::leak(Box::new(<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_ >::zero_init()));
                std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_::constructor_1(__p, LvalueRef::bind(& ( * this ) . f_ )) ;
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_int__int_;
    }
    pub unsafe fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this =  this.as_ptr() as *const std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_  ;
        return LvalueRef::bind(
            (type_info_of_1(c"Z4mainE3$_0".as_ptr())).as_ptr() as *const std_type_info
        );
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_ >>,
    ) {
        let _a0 =  _a0.as_ptr() as *const std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_  ;
        std___cpp2rust_callable_base_int__int_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_::__VTABLE_0));
        (&raw mut (*this).f_).write((*_a0).f_.copy_from());
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_ >,
    ) {
        let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_  ;
        std___cpp2rust_callable_base_int__int_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_::__VTABLE_0));
        (&raw mut (*this).f_).write((*_a0).f_.move_from());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Vec_2__double_ {
    pub at: [f64; 2],
}
impl Vec_2__double_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn operator_index(this: LvalueRef<Self>, mut i: i32) -> LvalueRef<f64> {
        let this = this.as_ptr() as *mut Vec_2__double_;
        return LvalueRef::bind((*this).at.as_mut_ptr().offset((i) as isize) as *mut f64);
    }
}
impl Default for Vec_2__double_ {
    fn default() -> Self {
        unsafe { Vec_2__double_ { at: [0_f64; 2] } }
    }
}
pub unsafe fn wrap_2(
    __return: *mut std_function_void__std_function_int__int____,
    est: ParameterObject<std_function_Vec_2__double___std_function_int__int____>,
    out: LvalueRef<Vec_2__double_>,
) {
    let est = est.as_ptr() as *const std_function_Vec_2__double___std_function_int__int____;
    let out = out.as_ptr() as *mut Vec_2__double_;
    {
        temporary!(__tmp_2: FnPtr<fn(ParameterObject<std_function_int__int__ >,)> = ZeroInitialization::zero_init());
        std_function_void__std_function_int__int____::constructor_5_1(
            __return,
            RvalueRef::bind(temporary!(
                __tmp_2 = lambda!(
                    {
                        #[copy_constructor(std_function_Vec_2__double___std_function_int__int____::constructor_3)] let est : std_function_Vec_2__double___std_function_int__int____ = { let mut __v: std_function_Vec_2__double___std_function_int__int____  = ZeroInitialization::zero_init(); std_function_Vec_2__double___std_function_int__int____::constructor_3(&raw mut __v, LvalueRef::bind(est )) ;
__v } ;
                        let out: *mut Vec_2__double_ = out;
                    },
                    |m: ParameterObject<std_function_int__int__>| {
                        let m = m.as_ptr() as *mut std_function_int__int__;
                        {
                            temporary!(__tmp_3: std_function_int__int__ = ZeroInitialization::zero_init());
                            (*out) = {
                                let __object = &raw const est;
                                temporary!(
                                    __tmp_3,
                                    std_function_int__int__::constructor_3(
                                        &raw mut __tmp_3,
                                        LvalueRef::bind(m)
                                    )
                                );
                                std_function_Vec_2__double___std_function_int__int____ :: operator_call ( LvalueRef::bind(__object) , ParameterObject::bind(& mut __tmp_3) , )
                            }
                        };
                    }
                )
            )),
        )
    };
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Poly {
    pub __vptr: VPtr<Poly_VTable>,
}
pub struct Poly_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut Poly, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut Poly),
    pub __destroy: unsafe fn(*mut Poly),
}
impl Poly {
    const __VTABLE_0: Poly_VTable = Poly_VTable {
        __type: TypeInfo::of::<Poly>(c"4Poly"),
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
impl Poly {
    unsafe fn delete_virtual(__p: *mut Poly) {
        let __p = __p as *mut Poly;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Poly {
    unsafe fn destroy_virtual(this: LvalueRef<Poly>) {
        let __p = this.as_ptr() as *mut Poly;
        let __p = __p as *mut Poly;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Poly {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&Poly::__VTABLE_0));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Poly>>) {
        let _a0 = _a0.as_ptr() as *const Poly;
        (&raw mut (*this).__vptr).write(VPtr::new(&Poly::__VTABLE_0));
    }
}
impl Destructible for Poly {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Poly;
        (&raw mut (*this).__vptr).write(VPtr::new(&Poly::__VTABLE_0));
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
pub struct PolyPtr {
    pub p: *mut Poly,
}
impl PolyPtr {
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Poly> {
        let this = this.as_ptr() as *const PolyPtr;
        return LvalueRef::bind(&mut (*(*this).p));
    }
}
pub static mut last_3: std::cell::LazyCell<*const std_type_info> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
pub unsafe fn evaluated_4() -> bool {
    let mut r: bool = false;
    let t: *const std_type_info = (type_info_of_1(c"i".as_ptr())).as_ptr() as *const std_type_info;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut last_3)) = t;
    return r;
}
pub unsafe fn evaluated_5() -> bool {
    let mut r: bool = false;
    let t: *const std_type_info =
        (type_info_of_1(c"5Plain".as_ptr())).as_ptr() as *const std_type_info;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut last_3)) = t;
    return r;
}
pub unsafe fn evaluated_6() -> bool {
    let mut r: bool = false;
    let t: *const std_type_info = (type_info_of_1({
        let __p: *const Poly = {
            r = true;
            ::std::hint::black_box(::std::ptr::null_mut::<Poly>())
        };
        if __p.is_null() {
            std::ptr::null()
        } else {
            let __p = __p as *mut Poly;
            (*__p).__vptr.get().__type.name_unsafe()
        }
    }))
    .as_ptr() as *const std_type_info;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut last_3)) = t;
    return r;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Plain {
    __empty: EmptyObject,
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut v: Vec_2__double_ = <Vec_2__double_>::default();
    {
        temporary!(__tmp_6: FnPtr<fn(ParameterObject<std_function_int__int__ >,) -> Vec_2__double_ > = ZeroInitialization::zero_init());
        temporary!(__tmp_5: std_function_Vec_2__double___std_function_int__int____ = ZeroInitialization::zero_init());
        temporary!(__tmp_4: std_function_void__std_function_int__int____ = ZeroInitialization::zero_init());
        temporary!(__tmp_8: FnPtr<fn(i32 ,) -> i32 > = ZeroInitialization::zero_init());
        temporary!(__tmp_7: std_function_int__int__ = ZeroInitialization::zero_init());
        {
            let __object = &(*(temporary!(__tmp_4, {
                temporary!(
                    __tmp_5,
                    std_function_Vec_2__double___std_function_int__int____::constructor_5_1(
                        &raw mut __tmp_5,
                        RvalueRef::bind(temporary!(
                            __tmp_6 = FnPtr::<
                                fn(ParameterObject<std_function_int__int__>) -> Vec_2__double_,
                            >::new(
                                |m: ParameterObject<std_function_int__int__>| -> Vec_2__double_ {
                                    unsafe {
                                        let m = m.as_ptr() as *mut std_function_int__int__;
                                        let mut r: Vec_2__double_ = <Vec_2__double_>::default();
                                        (*((Vec_2__double_::operator_index(
                                            LvalueRef::bind(&raw mut r),
                                            0,
                                        ))
                                        .as_ptr()
                                            as *mut f64)) = std_function_int__int__::operator_call(
                                            LvalueRef::bind(&raw const (*m)),
                                            1,
                                        )
                                            as f64;
                                        (*((Vec_2__double_::operator_index(
                                            LvalueRef::bind(&raw mut r),
                                            1,
                                        ))
                                        .as_ptr()
                                            as *mut f64)) = std_function_int__int__::operator_call(
                                            LvalueRef::bind(&raw const (*m)),
                                            2,
                                        )
                                            as f64;
                                        return r;
                                    }
                                }
                            )
                        ))
                    )
                );
                wrap_2(
                    &raw mut __tmp_4,
                    ParameterObject::bind(&mut __tmp_5),
                    LvalueRef::bind(&mut v),
                )
            })));
            temporary!(
                __tmp_7,
                std_function_int__int__::constructor_5_1(
                    &raw mut __tmp_7,
                    RvalueRef::bind(temporary!(
                        __tmp_8 = FnPtr::<fn(i32) -> i32>::new(|mut x: i32| -> i32 {
                            unsafe {
                                return (x) * (3);
                            }
                        })
                    ))
                )
            );
            std_function_void__std_function_int__int____::operator_call(
                LvalueRef::bind(__object),
                ParameterObject::bind(&mut __tmp_7),
            )
        }
    };
    libc::printf(
        c"%g %g\n".as_ptr() as *const libc::c_char,
        *((Vec_2__double_::operator_index(LvalueRef::bind(&raw mut v), 0)).as_ptr() as *mut f64),
        *((Vec_2__double_::operator_index(LvalueRef::bind(&raw mut v), 1)).as_ptr() as *mut f64),
    );
    let mut p: PolyPtr = PolyPtr {
        p: {
            let __p: *mut Poly = Box::leak(Box::new(<Poly>::zero_init()));
            Poly::constructor_1(__p);
            __p
        },
    };
    let mut t: *const std_type_info = (type_info_of_1({
        let __p: *const Poly =
            (PolyPtr::operator_deref(LvalueRef::bind(&raw const p))).as_ptr() as *mut Poly;
        if __p.is_null() {
            std::ptr::null()
        } else {
            let __p = __p as *mut Poly;
            (*__p).__vptr.get().__type.name_unsafe()
        }
    }))
    .as_ptr() as *const std_type_info;
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        std_type_info::operator_eq(
            LvalueRef::bind(&raw const (*t)),
            LvalueRef::bind((type_info_of_1(c"4Poly".as_ptr())).as_ptr() as *const std_type_info),
        ) as i32,
    );
    {
        let __p = p.p;
        if !__p.is_null() {
            let __p = __p as *mut Poly;
            let __f = (*__p).__vptr.get().__delete;
            __f(__p);
        }
    };
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        evaluated_4() as i32,
        evaluated_5() as i32,
    );
    match ::libcc2rs::catch::<()>(&["St10bad_typeid"], || unsafe {
        evaluated_6();
        libc::printf(c"no\n".as_ptr() as *const libc::c_char);
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_bad_typeid>("St10bad_typeid") {
                libc::printf(c"bad typeid\n".as_ptr() as *const libc::c_char);
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    0
}
pub unsafe fn type_info_of_1(mut name: *const libc::c_char) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        throwing___throw_bad_typeid_9();
    }
    {
        let mut node: *mut Node_7 = *std::cell::LazyCell::force_mut(&mut *&raw mut first_8);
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
    (*std::cell::LazyCell::force_mut(&mut *&raw mut first_8)) = {
        let __p: *mut Node_7 = Box::leak(Box::new(<Node_7>::zero_init()));
        {
            std_type_info::constructor_1(&raw mut (*__p).info, name);
            (&raw mut (*__p).next).write(*std::cell::LazyCell::force_mut(&mut *&raw mut first_8));
        };
        __p
    };
    return LvalueRef::bind(&(*(*std::cell::LazyCell::force_mut(&mut *&raw mut first_8))).info);
}
pub unsafe fn throwing___throw_bad_typeid_9() {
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
pub unsafe fn throwing___throw_bad_function_call_0() {
    ::libcc2rs::throw_unsafe(
        {
            let __p: *mut std_bad_function_call =
                Box::leak(Box::new(<std_bad_function_call>::zero_init()));
            std_bad_function_call::constructor_1(__p);
            __p
        },
        "std::bad_function_call",
        [
            ("St17bad_function_call", |__p| Box::new(__p)),
            ("St9exception", |__p| {
                Box::new(base_ptr!(__p, __base) as *mut std_exception)
            }),
        ],
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Node_7 {
    pub info: std_type_info,
    pub next: *mut Node_7,
}
static mut first_8: std::cell::LazyCell<*mut Node_7> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
impl CopyAssignable for std_function_Vec_2__double___std_function_int__int____ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_function_Vec_2__double___std_function_int__int____::copy_assign is never defined"
        )
    }
}
impl MoveAssignable for std_function_Vec_2__double___std_function_int__int____ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_function_Vec_2__double___std_function_int__int____::move_assign is never defined"
        )
    }
}
impl CopyAssignable for std_function_int__int__ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_function_int__int__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_function_int__int__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_function_int__int__::move_assign is never defined")
    }
}
impl CopyAssignable for std_function_void__std_function_int__int____ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_function_void__std_function_int__int____::copy_assign is never defined")
    }
}
impl MoveAssignable for std_function_void__std_function_int__int____ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_function_void__std_function_int__int____::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const last_3);
}
