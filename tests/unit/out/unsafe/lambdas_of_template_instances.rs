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
    pub unsafe fn operator_ne(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_type_info);
        let other = (other.as_ptr() as *const std_type_info);
        return ((std_type_info::__compare(LvalueRef::bind(this), LvalueRef::bind(other))) != (0));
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
impl std_function_void____ {
    pub unsafe fn constructor_5_1(this: *mut Self, f: RvalueRef<FnPtr<fn()>>) {
        let f = (f.as_ptr() as *mut FnPtr<fn()>);
        (&raw mut (*this).callable_).write(
            std_function_void____::make_17_class__lambda_at_lambdas_of_template_instances_cpp_9_18_(
                RvalueRef::bind(f),
            ),
        );
    }
}
impl std_function_void____ {
    pub unsafe fn constructor_5_2(this: *mut Self, f: RvalueRef<FnPtr<fn()>>) {
        let f = (f.as_ptr() as *mut FnPtr<fn()>);
        (&raw mut (*this).callable_).write(std_function_void____::make_17_class__lambda_at_lambdas_of_template_instances_cpp_9_18__2 ( RvalueRef ::bind ( f ) , ) );
    }
}
impl std_function_void____ {
    pub unsafe fn constructor_5_3(this: *mut Self, f: RvalueRef<FnPtr<fn()>>) {
        let f = (f.as_ptr() as *mut FnPtr<fn()>);
        (&raw mut (*this).callable_).write(std_function_void____::make_17_class__lambda_at_lambdas_of_template_instances_cpp_9_18__3 ( RvalueRef ::bind ( f ) , ) );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_function_void____ {
    callable_: *mut std___cpp2rust_callable_base_void_,
}
impl std_function_void____ {
    pub unsafe fn constructor_4(this: *mut Self, other: RvalueRef<std_function_void____>) {
        let other = (other.as_ptr() as *mut std_function_void____);
        (&raw mut (*this).callable_).write((*other).callable_);
        (*other).callable_ = std::ptr::null_mut();
    }
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>) {
        let this = (this.as_ptr() as *const std_function_void____);
        if ((*this).callable_).is_null() {
            std::process::abort();
        }
        std___cpp2rust_callable_base_void_::call_virtual(LvalueRef::bind(
            &raw mut (*(*this).callable_),
        ));
        return;
    }
    unsafe fn make_17_class__lambda_at_lambdas_of_template_instances_cpp_9_18_(
        f: RvalueRef<FnPtr<fn()>>,
    ) -> *mut std___cpp2rust_callable_base_void_ {
        let f = (f.as_ptr() as *mut FnPtr<fn()>);
        {}
        return (base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_  = Box::leak(Box::new(<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_ >::zero_init()));
                std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_::constructor_2(__p, RvalueRef::bind(f )) ;
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_void_);
    }
    unsafe fn make_17_class__lambda_at_lambdas_of_template_instances_cpp_9_18__2(
        f: RvalueRef<FnPtr<fn()>>,
    ) -> *mut std___cpp2rust_callable_base_void_ {
        let f = (f.as_ptr() as *mut FnPtr<fn()>);
        {}
        return (base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2  = Box::leak(Box::new(<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2 >::zero_init()));
                std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2::constructor_2(__p, RvalueRef::bind(f )) ;
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_void_);
    }
    unsafe fn make_17_class__lambda_at_lambdas_of_template_instances_cpp_9_18__3(
        f: RvalueRef<FnPtr<fn()>>,
    ) -> *mut std___cpp2rust_callable_base_void_ {
        let f = (f.as_ptr() as *mut FnPtr<fn()>);
        {}
        return (base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3  = Box::leak(Box::new(<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3 >::zero_init()));
                std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3::constructor_2(__p, RvalueRef::bind(f )) ;
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_void_);
    }
}
impl Destructible for std_function_void____ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_function_void____);
        {
            let __p = (*this).callable_;
            if !__p.is_null() {
                let __p = (__p as *mut std___cpp2rust_callable_base_void_);
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
}
impl std_function_int____ {
    pub unsafe fn constructor_5_1(this: *mut Self, f: RvalueRef<FnPtr<fn() -> i32>>) {
        let f = (f.as_ptr() as *mut FnPtr<fn() -> i32>);
        (&raw mut (*this).callable_).write(
            std_function_int____::make_17_class__lambda_at_lambdas_of_template_instances_cpp_14_12_(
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
pub struct std_function_int____ {
    callable_: *mut std___cpp2rust_callable_base_int_,
}
impl std_function_int____ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const std_function_int____);
        if ((*this).callable_).is_null() {
            std::process::abort();
        }
        return std___cpp2rust_callable_base_int_::call_virtual(LvalueRef::bind(
            &raw mut (*(*this).callable_),
        ));
    }
    unsafe fn make_17_class__lambda_at_lambdas_of_template_instances_cpp_14_12_(
        f: RvalueRef<FnPtr<fn() -> i32>>,
    ) -> *mut std___cpp2rust_callable_base_int_ {
        let f = (f.as_ptr() as *mut FnPtr<fn() -> i32>);
        {}
        return (base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_  = Box::leak(Box::new(<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_ >::zero_init()));
                std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_::constructor_2(__p, RvalueRef::bind(f )) ;
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_int_);
    }
}
impl Destructible for std_function_int____ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_function_int____);
        {
            let __p = (*this).callable_;
            if !__p.is_null() {
                let __p = (__p as *mut std___cpp2rust_callable_base_int_);
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
}
impl std_function_double____ {
    pub unsafe fn constructor_5_1(this: *mut Self, f: RvalueRef<FnPtr<fn() -> f64>>) {
        let f = (f.as_ptr() as *mut FnPtr<fn() -> f64>);
        (&raw mut (*this).callable_).write(std_function_double____::make_17_class__lambda_at_lambdas_of_template_instances_cpp_14_12_ ( RvalueRef ::bind ( f ) , ) );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_function_double____ {
    callable_: *mut std___cpp2rust_callable_base_double_,
}
impl std_function_double____ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>) -> f64 {
        let this = (this.as_ptr() as *const std_function_double____);
        if ((*this).callable_).is_null() {
            std::process::abort();
        }
        return std___cpp2rust_callable_base_double_::call_virtual(LvalueRef::bind(
            &raw mut (*(*this).callable_),
        ));
    }
    unsafe fn make_17_class__lambda_at_lambdas_of_template_instances_cpp_14_12_(
        f: RvalueRef<FnPtr<fn() -> f64>>,
    ) -> *mut std___cpp2rust_callable_base_double_ {
        let f = (f.as_ptr() as *mut FnPtr<fn() -> f64>);
        {}
        return (base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_  = Box::leak(Box::new(<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_ >::zero_init()));
                std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_::constructor_2(__p, RvalueRef::bind(f )) ;
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_double_);
    }
}
impl Destructible for std_function_double____ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_function_double____);
        {
            let __p = (*this).callable_;
            if !__p.is_null() {
                let __p = (__p as *mut std___cpp2rust_callable_base_double_);
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
}
impl std_function_int__int__ {
    pub unsafe fn constructor_5_1(this: *mut Self, f: RvalueRef<FnPtr<fn(i32) -> i32>>) {
        let f = (f.as_ptr() as *mut FnPtr<fn(i32) -> i32>);
        (&raw mut (*this).callable_).write(std_function_int__int__::make_17_class__lambda_at_lambdas_of_template_instances_cpp_18_10_ ( RvalueRef ::bind ( f ) , ) );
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
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut args: i32) -> i32 {
        let this = (this.as_ptr() as *const std_function_int__int__);
        if ((*this).callable_).is_null() {
            std::process::abort();
        }
        return std___cpp2rust_callable_base_int__int_::call_virtual(
            LvalueRef::bind(&raw mut (*(*this).callable_)),
            args,
        );
    }
    unsafe fn make_17_class__lambda_at_lambdas_of_template_instances_cpp_18_10_(
        f: RvalueRef<FnPtr<fn(i32) -> i32>>,
    ) -> *mut std___cpp2rust_callable_base_int__int_ {
        let f = (f.as_ptr() as *mut FnPtr<fn(i32) -> i32>);
        {}
        return (base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_  = Box::leak(Box::new(<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_ >::zero_init()));
                std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_::constructor_2(__p, RvalueRef::bind(f )) ;
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_int__int_);
    }
}
impl Destructible for std_function_int__int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_function_int__int__);
        {
            let __p = (*this).callable_;
            if !__p.is_null() {
                let __p = (__p as *mut std___cpp2rust_callable_base_int__int_);
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
}
impl std_function_double__double__ {
    pub unsafe fn constructor_5_1(this: *mut Self, f: RvalueRef<FnPtr<fn(f64) -> f64>>) {
        let f = (f.as_ptr() as *mut FnPtr<fn(f64) -> f64>);
        (&raw mut (*this).callable_).write(std_function_double__double__::make_17_class__lambda_at_lambdas_of_template_instances_cpp_18_10_ ( RvalueRef ::bind ( f ) , ) );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_function_double__double__ {
    callable_: *mut std___cpp2rust_callable_base_double__double_,
}
impl std_function_double__double__ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut args: f64) -> f64 {
        let this = (this.as_ptr() as *const std_function_double__double__);
        if ((*this).callable_).is_null() {
            std::process::abort();
        }
        return std___cpp2rust_callable_base_double__double_::call_virtual(
            LvalueRef::bind(&raw mut (*(*this).callable_)),
            args,
        );
    }
    unsafe fn make_17_class__lambda_at_lambdas_of_template_instances_cpp_18_10_(
        f: RvalueRef<FnPtr<fn(f64) -> f64>>,
    ) -> *mut std___cpp2rust_callable_base_double__double_ {
        let f = (f.as_ptr() as *mut FnPtr<fn(f64) -> f64>);
        {}
        return (base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_  = Box::leak(Box::new(<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_ >::zero_init()));
                std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_::constructor_2(__p, RvalueRef::bind(f )) ;
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_double__double_);
    }
}
impl Destructible for std_function_double__double__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_function_double__double__);
        {
            let __p = (*this).callable_;
            if !__p.is_null() {
                let __p = (__p as *mut std___cpp2rust_callable_base_double__double_);
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std___cpp2rust_callable_base_void_ {
    pub __vptr: VPtr<std___cpp2rust_callable_base_void__VTable>,
}
pub struct std___cpp2rust_callable_base_void__VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std___cpp2rust_callable_base_void_, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std___cpp2rust_callable_base_void_),
    pub __destroy: unsafe fn(*mut std___cpp2rust_callable_base_void_),
    pub call: unsafe fn(LvalueRef<std___cpp2rust_callable_base_void_>),
    pub clone: unsafe fn(
        LvalueRef<Const<std___cpp2rust_callable_base_void_>>,
    ) -> *mut std___cpp2rust_callable_base_void_,
    pub type_: unsafe fn(
        LvalueRef<Const<std___cpp2rust_callable_base_void_>>,
    ) -> LvalueRef<Const<std_type_info>>,
}
impl std___cpp2rust_callable_base_void_ {
    const __VTABLE_0: std___cpp2rust_callable_base_void__VTable =
        std___cpp2rust_callable_base_void__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_base_void_>(
                c"St24__cpp2rust_callable_baseIvJEE",
            ),
            __cast: |__this, __type| unsafe {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_void_>() {
                    return __p.cast();
                }
                ::core::ptr::null_mut()
            },
            __delete: |_| pure_virtual_call(),
            __destroy: |_| pure_virtual_call(),
            call: |__this| pure_virtual_call(),
            clone: |__this| pure_virtual_call(),
            type_: |__this| pure_virtual_call(),
        };
    pub unsafe fn call_virtual(this: LvalueRef<std___cpp2rust_callable_base_void_>) {
        let __f = (*(this.as_ptr() as *mut std___cpp2rust_callable_base_void_))
            .__vptr
            .get()
            .call;
        __f(this)
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_void_>>,
    ) -> *mut std___cpp2rust_callable_base_void_ {
        let __f = (*(this.as_ptr() as *const std___cpp2rust_callable_base_void_))
            .__vptr
            .get()
            .clone;
        __f(this)
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_void_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        let __f = (*(this.as_ptr() as *const std___cpp2rust_callable_base_void_))
            .__vptr
            .get()
            .type_;
        __f(this)
    }
}
impl Polymorphic for std___cpp2rust_callable_base_void_ {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___cpp2rust_callable_base_void_) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut std___cpp2rust_callable_base_void_);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___cpp2rust_callable_base_void_ {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_callable_base_void_) {
        let __p = (__p as *mut std___cpp2rust_callable_base_void_);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_void_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_base_void_>) {
        let __p = (this.as_ptr() as *mut std___cpp2rust_callable_base_void_);
        let __p = (__p as *mut std___cpp2rust_callable_base_void_);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_void_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_callable_base_void_>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std___cpp2rust_callable_base_void_);
        (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_callable_base_void_::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_callable_base_void_::__VTABLE_0));
    }
}
impl Destructible for std___cpp2rust_callable_base_void_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___cpp2rust_callable_base_void_);
        (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_callable_base_void_::__VTABLE_0));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std___cpp2rust_callable_base_int_ {
    pub __vptr: VPtr<std___cpp2rust_callable_base_int__VTable>,
}
pub struct std___cpp2rust_callable_base_int__VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std___cpp2rust_callable_base_int_, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std___cpp2rust_callable_base_int_),
    pub __destroy: unsafe fn(*mut std___cpp2rust_callable_base_int_),
    pub call: unsafe fn(LvalueRef<std___cpp2rust_callable_base_int_>) -> i32,
    pub clone: unsafe fn(
        LvalueRef<Const<std___cpp2rust_callable_base_int_>>,
    ) -> *mut std___cpp2rust_callable_base_int_,
    pub type_: unsafe fn(
        LvalueRef<Const<std___cpp2rust_callable_base_int_>>,
    ) -> LvalueRef<Const<std_type_info>>,
}
impl std___cpp2rust_callable_base_int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__VTable =
        std___cpp2rust_callable_base_int__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_base_int_>(
                c"St24__cpp2rust_callable_baseIiJEE",
            ),
            __cast: |__this, __type| unsafe {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_int_>() {
                    return __p.cast();
                }
                ::core::ptr::null_mut()
            },
            __delete: |_| pure_virtual_call(),
            __destroy: |_| pure_virtual_call(),
            call: |__this| pure_virtual_call(),
            clone: |__this| pure_virtual_call(),
            type_: |__this| pure_virtual_call(),
        };
    pub unsafe fn call_virtual(this: LvalueRef<std___cpp2rust_callable_base_int_>) -> i32 {
        let __f = (*(this.as_ptr() as *mut std___cpp2rust_callable_base_int_))
            .__vptr
            .get()
            .call;
        __f(this)
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_int_>>,
    ) -> *mut std___cpp2rust_callable_base_int_ {
        let __f = (*(this.as_ptr() as *const std___cpp2rust_callable_base_int_))
            .__vptr
            .get()
            .clone;
        __f(this)
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_int_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        let __f = (*(this.as_ptr() as *const std___cpp2rust_callable_base_int_))
            .__vptr
            .get()
            .type_;
        __f(this)
    }
}
impl Polymorphic for std___cpp2rust_callable_base_int_ {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___cpp2rust_callable_base_int_) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut std___cpp2rust_callable_base_int_);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___cpp2rust_callable_base_int_ {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_callable_base_int_) {
        let __p = (__p as *mut std___cpp2rust_callable_base_int_);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_int_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_base_int_>) {
        let __p = (this.as_ptr() as *mut std___cpp2rust_callable_base_int_);
        let __p = (__p as *mut std___cpp2rust_callable_base_int_);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_int_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_callable_base_int_>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std___cpp2rust_callable_base_int_);
        (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_callable_base_int_::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_callable_base_int_::__VTABLE_0));
    }
}
impl Destructible for std___cpp2rust_callable_base_int_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___cpp2rust_callable_base_int_);
        (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_callable_base_int_::__VTABLE_0));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std___cpp2rust_callable_base_double_ {
    pub __vptr: VPtr<std___cpp2rust_callable_base_double__VTable>,
}
pub struct std___cpp2rust_callable_base_double__VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std___cpp2rust_callable_base_double_, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std___cpp2rust_callable_base_double_),
    pub __destroy: unsafe fn(*mut std___cpp2rust_callable_base_double_),
    pub call: unsafe fn(LvalueRef<std___cpp2rust_callable_base_double_>) -> f64,
    pub clone: unsafe fn(
        LvalueRef<Const<std___cpp2rust_callable_base_double_>>,
    ) -> *mut std___cpp2rust_callable_base_double_,
    pub type_: unsafe fn(
        LvalueRef<Const<std___cpp2rust_callable_base_double_>>,
    ) -> LvalueRef<Const<std_type_info>>,
}
impl std___cpp2rust_callable_base_double_ {
    const __VTABLE_0: std___cpp2rust_callable_base_double__VTable =
        std___cpp2rust_callable_base_double__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_base_double_>(
                c"St24__cpp2rust_callable_baseIdJEE",
            ),
            __cast: |__this, __type| unsafe {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_double_>() {
                    return __p.cast();
                }
                ::core::ptr::null_mut()
            },
            __delete: |_| pure_virtual_call(),
            __destroy: |_| pure_virtual_call(),
            call: |__this| pure_virtual_call(),
            clone: |__this| pure_virtual_call(),
            type_: |__this| pure_virtual_call(),
        };
    pub unsafe fn call_virtual(this: LvalueRef<std___cpp2rust_callable_base_double_>) -> f64 {
        let __f = (*(this.as_ptr() as *mut std___cpp2rust_callable_base_double_))
            .__vptr
            .get()
            .call;
        __f(this)
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_double_>>,
    ) -> *mut std___cpp2rust_callable_base_double_ {
        let __f = (*(this.as_ptr() as *const std___cpp2rust_callable_base_double_))
            .__vptr
            .get()
            .clone;
        __f(this)
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_double_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        let __f = (*(this.as_ptr() as *const std___cpp2rust_callable_base_double_))
            .__vptr
            .get()
            .type_;
        __f(this)
    }
}
impl Polymorphic for std___cpp2rust_callable_base_double_ {
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut std___cpp2rust_callable_base_double_,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut std___cpp2rust_callable_base_double_);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___cpp2rust_callable_base_double_ {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_callable_base_double_) {
        let __p = (__p as *mut std___cpp2rust_callable_base_double_);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_double_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_base_double_>) {
        let __p = (this.as_ptr() as *mut std___cpp2rust_callable_base_double_);
        let __p = (__p as *mut std___cpp2rust_callable_base_double_);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_double_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_callable_base_double_>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std___cpp2rust_callable_base_double_);
        (&raw mut (*this).__vptr)
            .write(VPtr::new(&std___cpp2rust_callable_base_double_::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr)
            .write(VPtr::new(&std___cpp2rust_callable_base_double_::__VTABLE_0));
    }
}
impl Destructible for std___cpp2rust_callable_base_double_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___cpp2rust_callable_base_double_);
        (&raw mut (*this).__vptr)
            .write(VPtr::new(&std___cpp2rust_callable_base_double_::__VTABLE_0));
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
                if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_int__int_>() {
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
impl Polymorphic for std___cpp2rust_callable_base_int__int_ {
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut std___cpp2rust_callable_base_int__int_,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut std___cpp2rust_callable_base_int__int_);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___cpp2rust_callable_base_int__int_ {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_callable_base_int__int_) {
        let __p = (__p as *mut std___cpp2rust_callable_base_int__int_);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_int__int_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_base_int__int_>) {
        let __p = (this.as_ptr() as *mut std___cpp2rust_callable_base_int__int_);
        let __p = (__p as *mut std___cpp2rust_callable_base_int__int_);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_int__int_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_callable_base_int__int_>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std___cpp2rust_callable_base_int__int_);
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
        let this = (this.as_ptr() as *mut std___cpp2rust_callable_base_int__int_);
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
pub struct std___cpp2rust_callable_base_double__double_ {
    pub __vptr: VPtr<std___cpp2rust_callable_base_double__double__VTable>,
}
pub struct std___cpp2rust_callable_base_double__double__VTable {
    pub __type: TypeInfo,
    pub __cast:
        unsafe fn(*mut std___cpp2rust_callable_base_double__double_, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std___cpp2rust_callable_base_double__double_),
    pub __destroy: unsafe fn(*mut std___cpp2rust_callable_base_double__double_),
    pub call: unsafe fn(LvalueRef<std___cpp2rust_callable_base_double__double_>, f64) -> f64,
    pub clone: unsafe fn(
        LvalueRef<Const<std___cpp2rust_callable_base_double__double_>>,
    ) -> *mut std___cpp2rust_callable_base_double__double_,
    pub type_: unsafe fn(
        LvalueRef<Const<std___cpp2rust_callable_base_double__double_>>,
    ) -> LvalueRef<Const<std_type_info>>,
}
impl std___cpp2rust_callable_base_double__double_ {
    const __VTABLE_0: std___cpp2rust_callable_base_double__double__VTable =
        std___cpp2rust_callable_base_double__double__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_base_double__double_>(
                c"St24__cpp2rust_callable_baseIdJdEE",
            ),
            __cast: |__this, __type| unsafe {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                if __type
                    == ::std::any::TypeId::of::<std___cpp2rust_callable_base_double__double_>()
                {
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
        this: LvalueRef<std___cpp2rust_callable_base_double__double_>,
        __a0: f64,
    ) -> f64 {
        let __f = (*(this.as_ptr() as *mut std___cpp2rust_callable_base_double__double_))
            .__vptr
            .get()
            .call;
        __f(this, __a0)
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_double__double_>>,
    ) -> *mut std___cpp2rust_callable_base_double__double_ {
        let __f = (*(this.as_ptr() as *const std___cpp2rust_callable_base_double__double_))
            .__vptr
            .get()
            .clone;
        __f(this)
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_double__double_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        let __f = (*(this.as_ptr() as *const std___cpp2rust_callable_base_double__double_))
            .__vptr
            .get()
            .type_;
        __f(this)
    }
}
impl Polymorphic for std___cpp2rust_callable_base_double__double_ {
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut std___cpp2rust_callable_base_double__double_,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut std___cpp2rust_callable_base_double__double_);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___cpp2rust_callable_base_double__double_ {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_callable_base_double__double_) {
        let __p = (__p as *mut std___cpp2rust_callable_base_double__double_);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_double__double_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_base_double__double_>) {
        let __p = (this.as_ptr() as *mut std___cpp2rust_callable_base_double__double_);
        let __p = (__p as *mut std___cpp2rust_callable_base_double__double_);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_double__double_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_callable_base_double__double_>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std___cpp2rust_callable_base_double__double_);
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_double__double_::__VTABLE_0,
        ));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_double__double_::__VTABLE_0,
        ));
    }
}
impl Destructible for std___cpp2rust_callable_base_double__double_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___cpp2rust_callable_base_double__double_);
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_double__double_::__VTABLE_0,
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
#[derive(CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_ {
    pub __base: std___cpp2rust_callable_base_void_,
    f_: FnPtr<fn()>,
}
impl std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_ {
    const __VTABLE_0: std___cpp2rust_callable_base_void__VTable =
        std___cpp2rust_callable_base_void__VTable {
            __type: TypeInfo::of::<
                std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_,
            >(c"St19__cpp2rust_callableIZ3addIiEvT_EUlvE_vJEE"),
            __cast: |__this, __type| unsafe {
                let __p = (derived_ptr!(__this, std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_, __base) as *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_ );
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_>() { return __p.cast(); }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_void_>() {
                    return (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_void_)
                        .cast();
                }
                ::core::ptr::null_mut()
            },
            __delete: |__this| unsafe {
                let __p = (derived_ptr!(__this, std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_, __base) as *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_ );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p));
            },
            __destroy: |__this| unsafe {
                let __p = (derived_ptr!(__this, std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_, __base) as *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_ );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            call: |__this| unsafe {
                std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_::call(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *mut std___cpp2rust_callable_base_void_ ), std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_, __base) as *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_ )), )
            },
            clone: |__this| unsafe {
                std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_::clone(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *const std___cpp2rust_callable_base_void_ ), std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_, __base) as *const std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_ )), )
            },
            type_: |__this| unsafe {
                std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_::type_(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *const std___cpp2rust_callable_base_void_ ), std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_, __base) as *const std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_ )), )
            },
        };
    pub unsafe fn call_virtual(
        this: LvalueRef<
            std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_,
        >,
    ) {
        std___cpp2rust_callable_base_void_::call_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_ ), __base) as *mut std___cpp2rust_callable_base_void_ )), )
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<
            Const<
                std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_,
            >,
        >,
    ) -> *mut std___cpp2rust_callable_base_void_ {
        std___cpp2rust_callable_base_void_::clone_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *const std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_ ), __base) as *const std___cpp2rust_callable_base_void_ )), )
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<
            Const<
                std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_,
            >,
        >,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_void_::type__virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *const std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_ ), __base) as *const std___cpp2rust_callable_base_void_ )), )
    }
}
impl Upcast<std___cpp2rust_callable_base_void_>
    for std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_,
    ) -> *mut std___cpp2rust_callable_base_void_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_void_)
    }
}
impl Downcast<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_>
    for std___cpp2rust_callable_base_void_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_callable_base_void_,
    ) -> *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_
    {
        (derived_ptr!(__p, std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_, __base) as *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_ )
    }
}
impl Polymorphic
    for std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_
{
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_void_);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_ {
    unsafe fn delete_virtual(
        __p: *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_,
    ) {
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_void_);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_ {
    unsafe fn destroy_virtual(
        this: LvalueRef<
            std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_,
        >,
    ) {
        let __p = (this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_ );
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_void_);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_ {
    pub unsafe fn constructor_1(this: *mut Self, f: LvalueRef<Const<FnPtr<fn()>>>) {
        let f = (f.as_ptr() as *const FnPtr<fn()>);
        std___cpp2rust_callable_base_void_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_::__VTABLE_0));
        (&raw mut (*this).f_).write((*f).copy_from());
    }
    pub unsafe fn constructor_2(this: *mut Self, f: RvalueRef<FnPtr<fn()>>) {
        let f = (f.as_ptr() as *mut FnPtr<fn()>);
        std___cpp2rust_callable_base_void_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_::__VTABLE_0));
        (&raw mut (*this).f_).write((*f).move_from());
    }
    pub unsafe fn call(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_ );
        {
            (*this).f_.call();
            return;
        }
    }
    pub unsafe fn clone(this: LvalueRef<Const<Self>>) -> *mut std___cpp2rust_callable_base_void_ {
        let this = (this.as_ptr() as *const std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_ );
        return (base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_  = Box::leak(Box::new(<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_ >::zero_init()));
                std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_::constructor_1(__p, LvalueRef::bind(& ( * this ) . f_ )) ;
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_void_);
    }
    pub unsafe fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = (this.as_ptr() as *const std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_ );
        return LvalueRef::bind(
            ((type_info_of_0(c"Z3addIiEvT_EUlvE_".as_ptr())).as_ptr() as *const std_type_info),
        );
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<
            Const<
                std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_,
            >,
        >,
    ) {
        let _a0 = (_a0.as_ptr() as *const std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_ );
        std___cpp2rust_callable_base_void_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_::__VTABLE_0));
        (&raw mut (*this).f_).write((*_a0).f_.copy_from());
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<
            std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_,
        >,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_ );
        std___cpp2rust_callable_base_void_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_::__VTABLE_0));
        (&raw mut (*this).f_).write((*_a0).f_.move_from());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2 {
    pub __base: std___cpp2rust_callable_base_void_,
    f_: FnPtr<fn()>,
}
impl std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2 {
    const __VTABLE_0: std___cpp2rust_callable_base_void__VTable =
        std___cpp2rust_callable_base_void__VTable {
            __type: TypeInfo::of::<
                std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2,
            >(c"St19__cpp2rust_callableIZ3addIPKcEvT_EUlvE_vJEE"),
            __cast: |__this, __type| unsafe {
                let __p = (derived_ptr!(__this, std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2, __base) as *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2 );
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2>() { return __p.cast(); }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_void_>() {
                    return (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_void_)
                        .cast();
                }
                ::core::ptr::null_mut()
            },
            __delete: |__this| unsafe {
                let __p = (derived_ptr!(__this, std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2, __base) as *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2 );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p));
            },
            __destroy: |__this| unsafe {
                let __p = (derived_ptr!(__this, std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2, __base) as *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2 );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            call: |__this| unsafe {
                std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2::call(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *mut std___cpp2rust_callable_base_void_ ), std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2, __base) as *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2 )), )
            },
            clone: |__this| unsafe {
                std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2::clone(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *const std___cpp2rust_callable_base_void_ ), std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2, __base) as *const std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2 )), )
            },
            type_: |__this| unsafe {
                std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2::type_(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *const std___cpp2rust_callable_base_void_ ), std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2, __base) as *const std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2 )), )
            },
        };
    pub unsafe fn call_virtual(
        this: LvalueRef<
            std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2,
        >,
    ) {
        std___cpp2rust_callable_base_void_::call_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2 ), __base) as *mut std___cpp2rust_callable_base_void_ )), )
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<
            Const<
                std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2,
            >,
        >,
    ) -> *mut std___cpp2rust_callable_base_void_ {
        std___cpp2rust_callable_base_void_::clone_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *const std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2 ), __base) as *const std___cpp2rust_callable_base_void_ )), )
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<
            Const<
                std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2,
            >,
        >,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_void_::type__virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *const std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2 ), __base) as *const std___cpp2rust_callable_base_void_ )), )
    }
}
impl Upcast<std___cpp2rust_callable_base_void_>
    for std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2,
    ) -> *mut std___cpp2rust_callable_base_void_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_void_)
    }
}
impl Downcast<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2>
    for std___cpp2rust_callable_base_void_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_callable_base_void_,
    ) -> *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2
    {
        (derived_ptr!(__p, std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2, __base) as *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2 )
    }
}
impl Polymorphic
    for std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2
{
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_void_);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2 {
    unsafe fn delete_virtual(
        __p: *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2,
    ) {
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_void_);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2 {
    unsafe fn destroy_virtual(
        this: LvalueRef<
            std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2,
        >,
    ) {
        let __p = (this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2 );
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_void_);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2 {
    pub unsafe fn constructor_1(this: *mut Self, f: LvalueRef<Const<FnPtr<fn()>>>) {
        let f = (f.as_ptr() as *const FnPtr<fn()>);
        std___cpp2rust_callable_base_void_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2::__VTABLE_0));
        (&raw mut (*this).f_).write((*f).copy_from());
    }
    pub unsafe fn constructor_2(this: *mut Self, f: RvalueRef<FnPtr<fn()>>) {
        let f = (f.as_ptr() as *mut FnPtr<fn()>);
        std___cpp2rust_callable_base_void_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2::__VTABLE_0));
        (&raw mut (*this).f_).write((*f).move_from());
    }
    pub unsafe fn call(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2 );
        {
            (*this).f_.call();
            return;
        }
    }
    pub unsafe fn clone(this: LvalueRef<Const<Self>>) -> *mut std___cpp2rust_callable_base_void_ {
        let this = (this.as_ptr() as *const std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2 );
        return (base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2  = Box::leak(Box::new(<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2 >::zero_init()));
                std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2::constructor_1(__p, LvalueRef::bind(& ( * this ) . f_ )) ;
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_void_);
    }
    pub unsafe fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = (this.as_ptr() as *const std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2 );
        return LvalueRef::bind(
            ((type_info_of_0(c"Z3addIPKcEvT_EUlvE_".as_ptr())).as_ptr() as *const std_type_info),
        );
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<
            Const<
                std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2,
            >,
        >,
    ) {
        let _a0 = (_a0.as_ptr() as *const std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2 );
        std___cpp2rust_callable_base_void_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2::__VTABLE_0));
        (&raw mut (*this).f_).write((*_a0).f_.copy_from());
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<
            std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2,
        >,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2 );
        std___cpp2rust_callable_base_void_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2::__VTABLE_0));
        (&raw mut (*this).f_).write((*_a0).f_.move_from());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3 {
    pub __base: std___cpp2rust_callable_base_void_,
    f_: FnPtr<fn()>,
}
impl std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3 {
    const __VTABLE_0: std___cpp2rust_callable_base_void__VTable =
        std___cpp2rust_callable_base_void__VTable {
            __type: TypeInfo::of::<
                std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3,
            >(c"St19__cpp2rust_callableIZ3addIdEvT_EUlvE_vJEE"),
            __cast: |__this, __type| unsafe {
                let __p = (derived_ptr!(__this, std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3, __base) as *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3 );
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3>() { return __p.cast(); }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_void_>() {
                    return (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_void_)
                        .cast();
                }
                ::core::ptr::null_mut()
            },
            __delete: |__this| unsafe {
                let __p = (derived_ptr!(__this, std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3, __base) as *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3 );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p));
            },
            __destroy: |__this| unsafe {
                let __p = (derived_ptr!(__this, std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3, __base) as *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3 );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            call: |__this| unsafe {
                std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3::call(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *mut std___cpp2rust_callable_base_void_ ), std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3, __base) as *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3 )), )
            },
            clone: |__this| unsafe {
                std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3::clone(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *const std___cpp2rust_callable_base_void_ ), std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3, __base) as *const std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3 )), )
            },
            type_: |__this| unsafe {
                std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3::type_(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *const std___cpp2rust_callable_base_void_ ), std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3, __base) as *const std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3 )), )
            },
        };
    pub unsafe fn call_virtual(
        this: LvalueRef<
            std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3,
        >,
    ) {
        std___cpp2rust_callable_base_void_::call_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3 ), __base) as *mut std___cpp2rust_callable_base_void_ )), )
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<
            Const<
                std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3,
            >,
        >,
    ) -> *mut std___cpp2rust_callable_base_void_ {
        std___cpp2rust_callable_base_void_::clone_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *const std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3 ), __base) as *const std___cpp2rust_callable_base_void_ )), )
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<
            Const<
                std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3,
            >,
        >,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_void_::type__virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *const std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3 ), __base) as *const std___cpp2rust_callable_base_void_ )), )
    }
}
impl Upcast<std___cpp2rust_callable_base_void_>
    for std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3,
    ) -> *mut std___cpp2rust_callable_base_void_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_void_)
    }
}
impl Downcast<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3>
    for std___cpp2rust_callable_base_void_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_callable_base_void_,
    ) -> *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3
    {
        (derived_ptr!(__p, std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3, __base) as *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3 )
    }
}
impl Polymorphic
    for std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3
{
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_void_);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3 {
    unsafe fn delete_virtual(
        __p: *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3,
    ) {
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_void_);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3 {
    unsafe fn destroy_virtual(
        this: LvalueRef<
            std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3,
        >,
    ) {
        let __p = (this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3 );
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_void_);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3 {
    pub unsafe fn constructor_1(this: *mut Self, f: LvalueRef<Const<FnPtr<fn()>>>) {
        let f = (f.as_ptr() as *const FnPtr<fn()>);
        std___cpp2rust_callable_base_void_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3::__VTABLE_0));
        (&raw mut (*this).f_).write((*f).copy_from());
    }
    pub unsafe fn constructor_2(this: *mut Self, f: RvalueRef<FnPtr<fn()>>) {
        let f = (f.as_ptr() as *mut FnPtr<fn()>);
        std___cpp2rust_callable_base_void_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3::__VTABLE_0));
        (&raw mut (*this).f_).write((*f).move_from());
    }
    pub unsafe fn call(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3 );
        {
            (*this).f_.call();
            return;
        }
    }
    pub unsafe fn clone(this: LvalueRef<Const<Self>>) -> *mut std___cpp2rust_callable_base_void_ {
        let this = (this.as_ptr() as *const std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3 );
        return (base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3  = Box::leak(Box::new(<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3 >::zero_init()));
                std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3::constructor_1(__p, LvalueRef::bind(& ( * this ) . f_ )) ;
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_void_);
    }
    pub unsafe fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = (this.as_ptr() as *const std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3 );
        return LvalueRef::bind(
            ((type_info_of_0(c"Z3addIdEvT_EUlvE_".as_ptr())).as_ptr() as *const std_type_info),
        );
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<
            Const<
                std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3,
            >,
        >,
    ) {
        let _a0 = (_a0.as_ptr() as *const std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3 );
        std___cpp2rust_callable_base_void_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3::__VTABLE_0));
        (&raw mut (*this).f_).write((*_a0).f_.copy_from());
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<
            std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3,
        >,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3 );
        std___cpp2rust_callable_base_void_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3::__VTABLE_0));
        (&raw mut (*this).f_).write((*_a0).f_.move_from());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_ {
    pub __base: std___cpp2rust_callable_base_int_,
    f_: FnPtr<fn() -> i32>,
}
impl std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__VTable =
        std___cpp2rust_callable_base_int__VTable {
            __type: TypeInfo::of::<
                std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_,
            >(c"St19__cpp2rust_callableIZN3BoxIiE3getEvEUlvE_iJEE"),
            __cast: |__this, __type| unsafe {
                let __p = (derived_ptr!(__this, std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_, __base) as *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_ );
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_>() { return __p.cast(); }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_int_>() {
                    return (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int_)
                        .cast();
                }
                ::core::ptr::null_mut()
            },
            __delete: |__this| unsafe {
                let __p = (derived_ptr!(__this, std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_, __base) as *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_ );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p));
            },
            __destroy: |__this| unsafe {
                let __p = (derived_ptr!(__this, std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_, __base) as *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_ );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            call: |__this| unsafe {
                std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_::call(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *mut std___cpp2rust_callable_base_int_ ), std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_, __base) as *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_ )), )
            },
            clone: |__this| unsafe {
                std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_::clone(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *const std___cpp2rust_callable_base_int_ ), std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_, __base) as *const std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_ )), )
            },
            type_: |__this| unsafe {
                std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_::type_(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *const std___cpp2rust_callable_base_int_ ), std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_, __base) as *const std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_ )), )
            },
        };
    pub unsafe fn call_virtual(
        this: LvalueRef<
            std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_,
        >,
    ) -> i32 {
        std___cpp2rust_callable_base_int_::call_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_ ), __base) as *mut std___cpp2rust_callable_base_int_ )), )
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<
            Const<
                std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_,
            >,
        >,
    ) -> *mut std___cpp2rust_callable_base_int_ {
        std___cpp2rust_callable_base_int_::clone_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *const std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_ ), __base) as *const std___cpp2rust_callable_base_int_ )), )
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<
            Const<
                std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_,
            >,
        >,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_int_::type__virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *const std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_ ), __base) as *const std___cpp2rust_callable_base_int_ )), )
    }
}
impl Upcast<std___cpp2rust_callable_base_int_>
    for std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_,
    ) -> *mut std___cpp2rust_callable_base_int_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int_)
    }
}
impl Downcast<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_>
    for std___cpp2rust_callable_base_int_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_callable_base_int_,
    ) -> *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_
    {
        (derived_ptr!(__p, std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_, __base) as *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_ )
    }
}
impl Polymorphic
    for std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_
{
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int_);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_ {
    unsafe fn delete_virtual(
        __p: *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_,
    ) {
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int_);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_ {
    unsafe fn destroy_virtual(
        this: LvalueRef<
            std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_,
        >,
    ) {
        let __p = (this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_ );
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int_);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_ {
    pub unsafe fn constructor_1(this: *mut Self, f: LvalueRef<Const<FnPtr<fn() -> i32>>>) {
        let f = (f.as_ptr() as *const FnPtr<fn() -> i32>);
        std___cpp2rust_callable_base_int_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_::__VTABLE_0));
        (&raw mut (*this).f_).write((*f).copy_from());
    }
    pub unsafe fn constructor_2(this: *mut Self, f: RvalueRef<FnPtr<fn() -> i32>>) {
        let f = (f.as_ptr() as *mut FnPtr<fn() -> i32>);
        std___cpp2rust_callable_base_int_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_::__VTABLE_0));
        (&raw mut (*this).f_).write((*f).move_from());
    }
    pub unsafe fn call(this: LvalueRef<Self>) -> i32 {
        let this = (this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_ );
        {
            return (*this).f_.call();
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn clone(this: LvalueRef<Const<Self>>) -> *mut std___cpp2rust_callable_base_int_ {
        let this = (this.as_ptr() as *const std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_ );
        return (base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_  = Box::leak(Box::new(<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_ >::zero_init()));
                std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_::constructor_1(__p, LvalueRef::bind(& ( * this ) . f_ )) ;
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_int_);
    }
    pub unsafe fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = (this.as_ptr() as *const std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_ );
        return LvalueRef::bind(
            ((type_info_of_0(c"ZN3BoxIiE3getEvEUlvE_".as_ptr())).as_ptr() as *const std_type_info),
        );
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<
            Const<
                std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_,
            >,
        >,
    ) {
        let _a0 = (_a0.as_ptr() as *const std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_ );
        std___cpp2rust_callable_base_int_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_::__VTABLE_0));
        (&raw mut (*this).f_).write((*_a0).f_.copy_from());
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<
            std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_,
        >,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_ );
        std___cpp2rust_callable_base_int_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_::__VTABLE_0));
        (&raw mut (*this).f_).write((*_a0).f_.move_from());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_ {
    pub __base: std___cpp2rust_callable_base_double_,
    f_: FnPtr<fn() -> f64>,
}
impl std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_ {
    const __VTABLE_0: std___cpp2rust_callable_base_double__VTable = std___cpp2rust_callable_base_double__VTable {__type: TypeInfo::of::<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_>(c"St19__cpp2rust_callableIZN3BoxIdE3getEvEUlvE_dJEE"),__cast: |__this, __type| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_, __base) as *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_ ); if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_double_>() { return (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_double_ ).cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_, __base) as *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_ ); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)); ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_, __base) as *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_ ); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },call: |__this, | unsafe { std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_::call(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *mut std___cpp2rust_callable_base_double_ ), std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_, __base) as *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_ )), ) },clone: |__this, | unsafe { std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_::clone(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *const std___cpp2rust_callable_base_double_ ), std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_, __base) as *const std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_ )), ) },type_: |__this, | unsafe { std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_::type_(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *const std___cpp2rust_callable_base_double_ ), std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_, __base) as *const std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_ )), ) },};
    pub unsafe fn call_virtual(
        this: LvalueRef<
            std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_,
        >,
    ) -> f64 {
        std___cpp2rust_callable_base_double_::call_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_ ), __base) as *mut std___cpp2rust_callable_base_double_ )), )
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_>>,
    ) -> *mut std___cpp2rust_callable_base_double_ {
        std___cpp2rust_callable_base_double_::clone_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *const std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_ ), __base) as *const std___cpp2rust_callable_base_double_ )), )
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_double_::type__virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *const std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_ ), __base) as *const std___cpp2rust_callable_base_double_ )), )
    }
}
impl Upcast<std___cpp2rust_callable_base_double_>
    for std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_,
    ) -> *mut std___cpp2rust_callable_base_double_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_double_)
    }
}
impl Downcast<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_>
    for std___cpp2rust_callable_base_double_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_callable_base_double_,
    ) -> *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_
    {
        (derived_ptr!(__p, std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_, __base) as *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_ )
    }
}
impl Polymorphic
    for std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_
{
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_double_);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_ {
    unsafe fn delete_virtual(
        __p: *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_,
    ) {
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_double_);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_ {
    unsafe fn destroy_virtual(
        this: LvalueRef<
            std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_,
        >,
    ) {
        let __p = (this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_ );
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_double_);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_ {
    pub unsafe fn constructor_1(this: *mut Self, f: LvalueRef<Const<FnPtr<fn() -> f64>>>) {
        let f = (f.as_ptr() as *const FnPtr<fn() -> f64>);
        std___cpp2rust_callable_base_double_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_::__VTABLE_0));
        (&raw mut (*this).f_).write((*f).copy_from());
    }
    pub unsafe fn constructor_2(this: *mut Self, f: RvalueRef<FnPtr<fn() -> f64>>) {
        let f = (f.as_ptr() as *mut FnPtr<fn() -> f64>);
        std___cpp2rust_callable_base_double_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_::__VTABLE_0));
        (&raw mut (*this).f_).write((*f).move_from());
    }
    pub unsafe fn call(this: LvalueRef<Self>) -> f64 {
        let this = (this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_ );
        {
            return (*this).f_.call();
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn clone(this: LvalueRef<Const<Self>>) -> *mut std___cpp2rust_callable_base_double_ {
        let this = (this.as_ptr() as *const std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_ );
        return (base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_  = Box::leak(Box::new(<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_ >::zero_init()));
                std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_::constructor_1(__p, LvalueRef::bind(& ( * this ) . f_ )) ;
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_double_);
    }
    pub unsafe fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = (this.as_ptr() as *const std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_ );
        return LvalueRef::bind(
            ((type_info_of_0(c"ZN3BoxIdE3getEvEUlvE_".as_ptr())).as_ptr() as *const std_type_info),
        );
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_ >>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_ );
        std___cpp2rust_callable_base_double_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_::__VTABLE_0));
        (&raw mut (*this).f_).write((*_a0).f_.copy_from());
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<
            std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_,
        >,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_ );
        std___cpp2rust_callable_base_double_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_::__VTABLE_0));
        (&raw mut (*this).f_).write((*_a0).f_.move_from());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_ {
    pub __base: std___cpp2rust_callable_base_int__int_,
    f_: FnPtr<fn(i32) -> i32>,
}
impl std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__int__VTable = std___cpp2rust_callable_base_int__int__VTable {__type: TypeInfo::of::<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_>(c"St19__cpp2rust_callableIZ5adderIiEDaT_EUliE_iJiEE"),__cast: |__this, __type| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_, __base) as *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_ ); if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_int__int_>() { return (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__int_ ).cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_, __base) as *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_ ); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)); ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_, __base) as *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_ ); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },call: |__this, __a0,| unsafe { std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_::call(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *mut std___cpp2rust_callable_base_int__int_ ), std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_, __base) as *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_ )), __a0,) },clone: |__this, | unsafe { std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_::clone(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *const std___cpp2rust_callable_base_int__int_ ), std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_, __base) as *const std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_ )), ) },type_: |__this, | unsafe { std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_::type_(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *const std___cpp2rust_callable_base_int__int_ ), std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_, __base) as *const std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_ )), ) },};
    pub unsafe fn call_virtual(
        this: LvalueRef<
            std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_,
        >,
        __a0: i32,
    ) -> i32 {
        std___cpp2rust_callable_base_int__int_::call_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_ ), __base) as *mut std___cpp2rust_callable_base_int__int_ )), __a0,)
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_>>,
    ) -> *mut std___cpp2rust_callable_base_int__int_ {
        std___cpp2rust_callable_base_int__int_::clone_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *const std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_ ), __base) as *const std___cpp2rust_callable_base_int__int_ )), )
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_int__int_::type__virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *const std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_ ), __base) as *const std___cpp2rust_callable_base_int__int_ )), )
    }
}
impl Upcast<std___cpp2rust_callable_base_int__int_>
    for std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_,
    ) -> *mut std___cpp2rust_callable_base_int__int_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__int_)
    }
}
impl
    Downcast<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_>
    for std___cpp2rust_callable_base_int__int_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_callable_base_int__int_,
    ) -> *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_
    {
        (derived_ptr!(__p, std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_, __base) as *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_ )
    }
}
impl Polymorphic
    for std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_
{
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__int_);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_ {
    unsafe fn delete_virtual(
        __p: *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_,
    ) {
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__int_);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_ {
    unsafe fn destroy_virtual(
        this: LvalueRef<
            std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_,
        >,
    ) {
        let __p = (this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_ );
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__int_);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_ {
    pub unsafe fn constructor_1(this: *mut Self, f: LvalueRef<Const<FnPtr<fn(i32) -> i32>>>) {
        let f = (f.as_ptr() as *const FnPtr<fn(i32) -> i32>);
        std___cpp2rust_callable_base_int__int_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_::__VTABLE_0));
        (&raw mut (*this).f_).write((*f).copy_from());
    }
    pub unsafe fn constructor_2(this: *mut Self, f: RvalueRef<FnPtr<fn(i32) -> i32>>) {
        let f = (f.as_ptr() as *mut FnPtr<fn(i32) -> i32>);
        std___cpp2rust_callable_base_int__int_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_::__VTABLE_0));
        (&raw mut (*this).f_).write((*f).move_from());
    }
    pub unsafe fn call(this: LvalueRef<Self>, mut args: i32) -> i32 {
        let this = (this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_ );
        {
            return (*this).f_.call(args);
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn clone(
        this: LvalueRef<Const<Self>>,
    ) -> *mut std___cpp2rust_callable_base_int__int_ {
        let this = (this.as_ptr() as *const std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_ );
        return (base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_  = Box::leak(Box::new(<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_ >::zero_init()));
                std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_::constructor_1(__p, LvalueRef::bind(& ( * this ) . f_ )) ;
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_int__int_);
    }
    pub unsafe fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = (this.as_ptr() as *const std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_ );
        return LvalueRef::bind(
            ((type_info_of_0(c"Z5adderIiEDaT_EUliE_".as_ptr())).as_ptr() as *const std_type_info),
        );
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_ >>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_ );
        std___cpp2rust_callable_base_int__int_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_::__VTABLE_0));
        (&raw mut (*this).f_).write((*_a0).f_.copy_from());
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<
            std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_,
        >,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_ );
        std___cpp2rust_callable_base_int__int_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_::__VTABLE_0));
        (&raw mut (*this).f_).write((*_a0).f_.move_from());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_
{
    pub __base: std___cpp2rust_callable_base_double__double_,
    f_: FnPtr<fn(f64) -> f64>,
}
impl std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_ {
    const __VTABLE_0: std___cpp2rust_callable_base_double__double__VTable = std___cpp2rust_callable_base_double__double__VTable {__type: TypeInfo::of::<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_>(c"St19__cpp2rust_callableIZ5adderIdEDaT_EUldE_dJdEE"),__cast: |__this, __type| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_, __base) as *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_ ); if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_double__double_>() { return (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_double__double_ ).cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_, __base) as *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_ ); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)); ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_, __base) as *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_ ); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },call: |__this, __a0,| unsafe { std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_::call(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *mut std___cpp2rust_callable_base_double__double_ ), std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_, __base) as *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_ )), __a0,) },clone: |__this, | unsafe { std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_::clone(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *const std___cpp2rust_callable_base_double__double_ ), std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_, __base) as *const std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_ )), ) },type_: |__this, | unsafe { std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_::type_(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *const std___cpp2rust_callable_base_double__double_ ), std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_, __base) as *const std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_ )), ) },};
    pub unsafe fn call_virtual(
        this: LvalueRef<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_>,
        __a0: f64,
    ) -> f64 {
        std___cpp2rust_callable_base_double__double_::call_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_ ), __base) as *mut std___cpp2rust_callable_base_double__double_ )), __a0,)
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_>>,
    ) -> *mut std___cpp2rust_callable_base_double__double_ {
        std___cpp2rust_callable_base_double__double_::clone_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *const std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_ ), __base) as *const std___cpp2rust_callable_base_double__double_ )), )
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_double__double_::type__virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *const std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_ ), __base) as *const std___cpp2rust_callable_base_double__double_ )), )
    }
}
impl Upcast<std___cpp2rust_callable_base_double__double_>
    for std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_,
    ) -> *mut std___cpp2rust_callable_base_double__double_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_double__double_)
    }
}
impl Downcast<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_> for std___cpp2rust_callable_base_double__double_ { unsafe fn downcast(__p: *mut std___cpp2rust_callable_base_double__double_ ) -> *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_  { (derived_ptr!(__p, std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_, __base) as *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_ ) } }
impl Polymorphic
    for std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_
{
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_double__double_);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_ {
    unsafe fn delete_virtual(
        __p: *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_,
    ) {
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_double__double_);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_>,
    ) {
        let __p = (this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_ );
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_double__double_);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_ {
    pub unsafe fn constructor_1(this: *mut Self, f: LvalueRef<Const<FnPtr<fn(f64) -> f64>>>) {
        let f = (f.as_ptr() as *const FnPtr<fn(f64) -> f64>);
        std___cpp2rust_callable_base_double__double_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_::__VTABLE_0));
        (&raw mut (*this).f_).write((*f).copy_from());
    }
    pub unsafe fn constructor_2(this: *mut Self, f: RvalueRef<FnPtr<fn(f64) -> f64>>) {
        let f = (f.as_ptr() as *mut FnPtr<fn(f64) -> f64>);
        std___cpp2rust_callable_base_double__double_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_::__VTABLE_0));
        (&raw mut (*this).f_).write((*f).move_from());
    }
    pub unsafe fn call(this: LvalueRef<Self>, mut args: f64) -> f64 {
        let this = (this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_ );
        {
            return (*this).f_.call(args);
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn clone(
        this: LvalueRef<Const<Self>>,
    ) -> *mut std___cpp2rust_callable_base_double__double_ {
        let this = (this.as_ptr() as *const std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_ );
        return (base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_  = Box::leak(Box::new(<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_ >::zero_init()));
                std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_::constructor_1(__p, LvalueRef::bind(& ( * this ) . f_ )) ;
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_double__double_);
    }
    pub unsafe fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = (this.as_ptr() as *const std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_ );
        return LvalueRef::bind(
            ((type_info_of_0(c"Z5adderIdEDaT_EUldE_".as_ptr())).as_ptr() as *const std_type_info),
        );
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_ >>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_ );
        std___cpp2rust_callable_base_double__double_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_::__VTABLE_0));
        (&raw mut (*this).f_).write((*_a0).f_.copy_from());
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_ >,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_ );
        std___cpp2rust_callable_base_double__double_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_::__VTABLE_0));
        (&raw mut (*this).f_).write((*_a0).f_.move_from());
    }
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
pub static mut q_1: libcc2rs::LazyStatic<CxxVector<std_function_void____>> =
    libcc2rs::LazyStatic::new(|| unsafe {
        {
            let __static: CxxVector<std_function_void____> = {
                let mut __v: CxxVector<std_function_void____> = ZeroInitialization::zero_init();
                Constructor::construct((&raw mut __v), ());
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(libcc2rs::LazyStatic::get(
                    &raw mut q_1,
                )))
            });
            __static
        }
    });
