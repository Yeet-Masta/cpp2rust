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
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_type_info {
    name_: *const libc::c_char,
}
impl std_type_info {
    pub unsafe fn constructor_1(this: *mut Self, mut name: *const libc::c_char) {
        (&raw mut (*this).name_).write(name);
    }
    pub unsafe fn name(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const std_type_info);
        return (*this).name_;
    }
    pub unsafe fn before(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_type_info);
        let other = (other.as_ptr() as *const std_type_info);
        return ((std_type_info::__compare(LvalueRef::bind(this), LvalueRef::bind(other))) < (0));
    }
    pub unsafe fn hash_code(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const std_type_info);
        let mut hash: usize = (14695981039346656037_u64 as usize);
        {
            let mut c: *const libc::c_char = (*this).name_;
            'loop_: while (((*c) as i32) != (0)) {
                'for_body: {
                    hash = ((((hash) ^ (((*c) as u8) as usize)) as u64)
                        .wrapping_mul((1099511628211_u64 as u64))
                        as usize);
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
        let this = (this.as_ptr() as *const std_type_info);
        let other = (other.as_ptr() as *const std_type_info);
        return ((std_type_info::__compare(LvalueRef::bind(this), LvalueRef::bind(other))) == (0));
    }
    unsafe fn __compare(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> i32 {
        let this = (this.as_ptr() as *const std_type_info);
        let other = (other.as_ptr() as *const std_type_info);
        let mut a: *const libc::c_char = (*this).name_;
        let mut b: *const libc::c_char = (*other).name_;
        'loop_: while (((*a) as i32) != (0)) && (((*a) as i32) == ((*b) as i32)) {
            a.prefix_inc();
            b.prefix_inc();
        }
        return ((((*a) as u8) as i32) - (((*b) as u8) as i32));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_int_ {
    __empty: u8,
}
impl std_less_int_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_less_int_);
        let a = (a.as_ptr() as *const i32);
        let b = (b.as_ptr() as *const i32);
        return ((*a) < (*b));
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
                (derived_ptr!(__this, std_bad_function_call, __base) as *mut std_bad_function_call);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_bad_function_call>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return (base_ptr!(__p, __base) as *mut std_exception).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p =
                (derived_ptr!(__this, std_bad_function_call, __base) as *mut std_bad_function_call);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        what: |__this| unsafe {
            std_bad_function_call::what(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *const std_exception),
                    std_bad_function_call,
                    __base
                ) as *const std_bad_function_call),
            ))
        },
    };
    pub unsafe fn what_virtual(
        this: LvalueRef<Const<std_bad_function_call>>,
    ) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *const std_bad_function_call), __base)
                as *const std_exception),
        ))
    }
}
impl Upcast<std_exception> for std_bad_function_call {
    unsafe fn upcast(__p: *mut std_bad_function_call) -> *mut std_exception {
        (base_ptr!(__p, __base) as *mut std_exception)
    }
}
impl Downcast<std_bad_function_call> for std_exception {
    unsafe fn downcast(__p: *mut std_exception) -> *mut std_bad_function_call {
        (derived_ptr!(__p, std_bad_function_call, __base) as *mut std_bad_function_call)
    }
}
impl Polymorphic for std_bad_function_call {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std_bad_function_call) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std_bad_function_call {
    unsafe fn delete_virtual(__p: *mut std_bad_function_call) {
        let __p = (base_ptr!(__p, __base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_bad_function_call {
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const std_bad_function_call);
        return c"bad_function_call".as_ptr();
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_bad_function_call>>) {
        let _a0 = (_a0.as_ptr() as *const std_bad_function_call);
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
        let _a0 = (_a0.as_ptr() as *mut std_bad_function_call);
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
impl std_function_void__int__ {
    pub unsafe fn constructor_5_1(this: *mut Self, f: RvalueRef<FnPtr<fn(i32)>>) {
        let f = (f.as_ptr() as *mut FnPtr<fn(i32)>);
        (&raw mut (*this).callable_).write(
            std_function_void__int__::make_14_class__lambda_at_exceptions_std_cpp_109_32_(
                RvalueRef::bind(f),
            ),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_function_void__int__ {
    callable_: *mut std___cpp2rust_callable_base_void__int_,
}
impl std_function_void__int__ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut args: i32) {
        let this = (this.as_ptr() as *const std_function_void__int__);
        if ((*this).callable_).is_null() {
            throwing___throw_bad_function_call_0();
        }
        std___cpp2rust_callable_base_void__int_::call_virtual(
            LvalueRef::bind(&raw mut (*(*this).callable_)),
            args,
        );
        return;
    }
    unsafe fn make_14_class__lambda_at_exceptions_std_cpp_109_32_(
        f: RvalueRef<FnPtr<fn(i32)>>,
    ) -> *mut std___cpp2rust_callable_base_void__int_ {
        let f = (f.as_ptr() as *mut FnPtr<fn(i32)>);
        {}
        return (base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_  = Box::leak(Box::new(<std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_ >::zero_init()));
                std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_::constructor_2(__p, RvalueRef::bind(f )) ;
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_void__int_);
    }
}
impl Destructible for std_function_void__int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_function_void__int__);
        {
            let __p = (*this).callable_;
            if !__p.is_null() {
                let __p = (__p as *mut std___cpp2rust_callable_base_void__int_);
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std___cpp2rust_callable_base_void__int_ {
    pub __vptr: VPtr<std___cpp2rust_callable_base_void__int__VTable>,
}
pub struct std___cpp2rust_callable_base_void__int__VTable {
    pub __type: TypeInfo,
    pub __cast:
        unsafe fn(*mut std___cpp2rust_callable_base_void__int_, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std___cpp2rust_callable_base_void__int_),
    pub call: unsafe fn(LvalueRef<std___cpp2rust_callable_base_void__int_>, i32),
    pub clone: unsafe fn(
        LvalueRef<Const<std___cpp2rust_callable_base_void__int_>>,
    ) -> *mut std___cpp2rust_callable_base_void__int_,
}
impl std___cpp2rust_callable_base_void__int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_void__int__VTable =
        std___cpp2rust_callable_base_void__int__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_base_void__int_>(
                c"St24__cpp2rust_callable_baseIvJiEE",
            ),
            __cast: |__this, __type| unsafe {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_void__int_>() {
                    return __p.cast();
                }
                ::core::ptr::null_mut()
            },
            __delete: |_| pure_virtual_call(),
            call: |__this, __a0| pure_virtual_call(),
            clone: |__this| pure_virtual_call(),
        };
    pub unsafe fn call_virtual(
        this: LvalueRef<std___cpp2rust_callable_base_void__int_>,
        __a0: i32,
    ) {
        let __f = (*(this.as_ptr() as *mut std___cpp2rust_callable_base_void__int_))
            .__vptr
            .get()
            .call;
        __f(this, __a0)
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_void__int_>>,
    ) -> *mut std___cpp2rust_callable_base_void__int_ {
        let __f = (*(this.as_ptr() as *const std___cpp2rust_callable_base_void__int_))
            .__vptr
            .get()
            .clone;
        __f(this)
    }
}
impl Polymorphic for std___cpp2rust_callable_base_void__int_ {
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut std___cpp2rust_callable_base_void__int_,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut std___cpp2rust_callable_base_void__int_);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___cpp2rust_callable_base_void__int_ {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_callable_base_void__int_) {
        let __p = (__p as *mut std___cpp2rust_callable_base_void__int_);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_void__int_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_callable_base_void__int_>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std___cpp2rust_callable_base_void__int_);
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_void__int_::__VTABLE_0,
        ));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_void__int_::__VTABLE_0,
        ));
    }
}
impl Destructible for std___cpp2rust_callable_base_void__int_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___cpp2rust_callable_base_void__int_);
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_void__int_::__VTABLE_0,
        ));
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
pub struct std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_ {
    pub __base: std___cpp2rust_callable_base_void__int_,
    f_: FnPtr<fn(i32)>,
}
impl std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_void__int__VTable =
        std___cpp2rust_callable_base_void__int__VTable {
            __type: TypeInfo::of::<
                std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_,
            >(c"St19__cpp2rust_callableIZ4mainE3$_0vJiEE"),
            __cast: |__this, __type| unsafe {
                let __p = (derived_ptr!(__this, std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_, __base) as *mut std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_ );
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                if __type
                    == ::std::any::TypeId::of::<
                        std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_,
                    >()
                {
                    return __p.cast();
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_void__int_>() {
                    return (base_ptr!(__p, __base)
                        as *mut std___cpp2rust_callable_base_void__int_)
                        .cast();
                }
                ::core::ptr::null_mut()
            },
            __delete: |__this| unsafe {
                let __p = (derived_ptr!(__this, std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_, __base) as *mut std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_ );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p));
            },
            call: |__this, __a0| unsafe {
                std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_::call(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *mut std___cpp2rust_callable_base_void__int_ ), std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_, __base) as *mut std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_ )), __a0,)
            },
            clone: |__this| unsafe {
                std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_::clone(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *const std___cpp2rust_callable_base_void__int_ ), std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_, __base) as *const std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_ )), )
            },
        };
    pub unsafe fn call_virtual(
        this: LvalueRef<std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_>,
        __a0: i32,
    ) {
        std___cpp2rust_callable_base_void__int_::call_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_ ), __base) as *mut std___cpp2rust_callable_base_void__int_ )), __a0,)
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<
            Const<std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_>,
        >,
    ) -> *mut std___cpp2rust_callable_base_void__int_ {
        std___cpp2rust_callable_base_void__int_::clone_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *const std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_ ), __base) as *const std___cpp2rust_callable_base_void__int_ )), )
    }
}
impl Upcast<std___cpp2rust_callable_base_void__int_>
    for std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_,
    ) -> *mut std___cpp2rust_callable_base_void__int_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_void__int_)
    }
}
impl Downcast<std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_>
    for std___cpp2rust_callable_base_void__int_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_callable_base_void__int_,
    ) -> *mut std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_,
            __base
        )
            as *mut std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_)
    }
}
impl Polymorphic for std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_ {
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_void__int_);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_ {
    unsafe fn delete_virtual(
        __p: *mut std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_,
    ) {
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_void__int_);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_ {
    pub unsafe fn constructor_1(this: *mut Self, f: LvalueRef<Const<FnPtr<fn(i32)>>>) {
        let f = (f.as_ptr() as *const FnPtr<fn(i32)>);
        std___cpp2rust_callable_base_void__int_::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*f).copy_from());
    }
    pub unsafe fn constructor_2(this: *mut Self, f: RvalueRef<FnPtr<fn(i32)>>) {
        let f = (f.as_ptr() as *mut FnPtr<fn(i32)>);
        std___cpp2rust_callable_base_void__int_::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*f).move_from());
    }
    pub unsafe fn call(this: LvalueRef<Self>, mut args: i32) {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_);
        {
            (*this).f_.call(args);
            return;
        }
    }
    pub unsafe fn clone(
        this: LvalueRef<Const<Self>>,
    ) -> *mut std___cpp2rust_callable_base_void__int_ {
        let this = (this.as_ptr()
            as *const std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_);
        return (base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_  = Box::leak(Box::new(<std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_ >::zero_init()));
                std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_::constructor_1(__p, LvalueRef::bind(& ( * this ) . f_ )) ;
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_void__int_);
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<
            Const<std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_>,
        >,
    ) {
        let _a0 = (_a0.as_ptr()
            as *const std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_);
        std___cpp2rust_callable_base_void__int_::constructor_2(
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
            &std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*_a0).f_.copy_from());
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_>,
    ) {
        let _a0 = (_a0.as_ptr()
            as *mut std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_);
        std___cpp2rust_callable_base_void__int_::constructor_2(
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
            &std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*_a0).f_.move_from());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_G_ {
    __empty: u8,
}
impl std_default_delete_G_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut G) {
        let this = (this.as_ptr() as *const std_default_delete_G_);
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(((::std::mem::size_of::<G>()) > (0_usize)), "sizeof(T) > 0");;
        {
            let __p = p;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_G_ptr__std_default_delete_G___true_ {
    pub pointer_: *mut G,
}
impl std___unique_ptr_data_G_ptr__std_default_delete_G___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut G) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut G) {
        let this =
            (this.as_ptr() as *mut std___unique_ptr_data_G_ptr__std_default_delete_G___true_);
        let mut deleter: std_default_delete_G_ = <std_default_delete_G_>::default();
        std_default_delete_G_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
}
impl std_unique_ptr_G__std_default_delete_G__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut G) {
        std___unique_ptr_data_G_ptr__std_default_delete_G___true_::constructor_2(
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
pub struct std_unique_ptr_G__std_default_delete_G__ {
    data_: std___unique_ptr_data_G_ptr__std_default_delete_G___true_,
}
impl std_unique_ptr_G__std_default_delete_G__ {}
impl Destructible for std_unique_ptr_G__std_default_delete_G__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut std_unique_ptr_G__std_default_delete_G__);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut G = (*this).data_.pointer_;
                std___unique_ptr_data_G_ptr__std_default_delete_G___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
pub unsafe fn make_unique_1(
    __return: *mut std_unique_ptr_G__std_default_delete_G__,
    args: RvalueRef<G>,
) {
    let args = (args.as_ptr() as *mut G);
    std_unique_ptr_G__std_default_delete_G__::constructor_3_1(
        __return,
        (Box::leak(Box::new((*args).clone())) as *mut G),
    );
    return;
}
impl std_shared_ptr_G_ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut G) {
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).block_).write(std_shared_ptr_G_::__new_block_40_struct_G(p, FalseType));
        std_shared_ptr_G_::__share_this_44_struct_G(LvalueRef::bind(this), p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_shared_ptr_G_ {
    pointer_: *mut G,
    block_: *mut std___control_block,
}
impl std_shared_ptr_G_ {
    unsafe fn __new_block_40_struct_G(
        mut p: *mut G,
        mut _a1: FalseType,
    ) -> *mut std___control_block {
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(((::std::mem::size_of::<G>()) > (0_usize)), "sizeof(U) > 0");;
        match ::libcc2rs::catch::<*mut std___control_block>(&["..."], || unsafe {
            return ::libcc2rs::Flow::Return(
                (base_ptr!(
                    {
                        let __p: *mut std___pointer_block_G_ =
                            Box::leak(Box::new(<std___pointer_block_G_>::zero_init()));
                        std___pointer_block_G_::constructor_1(__p, p);
                        __p
                    },
                    __base
                ) as *mut std___control_block),
            );
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Ok(::libcc2rs::Flow::Return(__value)) => return __value,
            Err(__caught) => {
                {
                    let __p = p;
                    if !__p.is_null() {
                        Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __share_43_struct_G_struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: *mut G,
        mut _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = (this.as_ptr() as *mut std_shared_ptr_G_);
    }
    unsafe fn __share_this_44_struct_G(this: LvalueRef<Self>, mut p: *mut G) {
        let this = (this.as_ptr() as *mut std_shared_ptr_G_);
        std_shared_ptr_G_::__share_43_struct_G_struct_std_integral_constant__Bool__false_(
            LvalueRef::bind(this),
            p,
            FalseType,
            0_i64,
        );
    }
}
impl Destructible for std_shared_ptr_G_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_shared_ptr_G_);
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
            if __type == ::std::any::TypeId::of::<std___control_block>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |_| pure_virtual_call(),
        dispose: |__this| pure_virtual_call(),
        deleter: |__this, __a0| unsafe {
            std___control_block::deleter(
                LvalueRef::bind((__this.as_ptr() as *mut std___control_block)),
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
impl Polymorphic for std___control_block {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___control_block) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut std___control_block);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___control_block {
    unsafe fn delete_virtual(__p: *mut std___control_block) {
        let __p = (__p as *mut std___control_block);
        let __f = (*__p).__vptr.get().__delete;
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
        let this = (this.as_ptr() as *mut std___control_block);
        let _a0 = (_a0.as_ptr() as *const std_type_info);
        return std::ptr::null_mut();
    }
    pub unsafe fn acquire(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            (*block).uses = (((*block).uses) + (1_i64));
        }
    }
    pub unsafe fn release(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            (*block).uses = (((*block).uses) - (1_i64));
            if (((*block).uses) == (0_i64)) {
                std___control_block::dispose_virtual(LvalueRef::bind(&raw mut (*block)));
                std___control_block::release_weak(block);
            }
        }
    }
    pub unsafe fn acquire_weak(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            (*block).weak_uses = (((*block).weak_uses) + (1_i64));
        }
    }
    pub unsafe fn release_weak(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            (*block).weak_uses = (((*block).weak_uses) - (1_i64));
            if (((*block).weak_uses) == (0_i64)) {
                {
                    let __p = block;
                    if !__p.is_null() {
                        let __p = (__p as *mut std___control_block);
                        let __f = (*__p).__vptr.get().__delete;
                        __f(__p);
                    }
                };
            }
        }
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___control_block>>) {
        let _a0 = (_a0.as_ptr() as *const std___control_block);
        (&raw mut (*this).__vptr).write(VPtr::new(&std___control_block::__VTABLE_0));
        (&raw mut (*this).uses).write((*_a0).uses);
        (&raw mut (*this).weak_uses).write((*_a0).weak_uses);
    }
}
impl Destructible for std___control_block {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___control_block);
        (&raw mut (*this).__vptr).write(VPtr::new(&std___control_block::__VTABLE_0));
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
pub struct std___pointer_block_G_ {
    pub __base: std___control_block,
    pointer_: *mut G,
}
impl std___pointer_block_G_ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_G_>(c"St15__pointer_blockI1GE"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, std___pointer_block_G_, __base)
                as *mut std___pointer_block_G_);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___pointer_block_G_>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___control_block>() {
                return (base_ptr!(__p, __base) as *mut std___control_block).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, std___pointer_block_G_, __base)
                as *mut std___pointer_block_G_);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        dispose: |__this| unsafe {
            std___pointer_block_G_::dispose(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *mut std___control_block),
                    std___pointer_block_G_,
                    __base
                ) as *mut std___pointer_block_G_),
            ))
        },
        deleter: |__this, __a0| unsafe {
            std___control_block::deleter(
                LvalueRef::bind((__this.as_ptr() as *mut std___control_block)),
                __a0,
            )
        },
    };
    pub unsafe fn dispose_virtual(this: LvalueRef<std___pointer_block_G_>) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *mut std___pointer_block_G_), __base)
                as *mut std___control_block),
        ))
    }
}
impl Upcast<std___control_block> for std___pointer_block_G_ {
    unsafe fn upcast(__p: *mut std___pointer_block_G_) -> *mut std___control_block {
        (base_ptr!(__p, __base) as *mut std___control_block)
    }
}
impl Downcast<std___pointer_block_G_> for std___control_block {
    unsafe fn downcast(__p: *mut std___control_block) -> *mut std___pointer_block_G_ {
        (derived_ptr!(__p, std___pointer_block_G_, __base) as *mut std___pointer_block_G_)
    }
}
impl Polymorphic for std___pointer_block_G_ {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___pointer_block_G_) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std___control_block);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___pointer_block_G_ {
    unsafe fn delete_virtual(__p: *mut std___pointer_block_G_) {
        let __p = (base_ptr!(__p, __base) as *mut std___control_block);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_G_ {
    pub unsafe fn constructor_1(this: *mut Self, mut p: *mut G) {
        std___control_block::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_G_::__VTABLE_0));
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn dispose(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___pointer_block_G_);
        {
            let __p = (*this).pointer_;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___pointer_block_G_>>) {
        let _a0 = (_a0.as_ptr() as *const std___pointer_block_G_);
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
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_G_::__VTABLE_0));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___pointer_block_G_>) {
        let _a0 = (_a0.as_ptr() as *mut std___pointer_block_G_);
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
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_G_::__VTABLE_0));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
}
impl std_shared_ptr_G_ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_logic_error {
    pub __base: std_exception,
    __what: Vec<libc::c_char>,
}
impl std_logic_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_logic_error>(c"St11logic_error"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, std_logic_error, __base) as *mut std_logic_error);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_logic_error>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return (base_ptr!(__p, __base) as *mut std_exception).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, std_logic_error, __base) as *mut std_logic_error);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        what: |__this| unsafe {
            std_logic_error::what(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *const std_exception),
                    std_logic_error,
                    __base
                ) as *const std_logic_error),
            ))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_logic_error>>) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *const std_logic_error), __base) as *const std_exception),
        ))
    }
}
impl Upcast<std_exception> for std_logic_error {
    unsafe fn upcast(__p: *mut std_logic_error) -> *mut std_exception {
        (base_ptr!(__p, __base) as *mut std_exception)
    }
}
impl Downcast<std_logic_error> for std_exception {
    unsafe fn downcast(__p: *mut std_exception) -> *mut std_logic_error {
        (derived_ptr!(__p, std_logic_error, __base) as *mut std_logic_error)
    }
}
impl Polymorphic for std_logic_error {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std_logic_error) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std_logic_error {
    unsafe fn delete_virtual(__p: *mut std_logic_error) {
        let __p = (base_ptr!(__p, __base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_logic_error {
    pub unsafe fn constructor_1(this: *mut Self, what: LvalueRef<Const<Vec<libc::c_char>>>) {
        let what = (what.as_ptr() as *const Vec<libc::c_char>);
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
        let this = (this.as_ptr() as *const std_logic_error);
        return ((*this).__what).as_ptr();
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std_logic_error>>) {
        let _a0 = (_a0.as_ptr() as *const std_logic_error);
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
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_logic_error>) {
        let _a0 = (_a0.as_ptr() as *mut std_logic_error);
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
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
            let __p = (derived_ptr!(__this, std_invalid_argument, __base.__base)
                as *mut std_invalid_argument);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_invalid_argument>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_logic_error>() {
                return (base_ptr!(__p, __base) as *mut std_logic_error).cast();
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return (base_ptr!(__p, __base.__base) as *mut std_exception).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, std_invalid_argument, __base.__base)
                as *mut std_invalid_argument);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        what: |__this| unsafe {
            std_logic_error::what(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *const std_exception),
                    std_logic_error,
                    __base
                ) as *const std_logic_error),
            ))
        },
    };
}
impl Upcast<std_logic_error> for std_invalid_argument {
    unsafe fn upcast(__p: *mut std_invalid_argument) -> *mut std_logic_error {
        (base_ptr!(__p, __base) as *mut std_logic_error)
    }
}
impl Downcast<std_invalid_argument> for std_logic_error {
    unsafe fn downcast(__p: *mut std_logic_error) -> *mut std_invalid_argument {
        (derived_ptr!(__p, std_invalid_argument, __base) as *mut std_invalid_argument)
    }
}
impl Upcast<std_exception> for std_invalid_argument {
    unsafe fn upcast(__p: *mut std_invalid_argument) -> *mut std_exception {
        (base_ptr!(__p, __base.__base) as *mut std_exception)
    }
}
impl Downcast<std_invalid_argument> for std_exception {
    unsafe fn downcast(__p: *mut std_exception) -> *mut std_invalid_argument {
        (derived_ptr!(__p, std_invalid_argument, __base.__base) as *mut std_invalid_argument)
    }
}
impl Polymorphic for std_invalid_argument {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std_invalid_argument) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std_invalid_argument {
    unsafe fn delete_virtual(__p: *mut std_invalid_argument) {
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_invalid_argument {
    pub unsafe fn constructor_1(this: *mut Self, what: LvalueRef<Const<Vec<libc::c_char>>>) {
        let what = (what.as_ptr() as *const Vec<libc::c_char>);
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
        let _a0 = (_a0.as_ptr() as *const std_invalid_argument);
        std_logic_error::constructor_4(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_invalid_argument::__VTABLE_0));
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_invalid_argument>) {
        let _a0 = (_a0.as_ptr() as *mut std_invalid_argument);
        std_logic_error::constructor_5(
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
                (derived_ptr!(__this, std_out_of_range, __base.__base) as *mut std_out_of_range);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_out_of_range>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_logic_error>() {
                return (base_ptr!(__p, __base) as *mut std_logic_error).cast();
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return (base_ptr!(__p, __base.__base) as *mut std_exception).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p =
                (derived_ptr!(__this, std_out_of_range, __base.__base) as *mut std_out_of_range);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        what: |__this| unsafe {
            std_logic_error::what(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *const std_exception),
                    std_logic_error,
                    __base
                ) as *const std_logic_error),
            ))
        },
    };
}
impl Upcast<std_logic_error> for std_out_of_range {
    unsafe fn upcast(__p: *mut std_out_of_range) -> *mut std_logic_error {
        (base_ptr!(__p, __base) as *mut std_logic_error)
    }
}
impl Downcast<std_out_of_range> for std_logic_error {
    unsafe fn downcast(__p: *mut std_logic_error) -> *mut std_out_of_range {
        (derived_ptr!(__p, std_out_of_range, __base) as *mut std_out_of_range)
    }
}
impl Upcast<std_exception> for std_out_of_range {
    unsafe fn upcast(__p: *mut std_out_of_range) -> *mut std_exception {
        (base_ptr!(__p, __base.__base) as *mut std_exception)
    }
}
impl Downcast<std_out_of_range> for std_exception {
    unsafe fn downcast(__p: *mut std_exception) -> *mut std_out_of_range {
        (derived_ptr!(__p, std_out_of_range, __base.__base) as *mut std_out_of_range)
    }
}
impl Polymorphic for std_out_of_range {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std_out_of_range) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std_out_of_range {
    unsafe fn delete_virtual(__p: *mut std_out_of_range) {
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_out_of_range {
    pub unsafe fn constructor_1(this: *mut Self, what: LvalueRef<Const<Vec<libc::c_char>>>) {
        let what = (what.as_ptr() as *const Vec<libc::c_char>);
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
        let _a0 = (_a0.as_ptr() as *const std_out_of_range);
        std_logic_error::constructor_4(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_out_of_range::__VTABLE_0));
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_out_of_range>) {
        let _a0 = (_a0.as_ptr() as *mut std_out_of_range);
        std_logic_error::constructor_5(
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_range_error {
    pub __base: std_runtime_error,
}
impl std_range_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_range_error>(c"St11range_error"),
        __cast: |__this, __type| unsafe {
            let __p =
                (derived_ptr!(__this, std_range_error, __base.__base) as *mut std_range_error);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_range_error>() {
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
                (derived_ptr!(__this, std_range_error, __base.__base) as *mut std_range_error);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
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
impl Upcast<std_runtime_error> for std_range_error {
    unsafe fn upcast(__p: *mut std_range_error) -> *mut std_runtime_error {
        (base_ptr!(__p, __base) as *mut std_runtime_error)
    }
}
impl Downcast<std_range_error> for std_runtime_error {
    unsafe fn downcast(__p: *mut std_runtime_error) -> *mut std_range_error {
        (derived_ptr!(__p, std_range_error, __base) as *mut std_range_error)
    }
}
impl Upcast<std_exception> for std_range_error {
    unsafe fn upcast(__p: *mut std_range_error) -> *mut std_exception {
        (base_ptr!(__p, __base.__base) as *mut std_exception)
    }
}
impl Downcast<std_range_error> for std_exception {
    unsafe fn downcast(__p: *mut std_exception) -> *mut std_range_error {
        (derived_ptr!(__p, std_range_error, __base.__base) as *mut std_range_error)
    }
}
impl Polymorphic for std_range_error {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std_range_error) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std_range_error {
    unsafe fn delete_virtual(__p: *mut std_range_error) {
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_range_error {
    pub unsafe fn constructor_1(this: *mut Self, what: LvalueRef<Const<Vec<libc::c_char>>>) {
        let what = (what.as_ptr() as *const Vec<libc::c_char>);
        std_runtime_error::constructor_1(&raw mut (*this).__base, LvalueRef::bind(what));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_range_error::__VTABLE_0));
    }
    pub unsafe fn constructor_2(this: *mut Self, mut what: *const libc::c_char) {
        std_runtime_error::constructor_2(&raw mut (*this).__base, what);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_range_error::__VTABLE_0));
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std_range_error>>) {
        let _a0 = (_a0.as_ptr() as *const std_range_error);
        std_runtime_error::constructor_4(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_range_error::__VTABLE_0));
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_range_error>) {
        let _a0 = (_a0.as_ptr() as *mut std_range_error);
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
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_range_error::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_overflow_error {
    pub __base: std_runtime_error,
}
impl std_overflow_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_overflow_error>(c"St14overflow_error"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, std_overflow_error, __base.__base)
                as *mut std_overflow_error);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_overflow_error>() {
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
            let __p = (derived_ptr!(__this, std_overflow_error, __base.__base)
                as *mut std_overflow_error);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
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
impl Upcast<std_runtime_error> for std_overflow_error {
    unsafe fn upcast(__p: *mut std_overflow_error) -> *mut std_runtime_error {
        (base_ptr!(__p, __base) as *mut std_runtime_error)
    }
}
impl Downcast<std_overflow_error> for std_runtime_error {
    unsafe fn downcast(__p: *mut std_runtime_error) -> *mut std_overflow_error {
        (derived_ptr!(__p, std_overflow_error, __base) as *mut std_overflow_error)
    }
}
impl Upcast<std_exception> for std_overflow_error {
    unsafe fn upcast(__p: *mut std_overflow_error) -> *mut std_exception {
        (base_ptr!(__p, __base.__base) as *mut std_exception)
    }
}
impl Downcast<std_overflow_error> for std_exception {
    unsafe fn downcast(__p: *mut std_exception) -> *mut std_overflow_error {
        (derived_ptr!(__p, std_overflow_error, __base.__base) as *mut std_overflow_error)
    }
}
impl Polymorphic for std_overflow_error {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std_overflow_error) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std_overflow_error {
    unsafe fn delete_virtual(__p: *mut std_overflow_error) {
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_overflow_error {
    pub unsafe fn constructor_1(this: *mut Self, what: LvalueRef<Const<Vec<libc::c_char>>>) {
        let what = (what.as_ptr() as *const Vec<libc::c_char>);
        std_runtime_error::constructor_1(&raw mut (*this).__base, LvalueRef::bind(what));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_overflow_error::__VTABLE_0));
    }
    pub unsafe fn constructor_2(this: *mut Self, mut what: *const libc::c_char) {
        std_runtime_error::constructor_2(&raw mut (*this).__base, what);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_overflow_error::__VTABLE_0));
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std_overflow_error>>) {
        let _a0 = (_a0.as_ptr() as *const std_overflow_error);
        std_runtime_error::constructor_4(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_overflow_error::__VTABLE_0));
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_overflow_error>) {
        let _a0 = (_a0.as_ptr() as *mut std_overflow_error);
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
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_overflow_error::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyDefaultConstructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct G {
    pub n: *const libc::c_char,
}
impl Destructible for G {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut G);
        libc::printf(c"~%s\n".as_ptr() as *const libc::c_char, ((*this).n));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
pub struct A {
    pub g: G,
}
impl A {
    pub unsafe fn constructor_1(this: *mut Self, mut n: *const libc::c_char, mut t: bool) {
        (&raw mut (*this).g).write(G { n: n });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).g));
            }
        });
        if t {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_logic_error =
                        Box::leak(Box::new(<std_logic_error>::zero_init()));
                    std_logic_error::constructor_2(__p, c"A".as_ptr());
                    __p
                },
                "std::logic_error",
                [
                    ("St11logic_error", |__p| Box::new(__p)),
                    ("St9exception", |__p| {
                        Box::new((base_ptr!(__p, __base) as *mut std_exception))
                    }),
                ],
            );
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Two {
    pub a: A,
    pub b: A,
}
impl Two {
    pub unsafe fn constructor_1(this: *mut Self, mut t: bool) {
        match ::libcc2rs::catch::<()>(&["St11logic_error"], || unsafe {
            A::constructor_1(&raw mut (*this).a, c"a".as_ptr(), false);
            let _unwind = ::libcc2rs::UnwindGuard::new({
                let this = this.clone();
                move || {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).a));
                }
            });
            A::constructor_1(&raw mut (*this).b, c"b".as_ptr(), t);
            let _unwind = ::libcc2rs::UnwindGuard::new({
                let this = this.clone();
                move || {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).b));
                }
            });
            libc::printf(c"two\n".as_ptr() as *const libc::c_char);
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                if let Some(__thrown) = __caught.get::<*mut std_logic_error>("St11logic_error") {
                    let e: *const std_logic_error = __thrown;
                    libc::printf(
                        c"ctor caught %s\n".as_ptr() as *const libc::c_char,
                        (std_logic_error::what_virtual(LvalueRef::bind(&raw const (*e)))),
                    );
                    ::libcc2rs::rethrow();
                } else {
                    unreachable!()
                }
            }
            _ => unreachable!(),
        }
    }
}
pub unsafe fn ftb_2(mut x: i32) -> i32 {
    match ::libcc2rs::catch::<i32>(&["i"], || unsafe {
        if (x != 0) {
            ::libcc2rs::throw_unsafe(
                (Box::leak(Box::new(x)) as *mut i32),
                "int",
                [("i", |__p| Box::new(__p))],
            );
        }
        return ::libcc2rs::Flow::Return(1);
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Ok(::libcc2rs::Flow::Return(__value)) => return __value,
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut i32>("i") {
                let mut e: i32 = (*__thrown);
                libc::printf(c"ftb %d\n".as_ptr() as *const libc::c_char, (e));
                return 2;
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    panic!("ub: non-void function does not return a value")
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct MyError {
    pub __base: std_runtime_error,
    pub code: i32,
}
impl MyError {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<MyError>(c"7MyError"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, MyError, __base.__base) as *mut MyError);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<MyError>() {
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
            let __p = (derived_ptr!(__this, MyError, __base.__base) as *mut MyError);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        what: |__this| unsafe {
            MyError::what(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *const std_exception),
                    MyError,
                    __base.__base
                ) as *const MyError),
            ))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<MyError>>) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *const MyError), __base.__base) as *const std_exception),
        ))
    }
}
impl Upcast<std_runtime_error> for MyError {
    unsafe fn upcast(__p: *mut MyError) -> *mut std_runtime_error {
        (base_ptr!(__p, __base) as *mut std_runtime_error)
    }
}
impl Downcast<MyError> for std_runtime_error {
    unsafe fn downcast(__p: *mut std_runtime_error) -> *mut MyError {
        (derived_ptr!(__p, MyError, __base) as *mut MyError)
    }
}
impl Upcast<std_exception> for MyError {
    unsafe fn upcast(__p: *mut MyError) -> *mut std_exception {
        (base_ptr!(__p, __base.__base) as *mut std_exception)
    }
}
impl Downcast<MyError> for std_exception {
    unsafe fn downcast(__p: *mut std_exception) -> *mut MyError {
        (derived_ptr!(__p, MyError, __base.__base) as *mut MyError)
    }
}
impl Polymorphic for MyError {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut MyError) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl MyError {
    unsafe fn delete_virtual(__p: *mut MyError) {
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl MyError {
    pub unsafe fn constructor_1(
        this: *mut Self,
        m: LvalueRef<Const<Vec<libc::c_char>>>,
        mut c: i32,
    ) {
        let m = (m.as_ptr() as *const Vec<libc::c_char>);
        std_runtime_error::constructor_1(&raw mut (*this).__base, LvalueRef::bind(m));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&MyError::__VTABLE_0));
        (&raw mut (*this).code).write(c);
    }
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const MyError);
        return c"mine".as_ptr();
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<MyError>>) {
        let _a0 = (_a0.as_ptr() as *const MyError);
        std_runtime_error::constructor_4(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&MyError::__VTABLE_0));
        (&raw mut (*this).code).write((*_a0).code);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<MyError>) {
        let _a0 = (_a0.as_ptr() as *mut MyError);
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
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&MyError::__VTABLE_0));
        (&raw mut (*this).code).write((*_a0).code);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyDefaultConstructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Unc {
    __empty: u8,
}
impl Destructible for Unc {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut Unc);
        libc::printf(
            c"uncaught %d\n".as_ptr() as *const libc::c_char,
            (libcc2rs::uncaught_exceptions()),
        );
    }
}
pub unsafe fn attempt_3(mut f: FnPtr<fn()>) {
    match ::libcc2rs::catch::<()>(&["St16invalid_argument", "St9exception"], || unsafe {
        f.call();
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) =
                __caught.get::<*mut std_invalid_argument>("St16invalid_argument")
            {
                let e: *const std_invalid_argument = __thrown;
                libc::printf(
                    c"ia %s\n".as_ptr() as *const libc::c_char,
                    (std_logic_error::what_virtual(LvalueRef::bind(&raw const (*e).__base))),
                );
            } else if let Some(__thrown) = __caught.get::<*mut std_exception>("St9exception") {
                let e: *const std_exception = __thrown;
                libc::printf(
                    c"ex %s\n".as_ptr() as *const libc::c_char,
                    (std_exception::what_virtual(LvalueRef::bind(&raw const (*e)))),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn attempt_4(mut f: FnPtr<fn()>) {
    match ::libcc2rs::catch::<()>(&["St16invalid_argument", "St9exception"], || unsafe {
        f.call();
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) =
                __caught.get::<*mut std_invalid_argument>("St16invalid_argument")
            {
                let e: *const std_invalid_argument = __thrown;
                libc::printf(
                    c"ia %s\n".as_ptr() as *const libc::c_char,
                    (std_logic_error::what_virtual(LvalueRef::bind(&raw const (*e).__base))),
                );
            } else if let Some(__thrown) = __caught.get::<*mut std_exception>("St9exception") {
                let e: *const std_exception = __thrown;
                libc::printf(
                    c"ex %s\n".as_ptr() as *const libc::c_char,
                    (std_exception::what_virtual(LvalueRef::bind(&raw const (*e)))),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn attempt_5(mut f: FnPtr<fn()>) {
    match ::libcc2rs::catch::<()>(&["St16invalid_argument", "St9exception"], || unsafe {
        f.call();
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) =
                __caught.get::<*mut std_invalid_argument>("St16invalid_argument")
            {
                let e: *const std_invalid_argument = __thrown;
                libc::printf(
                    c"ia %s\n".as_ptr() as *const libc::c_char,
                    (std_logic_error::what_virtual(LvalueRef::bind(&raw const (*e).__base))),
                );
            } else if let Some(__thrown) = __caught.get::<*mut std_exception>("St9exception") {
                let e: *const std_exception = __thrown;
                libc::printf(
                    c"ex %s\n".as_ptr() as *const libc::c_char,
                    (std_exception::what_virtual(LvalueRef::bind(&raw const (*e)))),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Throwing {
    __empty: u8,
}
impl Throwing {
    pub unsafe fn operator_assign_1(this: LvalueRef<Self>, mut _a0: i32) -> LvalueRef<Throwing> {
        let this = (this.as_ptr() as *mut Throwing);
        ::libcc2rs::throw_unsafe(
            {
                let __p: *mut std_out_of_range =
                    Box::leak(Box::new(<std_out_of_range>::zero_init()));
                std_out_of_range::constructor_2(__p, c"assign".as_ptr());
                __p
            },
            "std::out_of_range",
            [
                ("St12out_of_range", |__p| Box::new(__p)),
                ("St11logic_error", |__p| {
                    Box::new((base_ptr!(__p, __base) as *mut std_logic_error))
                }),
                ("St9exception", |__p| {
                    Box::new((base_ptr!(__p, __base.__base) as *mut std_exception))
                }),
            ],
        );
        panic!("ub: non-void function does not return a value")
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    match ::libcc2rs::catch::<()>(&["St9exception"], || unsafe {
        object!(t, Two::constructor_1(true));
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_exception>("St9exception") {
                let e: *mut std_exception = __thrown;
                libc::printf(
                    c"main caught %s\n".as_ptr() as *const libc::c_char,
                    (std_exception::what_virtual(LvalueRef::bind(&raw const (*e)))),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    {
        object!(t, Two::constructor_1(false));
    }
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (ftb_2(0)),
        (ftb_2(3)),
    );
    match ::libcc2rs::catch::<()>(&["St13runtime_error"], || unsafe {
        ::libcc2rs::throw_unsafe(
            {
                let __p: *mut MyError = Box::leak(Box::new(<MyError>::zero_init()));
                {
                    temporary!(__tmp_0: Vec<libc::c_char> = ZeroInitialization::zero_init());
                    MyError::constructor_1(
                        __p,
                        LvalueRef::bind(temporary!(
                            __tmp_0 = std::slice::from_raw_parts(
                                (c"m".as_ptr()),
                                (0..).take_while(|&i| *(c"m".as_ptr()).add(i) != 0).count() + 1
                            )
                            .to_vec()
                        )),
                        3,
                    )
                };
                __p
            },
            "MyError",
            [
                ("7MyError", |__p| Box::new(__p)),
                ("St13runtime_error", |__p| {
                    Box::new((base_ptr!(__p, __base) as *mut std_runtime_error))
                }),
                ("St9exception", |__p| {
                    Box::new((base_ptr!(__p, __base.__base) as *mut std_exception))
                }),
            ],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_runtime_error>("St13runtime_error") {
                let e: *mut std_runtime_error = __thrown;
                libc::printf(
                    c"%s %s\n".as_ptr() as *const libc::c_char,
                    (std_runtime_error::what_virtual(LvalueRef::bind(&raw const (*e)))),
                    (std_runtime_error::what(LvalueRef::bind(&raw const (*e)))),
                );
                let mut m: *mut MyError = {
                    let __p = (e);
                    if __p.is_null() {
                        std::ptr::null_mut()
                    } else {
                        let __p = (base_ptr!(__p, __base) as *mut std_exception);
                        let __f = (*__p).__vptr.get().__cast;
                        (__f(__p, ::std::any::TypeId::of::<MyError>()) as *mut MyError)
                    }
                };
                libc::printf(
                    c"%d\n".as_ptr() as *const libc::c_char,
                    (if !(m).is_null() { (*m).code } else { -1_i32 }),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["..."], || unsafe {
        let mut u: Unc = <Unc>::default();
        let _dtor_u = DestroyGuard::new(&raw mut u);
        ::libcc2rs::throw_unsafe(
            (Box::leak(Box::new(1)) as *mut i32),
            "int",
            [("i", |__p| Box::new(__p))],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            libc::printf(
                c"now %d\n".as_ptr() as *const libc::c_char,
                (libcc2rs::uncaught_exceptions()),
            );
        }
        _ => unreachable!(),
    };
    attempt_3(FnPtr::<fn()>::new(|| unsafe {
        ::libcc2rs::throw_unsafe(
            {
                let __p: *mut std_invalid_argument =
                    Box::leak(Box::new(<std_invalid_argument>::zero_init()));
                std_invalid_argument::constructor_2(__p, c"bad".as_ptr());
                __p
            },
            "std::invalid_argument",
            [
                ("St16invalid_argument", |__p| Box::new(__p)),
                ("St11logic_error", |__p| {
                    Box::new((base_ptr!(__p, __base) as *mut std_logic_error))
                }),
                ("St9exception", |__p| {
                    Box::new((base_ptr!(__p, __base.__base) as *mut std_exception))
                }),
            ],
        );
    }));
    attempt_4(FnPtr::<fn()>::new(|| unsafe {
        ::libcc2rs::throw_unsafe(
            {
                let __p: *mut std_overflow_error =
                    Box::leak(Box::new(<std_overflow_error>::zero_init()));
                std_overflow_error::constructor_2(__p, c"over".as_ptr());
                __p
            },
            "std::overflow_error",
            [
                ("St14overflow_error", |__p| Box::new(__p)),
                ("St13runtime_error", |__p| {
                    Box::new((base_ptr!(__p, __base) as *mut std_runtime_error))
                }),
                ("St9exception", |__p| {
                    Box::new((base_ptr!(__p, __base.__base) as *mut std_exception))
                }),
            ],
        );
    }));
    attempt_5(FnPtr::<fn()>::new(|| unsafe {
        let mut t: Throwing = <Throwing>::default();
        Throwing::operator_assign_1(LvalueRef::bind(&raw mut t), 3);
    }));
    let mut p: ExceptionPtr = ExceptionPtr::default();
    let _dtor_p = DestroyGuard::new(&raw mut p);
    {
        temporary!(__tmp_1: ExceptionPtr = ZeroInitialization::zero_init());
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            (((p) == (*temporary!(__tmp_1 = ExceptionPtr::default()))) as i32),
        )
    };
    match ::libcc2rs::catch::<()>(&["..."], || unsafe {
        ::libcc2rs::throw_unsafe(
            {
                let __p: *mut std_range_error = Box::leak(Box::new(<std_range_error>::zero_init()));
                std_range_error::constructor_2(__p, c"rng".as_ptr());
                __p
            },
            "std::range_error",
            [
                ("St11range_error", |__p| Box::new(__p)),
                ("St13runtime_error", |__p| {
                    Box::new((base_ptr!(__p, __base) as *mut std_runtime_error))
                }),
                ("St9exception", |__p| {
                    Box::new((base_ptr!(__p, __base.__base) as *mut std_exception))
                }),
            ],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            p = libcc2rs::current_exception();
        }
        _ => unreachable!(),
    };
    if !(p).is_null() {
        match ::libcc2rs::catch::<()>(&["St9exception"], || unsafe {
            libcc2rs::rethrow_exception((p.clone()));
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                if let Some(__thrown) = __caught.get::<*mut std_exception>("St9exception") {
                    let e: *mut std_exception = __thrown;
                    libc::printf(
                        c"again %s\n".as_ptr() as *const libc::c_char,
                        (std_exception::what_virtual(LvalueRef::bind(&raw const (*e)))),
                    );
                } else {
                    unreachable!()
                }
            }
            _ => unreachable!(),
        };
    }
    let mut q: ExceptionPtr = make_exception_ptr_6(5);
    let _dtor_q = DestroyGuard::new(&raw mut q);
    match ::libcc2rs::catch::<()>(&["i"], || unsafe {
        libcc2rs::rethrow_exception((q.clone()));
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut i32>("i") {
                let mut i: i32 = (*__thrown);
                libc::printf(c"int %d\n".as_ptr() as *const libc::c_char, (i));
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    object!(f, (std_function_void__int__), |f| {
        temporary!(__tmp_2: FnPtr<fn(i32 ,)> = ZeroInitialization::zero_init());
        std_function_void__int__::constructor_5_1(
            f,
            RvalueRef::bind(temporary!(
                __tmp_2 = FnPtr::<fn(i32)>::new(|mut x: i32| {
                    unsafe {
                        if ((x) > (1)) {
                            ::libcc2rs::throw_unsafe(
                                (Box::leak(Box::new(
                                    (x).format_into(&mut std::fmt::NumBuffer::new())
                                        .bytes()
                                        .map(|__b| __b as libc::c_char)
                                        .chain([0])
                                        .collect::<Vec<_>>(),
                                )) as *mut Vec<libc::c_char>),
                                "string",
                                [(
                                    "NSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE",
                                    |__p| Box::new(__p),
                                )],
                            );
                        }
                    }
                })
            )),
        )
    });
    match ::libcc2rs::catch::<()>(
        &["NSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE"],
        || unsafe {
            std_function_void__int__::operator_call(LvalueRef::bind(&raw const f), 1);
            std_function_void__int__::operator_call(LvalueRef::bind(&raw const f), 2);
            ::libcc2rs::Flow::Next
        },
    ) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut Vec<libc::c_char>>(
                "NSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE",
            ) {
                let s: *const Vec<libc::c_char> = __thrown;
                libc::printf(c"s=%s\n".as_ptr() as *const libc::c_char, ((*s).as_ptr()));
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["c"], || unsafe {
        object!(u, (std_unique_ptr_G__std_default_delete_G__), |u| {
            temporary!(__tmp_3: G = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_3 = G {
                        n: c"uniq".as_ptr(),
                    }
                );
                make_unique_1(u, RvalueRef::bind(&mut __tmp_3))
            })
        });
        object!(v, (CxxVector<G>), |v| Constructor::construct((v), ()));
        {
            temporary!(__tmp_4: G = ZeroInitialization::zero_init());
            CxxVector::push_back(
                (&mut v).bind_lvalue(),
                (temporary!(__tmp_4 = G { n: c"vec".as_ptr() })).bind_rvalue(),
            )
        };
        object!(
            s,
            std_shared_ptr_G_::constructor_3_1(
                (Box::leak(Box::new(G { n: c"sh".as_ptr() })) as *mut G)
            )
        );
        ::libcc2rs::throw_unsafe(
            (Box::leak(Box::new(('x' as libc::c_char))) as *mut libc::c_char),
            "char",
            [("c", |__p| Box::new(__p))],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut libc::c_char>("c") {
                let mut c: libc::c_char = (*__thrown);
                libc::printf(c"%c\n".as_ptr() as *const libc::c_char, (c as i32));
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    let mut s: Vec<libc::c_char> = std::slice::from_raw_parts(
        (c"abc".as_ptr()),
        (0..)
            .take_while(|&i| *(c"abc".as_ptr()).add(i) != 0)
            .count()
            + 1,
    )
    .to_vec();
    let _dtor_s = DestroyGuard::new(&raw mut s);
    let mut n: i32 = 0;
    match ::libcc2rs::catch::<()>(&["i"], || unsafe {
        let mut moved: Vec<libc::c_char> = std::mem::replace((&mut s), vec![0]);
        let _dtor_moved = DestroyGuard::new(&raw mut moved);
        n = 4;
        ::libcc2rs::throw_unsafe(
            (Box::leak(Box::new(n)) as *mut i32),
            "int",
            [("i", |__p| Box::new(__p))],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut i32>("i") {
                let mut e: i32 = (*__thrown);
                libc::printf(
                    c"%zu %d\n".as_ptr() as *const libc::c_char,
                    ((s).len() - 1),
                    ((e) + (n)),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    let mut lam: FnPtr<fn(i32) -> i32> = FnPtr::<fn(i32) -> i32>::new(|mut x: i32| -> i32 {
        unsafe {
            match ::libcc2rs::catch::<i32>(&["i"], || unsafe {
                if (x != 0) {
                    ::libcc2rs::throw_unsafe(
                        (Box::leak(Box::new(x)) as *mut i32),
                        "int",
                        [("i", |__p| Box::new(__p))],
                    );
                }
                return ::libcc2rs::Flow::Return(10);
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Ok(::libcc2rs::Flow::Return(__value)) => return __value,
                Err(__caught) => {
                    if let Some(__thrown) = __caught.get::<*mut i32>("i") {
                        let mut e: i32 = (*__thrown);
                        return e;
                    } else {
                        unreachable!()
                    }
                }
                _ => unreachable!(),
            };
            panic!("ub: non-void function does not return a value")
        }
    });
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (lam.call(0)),
        (lam.call(4)),
    );
    let mut __do_while = true;
    'loop_: while __do_while || (true) {
        __do_while = false;
        match ::libcc2rs::catch::<()>(&["..."], || unsafe {
            return ::libcc2rs::Flow::Break;
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Ok(::libcc2rs::Flow::Break) => break,
            Err(__caught) => {}
            _ => unreachable!(),
        };
    }
    object!(m, (Map<i32, (i32, i32)>), |m| {
        temporary!(__tmp_6: [ (i32, i32) ; 1] = ZeroInitialization::zero_init());
        temporary!(__tmp_5: CxxInitializerList<(i32, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_7: std_less_int_ = ZeroInitialization::zero_init());
        temporary!(__tmp_8: CxxAllocator<(i32, i32)> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_5 = CxxInitializerList::new(
                    (temporary!(__tmp_6 = [((1), (2)),]) as *const (i32, i32)),
                    1
                )
            );
            temporary!(__tmp_7 = <std_less_int_>::default());
            temporary!(__tmp_8 = CxxAllocator::zero_init());
            map_construct_7(
                m,
                ParameterObject::bind(&mut __tmp_5),
                LvalueRef::bind(&mut __tmp_7),
                LvalueRef::bind(&mut __tmp_8),
            )
        })
    });
    let mut total: i32 = 0;
    {
        let mut __begin1: BidirectionalIterator<(i32, i32)> = (m).begin();
        let mut __end1: BidirectionalIterator<(i32, i32)> = (m).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let __decomp_8: *mut (i32, i32) =
                &mut (*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut (i32, i32)));
            let k: *const i32 = &mut *(*__decomp_8).get_mut::<0>();
            let v: *mut i32 = &mut *(*__decomp_8).get_mut::<1>();
            match ::libcc2rs::catch::<()>(&["..."], || unsafe {
                total += (*k);
                if ((*k) == (1)) {
                    return ::libcc2rs::Flow::Continue;
                };
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Ok(::libcc2rs::Flow::Continue) => continue 'loop_,
                Err(__caught) => {}
                _ => unreachable!(),
            };
            total += 100;
        }
    }
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, (total));
    0
}
pub unsafe fn make_exception_ptr_6(mut object: i32) -> ExceptionPtr {
    match ::libcc2rs::catch::<()>(&["..."], || unsafe {
        ::libcc2rs::throw_unsafe(
            (Box::leak(Box::new(object)) as *mut i32),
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
                Box::new((base_ptr!(__p, __base) as *mut std_exception))
            }),
        ],
    );
}
pub unsafe fn map_construct_7(
    __return: *mut Map<i32, (i32, i32)>,
    list: ParameterObject<CxxInitializerList<(i32, i32)>>,
    _a1: LvalueRef<Const<std_less_int_>>,
    _a2: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
) {
    let list = (list.as_ptr() as *mut CxxInitializerList<(i32, i32)>);
    let _a1 = (_a1.as_ptr() as *const std_less_int_);
    let _a2 = (_a2.as_ptr() as *const CxxAllocator<(i32, i32)>);
    let mut map: Map<i32, (i32, i32)> = Map::new();
    let _dtor_map = DestroyGuard::new(&raw mut map);
    {
        let mut __begin0: *const (i32, i32) = (*list).begin();
        let mut __end0: *const (i32, i32) = (*list).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin0).bind_lvalue(),
            (&mut __end0).bind_lvalue_const(),
        ) {
            let value: *const (i32, i32) = &(*__begin0);
            {
                let mut __v: (BidirectionalIterator<(i32, i32)>, bool) =
                    ZeroInitialization::zero_init();
                map_insert_9(
                    &raw mut __v,
                    LvalueRef::bind(&mut map),
                    LvalueRef::bind(value),
                );
            };
        }
    }
    Constructor::construct((__return), ((&raw mut (map)).bind_rvalue(),));
    return;
}
pub unsafe fn map_insert_9(
    __return: *mut (BidirectionalIterator<(i32, i32)>, bool),
    self_: LvalueRef<Map<i32, (i32, i32)>>,
    value: LvalueRef<Const<(i32, i32)>>,
) {
    let self_ = (self_.as_ptr() as *mut Map<i32, (i32, i32)>);
    let value = (value.as_ptr() as *const (i32, i32));
    __return.write((*self_).emplace(map_emplace_constructed::<
        (i32, i32),
        CxxAllocator<(i32, i32)>,
        _,
        _,
    >((((*value).0), ((*value).1)))));
    return;
}
impl Constructor<(RvalueRef<Self>,)> for G {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args).clone());
    }
}
impl CopyAssignable for std_function_void__int__ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_function_void__int__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_function_void__int__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_function_void__int__::move_assign is never defined")
    }
}
impl CopyAssignable for std_shared_ptr_G_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_G_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_shared_ptr_G_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_G_::move_assign is never defined")
    }
}
impl MoveAssignable for std_unique_ptr_G__std_default_delete_G__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_G__std_default_delete_G__::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