pub unsafe fn add_2(mut t: i32) {
    &mut *CxxVector::emplace_back(
        (&mut (*libcc2rs::LazyStatic::get(&raw mut q_1))).bind_lvalue(),
        (<RvalueRef<FnPtr<fn()>>>::bind(
            &mut (lambda!(
                {
                    let t: i32 = t;
                },
                || {
                    {
                        {
                            (*libcc2rs::cout_unsafe()).put((t));
                        };
                        {
                            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
                        }
                    };
                }
            )),
        ),),
    );
}
pub unsafe fn add_3(mut t: *const libc::c_char) {
    &mut *CxxVector::emplace_back(
        (&mut (*libcc2rs::LazyStatic::get(&raw mut q_1))).bind_lvalue(),
        (<RvalueRef<FnPtr<fn()>>>::bind(
            &mut (lambda!(
                {
                    let t: *const libc::c_char = t;
                },
                || {
                    {
                        {
                            (*libcc2rs::cout_unsafe()).put_str(
                                ::std::ffi::CStr::from_ptr((t) as *const libc::c_char).to_bytes(),
                            );
                        };
                        {
                            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
                        }
                    };
                }
            )),
        ),),
    );
}
pub unsafe fn add_4(mut t: f64) {
    &mut *CxxVector::emplace_back(
        (&mut (*libcc2rs::LazyStatic::get(&raw mut q_1))).bind_lvalue(),
        (<RvalueRef<FnPtr<fn()>>>::bind(
            &mut (lambda!(
                {
                    let t: f64 = t;
                },
                || {
                    {
                        {
                            (*libcc2rs::cout_unsafe()).put((t));
                        };
                        {
                            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
                        }
                    };
                }
            )),
        ),),
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Box_int_ {
    pub v: i32,
}
impl Box_int_ {
    pub unsafe fn get(this: LvalueRef<Self>, __return: *mut std_function_int____) {
        let this = (this.as_ptr() as *mut Box_int_);
        {
            temporary!(__tmp_0: FnPtr<fn() -> i32 > = ZeroInitialization::zero_init());
            std_function_int____::constructor_5_1(
                __return,
                RvalueRef::bind(temporary!(
                    __tmp_0 = lambda!(
                        {
                            let this_: *mut Box_int_ = this;
                        },
                        || -> i32 {
                            return (*this_).v;
                        }
                    )
                )),
            )
        };
        return;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Box_double_ {
    pub v: f64,
}
impl Box_double_ {
    pub unsafe fn get(this: LvalueRef<Self>, __return: *mut std_function_double____) {
        let this = (this.as_ptr() as *mut Box_double_);
        {
            temporary!(__tmp_1: FnPtr<fn() -> f64 > = ZeroInitialization::zero_init());
            std_function_double____::constructor_5_1(
                __return,
                RvalueRef::bind(temporary!(
                    __tmp_1 = lambda!(
                        {
                            let this_: *mut Box_double_ = this;
                        },
                        || -> f64 {
                            return (*this_).v;
                        }
                    )
                )),
            )
        };
        return;
    }
}
pub unsafe fn adder_5(mut a: i32) -> FnPtr<fn(i32) -> i32> {
    return lambda!(
        {
            let a: i32 = a;
        },
        |mut b: i32| -> i32 {
            return ((a) + (b));
        }
    );
}
pub unsafe fn adder_6(mut a: f64) -> FnPtr<fn(f64) -> f64> {
    return lambda!(
        {
            let a: f64 = a;
        },
        |mut b: f64| -> f64 {
            return ((a) + (b));
        }
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    add_2(1);
    add_3(c"two".as_ptr());
    add_4(3.5_f64);
    {
        let mut __begin1: RandomAccessIterator<std_function_void____> =
            (*libcc2rs::LazyStatic::get(&raw mut q_1)).begin();
        let mut __end1: RandomAccessIterator<std_function_void____> =
            (*libcc2rs::LazyStatic::get(&raw mut q_1)).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let f: *mut std_function_void____ =
                &mut (*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut std_function_void____));
            std_function_void____::operator_call(LvalueRef::bind(&raw const (*f)));
        }
    }
    let mut a: Box_int_ = Box_int_ { v: 4 };
    let mut b: Box_double_ = Box_double_ { v: 5.5_f64 };
    {
        temporary!(__tmp_4: std_function_int____ = ZeroInitialization::zero_init());
        temporary!(__tmp_5: std_function_double____ = ZeroInitialization::zero_init());
        {
            match (({
                let mut __tmp_3 = {
                    std_function_int____::operator_call(LvalueRef::bind(
                        &(*(temporary!(
                            __tmp_4,
                            Box_int_::get(LvalueRef::bind(&raw mut a), &raw mut __tmp_4,)
                        ))),
                    ))
                };
                {
                    (*libcc2rs::cout_unsafe()).put((__tmp_3));
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream),)
            {
                (__tmp_2,) => {
                    (*__tmp_2).put(
                        (std_function_double____::operator_call(LvalueRef::bind(
                            &(*(temporary!(
                                __tmp_5,
                                Box_double_::get(LvalueRef::bind(&raw mut b), &raw mut __tmp_5,)
                            ))),
                        ))),
                    );
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        }
    };
    object!(x, (std_function_int__int__), |x| {
        temporary!(__tmp_6: FnPtr<fn(i32 ,) -> i32 > = ZeroInitialization::zero_init());
        std_function_int__int__::constructor_5_1(
            x,
            RvalueRef::bind(temporary!(__tmp_6 = adder_5(1,))),
        )
    });
    object!(y, (std_function_double__double__), |y| {
        temporary!(__tmp_7: FnPtr<fn(f64 ,) -> f64 > = ZeroInitialization::zero_init());
        std_function_double__double__::constructor_5_1(
            y,
            RvalueRef::bind(temporary!(__tmp_7 = adder_6(1.5_f64,))),
        )
    });
    {
        match (({
            let mut __tmp_9 =
                { std_function_int__int__::operator_call(LvalueRef::bind(&raw const x), 2) };
            {
                (*libcc2rs::cout_unsafe()).put((__tmp_9));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_8,) => {
                (*__tmp_8).put(
                    (std_function_double__double__::operator_call(
                        LvalueRef::bind(&raw const y),
                        2_f64,
                    )),
                );
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    0
}
pub unsafe fn type_info_of_0(mut name: *const libc::c_char) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        std::process::abort();
    }
    {
        let mut node: *mut Node_7 = (*libcc2rs::LazyStatic::get(&raw mut first_8));
        'loop_: while !((node).is_null()) {
            'for_body: {
                if ((libc::strcmp(
                    (std_type_info::name(LvalueRef::bind(&raw const (*node).info))),
                    (name),
                )) == (0))
                {
                    return LvalueRef::bind(&(*node).info);
                }
            }
            node = (*node).next;
        }
    }
    (*libcc2rs::LazyStatic::get(&raw mut first_8)) = {
        let __p: *mut Node_7 = Box::leak(Box::new(<Node_7>::zero_init()));
        {
            std_type_info::constructor_1(&raw mut (*__p).info, name);
            (&raw mut (*__p).next).write((*libcc2rs::LazyStatic::get(&raw mut first_8)));
        };
        __p
    };
    return LvalueRef::bind(&(*(*libcc2rs::LazyStatic::get(&raw mut first_8))).info);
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
static mut first_8: libcc2rs::LazyStatic<*mut Node_7> =
    libcc2rs::LazyStatic::new(|| unsafe { std::ptr::null_mut() });
pub struct OrphanRuleMarker;
impl Cpp17EmplaceConstructible<CxxAllocator<Self>, (RvalueRef<FnPtr<fn()>>,), OrphanRuleMarker>
    for std_function_void____
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        p: *mut Self,
        __args: (RvalueRef<FnPtr<fn()>>,),
    ) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<Self>);
        let args = (args.as_ptr() as *mut FnPtr<fn()>);
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            std_function_void____::constructor_5_1(__p, RvalueRef::bind(args));
            __p
        });
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_function_void____ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        std_function_void____::constructor_4(__return, RvalueRef::bind(args));
    }
}
impl CopyAssignable for std_function_double____ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_function_double____::copy_assign is never defined")
    }
}
impl MoveAssignable for std_function_double____ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_function_double____::move_assign is never defined")
    }
}
impl CopyAssignable for std_function_double__double__ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_function_double__double__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_function_double__double__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_function_double__double__::move_assign is never defined")
    }
}
impl CopyAssignable for std_function_int____ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_function_int____::copy_assign is never defined")
    }
}
impl MoveAssignable for std_function_int____ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_function_int____::move_assign is never defined")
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
impl CopyAssignable for std_function_void____ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_function_void____::copy_assign is never defined")
    }
}
impl MoveAssignable for std_function_void____ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_function_void____::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    libcc2rs::LazyStatic::get(&raw mut q_1);
}
