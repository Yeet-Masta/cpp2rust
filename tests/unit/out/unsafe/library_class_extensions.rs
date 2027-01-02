#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn __invoke_0(f: LvalueRef<Fn_>) -> i32 {
    let f = f.as_ptr() as *mut Fn_;
    {
        return Fn_::operator_call_2(LvalueRef::bind(&raw mut (*f)));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_1(f: LvalueRef<Const<Fn_>>) -> i32 {
    let f = f.as_ptr() as *const Fn_;
    {
        return Fn_::operator_call_1(LvalueRef::bind(&raw const (*f)));
    }
    panic!("ub: non-void function does not return a value")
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
impl std_function_int____ {
    pub unsafe fn constructor_5_1(this: *mut Self, f: RvalueRef<*mut Fn_>) {
        let f = f.as_ptr() as *mut *mut Fn_;
        (&raw mut (*this).callable_).write(
            std_function_int____::make_17_class_std_reference_wrapper_struct_Fn_(RvalueRef::bind(
                f,
            )),
        );
    }
}
impl std_function_int____ {
    pub unsafe fn constructor_5_2(this: *mut Self, f: RvalueRef<*mut Fn_>) {
        let f = f.as_ptr() as *mut *mut Fn_;
        (&raw mut (*this).callable_).write(
            std_function_int____::make_17_class_std_reference_wrapper_const_struct_Fn_(
                RvalueRef::bind(f),
            ),
        );
    }
}
impl std_function_int____ {
    pub unsafe fn constructor_5_3(this: *mut Self, f: LvalueRef<ThrowOnCopy_2>) {
        let f = f.as_ptr() as *mut ThrowOnCopy_2;
        (&raw mut (*this).callable_).write(std_function_int____::make_17_struct_ThrowOnCopy_ref(
            LvalueRef::bind(f),
        ));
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
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_3(this: *mut Self, other: LvalueRef<Const<std_function_int____>>) {
        let other = other.as_ptr() as *const std_function_int____;
        (&raw mut (*this).callable_).write(std::ptr::null_mut());
        if !(((*other).callable_).is_null()) {
            (*this).callable_ = std___cpp2rust_callable_base_int_::clone_virtual(LvalueRef::bind(
                &raw const (*((*other).callable_).cast_const()),
            ));
        }
    }
    pub unsafe fn constructor_4(this: *mut Self, other: RvalueRef<std_function_int____>) {
        let other = other.as_ptr() as *mut std_function_int____;
        (&raw mut (*this).callable_).write((*other).callable_);
        (*other).callable_ = std::ptr::null_mut();
    }
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const std_function_int____;
        if ((*this).callable_).is_null() {
            throwing___throw_bad_function_call_3();
        }
        return std___cpp2rust_callable_base_int_::call_virtual(LvalueRef::bind(
            &raw mut (*(*this).callable_),
        ));
    }
    pub unsafe fn target_15_class_std_reference_wrapper_struct_Fn_(
        this: LvalueRef<Self>,
    ) -> *mut *mut Fn_ {
        let this = this.as_ptr() as *mut std_function_int____;
        {
            {
                let mut found: *mut std___cpp2rust_callable_std_reference_wrapper_Fn___int_ = {
                    let __p = (*this).callable_;
                    if __p.is_null() {
                        std::ptr::null_mut()
                    } else {
                        let __p = __p as *mut std___cpp2rust_callable_base_int_;
                        let __f = (*__p).__vptr.get().__cast;
                        __f(
                            __p,
                            ::std::any::TypeId::of::<
                                std___cpp2rust_callable_std_reference_wrapper_Fn___int_,
                            >(),
                        )
                            as *mut std___cpp2rust_callable_std_reference_wrapper_Fn___int_
                    }
                };
                if !(found).is_null() {
                    return std___cpp2rust_callable_std_reference_wrapper_Fn___int_::object(
                        LvalueRef::bind(&raw mut (*found)),
                    );
                }
            }
        }
        return std::ptr::null_mut();
    }
    pub unsafe fn target_15_class_std_reference_wrapper_const_struct_Fn_(
        this: LvalueRef<Self>,
    ) -> *mut *mut Fn_ {
        let this = this.as_ptr() as *mut std_function_int____;
        {
            {
                let mut found: *mut std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_ = {
                    let __p = (*this).callable_;
                    if __p.is_null() {
                        std::ptr::null_mut()
                    } else {
                        let __p = __p as *mut std___cpp2rust_callable_base_int_;
                        let __f = (*__p).__vptr.get().__cast;
                        __f(
                            __p,
                            ::std::any::TypeId::of::<
                                std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_,
                            >(),
                        )
                            as *mut std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_
                    }
                };
                if !(found).is_null() {
                    return std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_::object(
                        LvalueRef::bind(&raw mut (*found)),
                    );
                }
            }
        }
        return std::ptr::null_mut();
    }
    unsafe fn make_17_struct_ThrowOnCopy_ref(
        f: LvalueRef<ThrowOnCopy_2>,
    ) -> *mut std___cpp2rust_callable_base_int_ {
        let f = f.as_ptr() as *mut ThrowOnCopy_2;
        {}
        return base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable_ThrowOnCopy__int_ = Box::leak(Box::new(
                    <std___cpp2rust_callable_ThrowOnCopy__int_>::zero_init(),
                ));
                std___cpp2rust_callable_ThrowOnCopy__int_::constructor_1(__p, LvalueRef::bind(f));
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_int_;
    }
    unsafe fn make_17_class_std_reference_wrapper_struct_Fn_(
        f: RvalueRef<*mut Fn_>,
    ) -> *mut std___cpp2rust_callable_base_int_ {
        let f = f.as_ptr() as *mut *mut Fn_;
        {}
        return base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable_std_reference_wrapper_Fn___int_ =
                    Box::leak(Box::new(
                        <std___cpp2rust_callable_std_reference_wrapper_Fn___int_>::zero_init(),
                    ));
                std___cpp2rust_callable_std_reference_wrapper_Fn___int_::constructor_2(
                    __p,
                    RvalueRef::bind(f),
                );
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_int_;
    }
    unsafe fn make_17_class_std_reference_wrapper_const_struct_Fn_(
        f: RvalueRef<*mut Fn_>,
    ) -> *mut std___cpp2rust_callable_base_int_ {
        let f = f.as_ptr() as *mut *mut Fn_;
        {}
        return base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_ =
                    Box::leak(Box::new(
                        <std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_>::zero_init(
                        ),
                    ));
                std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_::constructor_2(
                    __p,
                    RvalueRef::bind(f),
                );
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_int_;
    }
}
impl Destructible for std_function_int____ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_function_int____;
        {
            let __p = (*this).callable_;
            if !__p.is_null() {
                let __p = __p as *mut std___cpp2rust_callable_base_int_;
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
}
impl CopyAssignable for std_function_int____ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_function_int____>>,
    ) -> LvalueRef<std_function_int____> {
        let this = this.as_ptr() as *mut std_function_int____;
        let other = other.as_ptr() as *const std_function_int____;
        if ((this).cast_const()) != (other) {
            let mut callable: *mut std___cpp2rust_callable_base_int_ =
                if ((*other).callable_).is_null() {
                    std::ptr::null_mut()
                } else {
                    std___cpp2rust_callable_base_int_::clone_virtual(LvalueRef::bind(
                        &raw const (*((*other).callable_).cast_const()),
                    ))
                };
            {
                let __p = (*this).callable_;
                if !__p.is_null() {
                    let __p = __p as *mut std___cpp2rust_callable_base_int_;
                    let __f = (*__p).__vptr.get().__delete;
                    __f(__p);
                }
            };
            (*this).callable_ = callable;
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for std_function_int____ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_function_int____>,
    ) -> LvalueRef<std_function_int____> {
        let this = this.as_ptr() as *mut std_function_int____;
        let other = other.as_ptr() as *mut std_function_int____;
        if (this) != (other) {
            {
                let __p = (*this).callable_;
                if !__p.is_null() {
                    let __p = __p as *mut std___cpp2rust_callable_base_int_;
                    let __f = (*__p).__vptr.get().__delete;
                    __f(__p);
                }
            };
            (*this).callable_ = (*other).callable_;
            (*other).callable_ = std::ptr::null_mut();
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl Default for std_function_int____ {
    fn default() -> Self {
        unsafe {
            std_function_int____ {
                callable_: std::ptr::null_mut(),
            }
        }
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
impl std___cpp2rust_callable_base_int_ {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_callable_base_int_) {
        let __p = __p as *mut std___cpp2rust_callable_base_int_;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_int_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_base_int_>) {
        let __p = this.as_ptr() as *mut std___cpp2rust_callable_base_int_;
        let __p = __p as *mut std___cpp2rust_callable_base_int_;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_int_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_callable_base_int_>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___cpp2rust_callable_base_int_;
        (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_callable_base_int_::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_callable_base_int_::__VTABLE_0));
    }
}
impl Destructible for std___cpp2rust_callable_base_int_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_callable_base_int_;
        (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_callable_base_int_::__VTABLE_0));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_callable_ThrowOnCopy__int_ {
    pub __base: std___cpp2rust_callable_base_int_,
    f_: ThrowOnCopy_2,
}
impl std___cpp2rust_callable_ThrowOnCopy__int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__VTable = std___cpp2rust_callable_base_int__VTable {__type: TypeInfo::of::<std___cpp2rust_callable_ThrowOnCopy__int_>(c"St19__cpp2rust_callableIZ6copiesISt7variantIJiSt8functionIFivEEEEEiRT_E11ThrowOnCopyiJEE"),__cast: |__this, __type| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_callable_ThrowOnCopy__int_, __base) as *mut std___cpp2rust_callable_ThrowOnCopy__int_  ; if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_ThrowOnCopy__int_>() { return __p.cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_callable_ThrowOnCopy__int_, __base) as *mut std___cpp2rust_callable_ThrowOnCopy__int_  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)); ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_callable_ThrowOnCopy__int_, __base) as *mut std___cpp2rust_callable_ThrowOnCopy__int_  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },call: |__this, | unsafe { std___cpp2rust_callable_ThrowOnCopy__int_::call(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std___cpp2rust_callable_base_int_  , std___cpp2rust_callable_ThrowOnCopy__int_, __base) as *mut std___cpp2rust_callable_ThrowOnCopy__int_  ), ) },clone: |__this, | unsafe { std___cpp2rust_callable_ThrowOnCopy__int_::clone(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *const std___cpp2rust_callable_base_int_  , std___cpp2rust_callable_ThrowOnCopy__int_, __base) as *const std___cpp2rust_callable_ThrowOnCopy__int_  ), ) },type_: |__this, | unsafe { std___cpp2rust_callable_ThrowOnCopy__int_::type_(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *const std___cpp2rust_callable_base_int_  , std___cpp2rust_callable_ThrowOnCopy__int_, __base) as *const std___cpp2rust_callable_ThrowOnCopy__int_  ), ) },};
    pub unsafe fn call_virtual(this: LvalueRef<std___cpp2rust_callable_ThrowOnCopy__int_>) -> i32 {
        std___cpp2rust_callable_base_int_::call_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *mut std___cpp2rust_callable_ThrowOnCopy__int_,
            __base
        )
            as *mut std___cpp2rust_callable_base_int_))
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_ThrowOnCopy__int_>>,
    ) -> *mut std___cpp2rust_callable_base_int_ {
        std___cpp2rust_callable_base_int_::clone_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std___cpp2rust_callable_ThrowOnCopy__int_,
            __base
        )
            as *const std___cpp2rust_callable_base_int_))
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_ThrowOnCopy__int_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_int_::type__virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std___cpp2rust_callable_ThrowOnCopy__int_,
            __base
        )
            as *const std___cpp2rust_callable_base_int_))
    }
}
impl std___cpp2rust_callable_ThrowOnCopy__int_ {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_callable_ThrowOnCopy__int_) {
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int_;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_ThrowOnCopy__int_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_ThrowOnCopy__int_>) {
        let __p = this.as_ptr() as *mut std___cpp2rust_callable_ThrowOnCopy__int_;
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int_;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_ThrowOnCopy__int_ {
    pub unsafe fn constructor_1(this: *mut Self, f: LvalueRef<Const<ThrowOnCopy_2>>) {
        let f = f.as_ptr() as *const ThrowOnCopy_2;
        std___cpp2rust_callable_base_int_::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable_ThrowOnCopy__int_::__VTABLE_0,
        ));
        ThrowOnCopy_2::constructor_2(&raw mut (*this).f_, LvalueRef::bind(f));
    }
    pub unsafe fn call(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut std___cpp2rust_callable_ThrowOnCopy__int_;
        {
            return ThrowOnCopy_2::operator_call(LvalueRef::bind(&raw mut (*this).f_));
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn clone(this: LvalueRef<Const<Self>>) -> *mut std___cpp2rust_callable_base_int_ {
        let this = this.as_ptr() as *const std___cpp2rust_callable_ThrowOnCopy__int_;
        return base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable_ThrowOnCopy__int_ = Box::leak(Box::new(
                    <std___cpp2rust_callable_ThrowOnCopy__int_>::zero_init(),
                ));
                std___cpp2rust_callable_ThrowOnCopy__int_::constructor_1(
                    __p,
                    LvalueRef::bind(&(*this).f_),
                );
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_int_;
    }
    pub unsafe fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *const std___cpp2rust_callable_ThrowOnCopy__int_;
        return LvalueRef::bind(
            (type_info_of_4(
                c"Z6copiesISt7variantIJiSt8functionIFivEEEEEiRT_E11ThrowOnCopy".as_ptr(),
            ))
            .as_ptr() as *const std_type_info,
        );
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_callable_ThrowOnCopy__int_>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___cpp2rust_callable_ThrowOnCopy__int_;
        std___cpp2rust_callable_base_int_::constructor_2(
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
            &std___cpp2rust_callable_ThrowOnCopy__int_::__VTABLE_0,
        ));
        ThrowOnCopy_2::constructor_2(&raw mut (*this).f_, LvalueRef::bind(&(*_a0).f_));
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_callable_ThrowOnCopy__int_>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std___cpp2rust_callable_ThrowOnCopy__int_;
        std___cpp2rust_callable_base_int_::constructor_2(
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
            &std___cpp2rust_callable_ThrowOnCopy__int_::__VTABLE_0,
        ));
        ThrowOnCopy_2::constructor_2(&raw mut (*this).f_, LvalueRef::bind(&(*_a0).f_));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_callable_std_reference_wrapper_Fn___int_ {
    pub __base: std___cpp2rust_callable_base_int_,
    f_: *mut Fn_,
}
impl std___cpp2rust_callable_std_reference_wrapper_Fn___int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__VTable =
        std___cpp2rust_callable_base_int__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_std_reference_wrapper_Fn___int_>(
                c"St19__cpp2rust_callableISt17reference_wrapperI2FnEiJEE",
            ),
            __cast: |__this, __type| unsafe {
                let __p = derived_ptr!(
                    __this,
                    std___cpp2rust_callable_std_reference_wrapper_Fn___int_,
                    __base
                )
                    as *mut std___cpp2rust_callable_std_reference_wrapper_Fn___int_;
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                if __type
                    == ::std::any::TypeId::of::<
                        std___cpp2rust_callable_std_reference_wrapper_Fn___int_,
                    >()
                {
                    return __p.cast();
                }
                ::core::ptr::null_mut()
            },
            __delete: |__this| unsafe {
                let __p = derived_ptr!(
                    __this,
                    std___cpp2rust_callable_std_reference_wrapper_Fn___int_,
                    __base
                )
                    as *mut std___cpp2rust_callable_std_reference_wrapper_Fn___int_;
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p));
            },
            __destroy: |__this| unsafe {
                let __p = derived_ptr!(
                    __this,
                    std___cpp2rust_callable_std_reference_wrapper_Fn___int_,
                    __base
                )
                    as *mut std___cpp2rust_callable_std_reference_wrapper_Fn___int_;
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            call: |__this| unsafe {
                std___cpp2rust_callable_std_reference_wrapper_Fn___int_::call(LvalueRef::bind(
                    derived_ptr!(
                        __this.as_ptr() as *mut std___cpp2rust_callable_base_int_,
                        std___cpp2rust_callable_std_reference_wrapper_Fn___int_,
                        __base
                    )
                        as *mut std___cpp2rust_callable_std_reference_wrapper_Fn___int_,
                ))
            },
            clone: |__this| unsafe {
                std___cpp2rust_callable_std_reference_wrapper_Fn___int_::clone(LvalueRef::bind(
                    derived_ptr!(
                        __this.as_ptr() as *const std___cpp2rust_callable_base_int_,
                        std___cpp2rust_callable_std_reference_wrapper_Fn___int_,
                        __base
                    )
                        as *const std___cpp2rust_callable_std_reference_wrapper_Fn___int_,
                ))
            },
            type_: |__this| unsafe {
                std___cpp2rust_callable_std_reference_wrapper_Fn___int_::type_(LvalueRef::bind(
                    derived_ptr!(
                        __this.as_ptr() as *const std___cpp2rust_callable_base_int_,
                        std___cpp2rust_callable_std_reference_wrapper_Fn___int_,
                        __base
                    )
                        as *const std___cpp2rust_callable_std_reference_wrapper_Fn___int_,
                ))
            },
        };
    pub unsafe fn call_virtual(
        this: LvalueRef<std___cpp2rust_callable_std_reference_wrapper_Fn___int_>,
    ) -> i32 {
        std___cpp2rust_callable_base_int_::call_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *mut std___cpp2rust_callable_std_reference_wrapper_Fn___int_,
            __base
        )
            as *mut std___cpp2rust_callable_base_int_))
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_std_reference_wrapper_Fn___int_>>,
    ) -> *mut std___cpp2rust_callable_base_int_ {
        std___cpp2rust_callable_base_int_::clone_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std___cpp2rust_callable_std_reference_wrapper_Fn___int_,
            __base
        )
            as *const std___cpp2rust_callable_base_int_))
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_std_reference_wrapper_Fn___int_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_int_::type__virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std___cpp2rust_callable_std_reference_wrapper_Fn___int_,
            __base
        )
            as *const std___cpp2rust_callable_base_int_))
    }
}
impl std___cpp2rust_callable_std_reference_wrapper_Fn___int_ {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_callable_std_reference_wrapper_Fn___int_) {
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int_;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_std_reference_wrapper_Fn___int_ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_callable_std_reference_wrapper_Fn___int_>,
    ) {
        let __p = this.as_ptr() as *mut std___cpp2rust_callable_std_reference_wrapper_Fn___int_;
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int_;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_std_reference_wrapper_Fn___int_ {
    pub unsafe fn constructor_1(this: *mut Self, f: LvalueRef<Const<*mut Fn_>>) {
        let f = f.as_ptr() as *const *mut Fn_;
        std___cpp2rust_callable_base_int_::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable_std_reference_wrapper_Fn___int_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write(*f);
    }
    pub unsafe fn constructor_2(this: *mut Self, f: RvalueRef<*mut Fn_>) {
        let f = f.as_ptr() as *mut *mut Fn_;
        std___cpp2rust_callable_base_int_::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable_std_reference_wrapper_Fn___int_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write(*f);
    }
    pub unsafe fn call(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut std___cpp2rust_callable_std_reference_wrapper_Fn___int_;
        {
            return reference_wrapper_operator_Call_5(LvalueRef::bind(&(*this).f_)) as i32;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn clone(this: LvalueRef<Const<Self>>) -> *mut std___cpp2rust_callable_base_int_ {
        let this = this.as_ptr() as *const std___cpp2rust_callable_std_reference_wrapper_Fn___int_;
        return base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable_std_reference_wrapper_Fn___int_ =
                    Box::leak(Box::new(
                        <std___cpp2rust_callable_std_reference_wrapper_Fn___int_>::zero_init(),
                    ));
                std___cpp2rust_callable_std_reference_wrapper_Fn___int_::constructor_1(
                    __p,
                    LvalueRef::bind(&(*this).f_),
                );
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_int_;
    }
    pub unsafe fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *const std___cpp2rust_callable_std_reference_wrapper_Fn___int_;
        return LvalueRef::bind(
            (type_info_of_4(c"St17reference_wrapperI2FnE".as_ptr())).as_ptr()
                as *const std_type_info,
        );
    }
    pub unsafe fn object(this: LvalueRef<Self>) -> *mut *mut Fn_ {
        let this = this.as_ptr() as *mut std___cpp2rust_callable_std_reference_wrapper_Fn___int_;
        return &mut (*this).f_ as *mut *mut Fn_;
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_callable_std_reference_wrapper_Fn___int_>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___cpp2rust_callable_std_reference_wrapper_Fn___int_;
        std___cpp2rust_callable_base_int_::constructor_2(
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
            &std___cpp2rust_callable_std_reference_wrapper_Fn___int_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*_a0).f_);
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_callable_std_reference_wrapper_Fn___int_>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std___cpp2rust_callable_std_reference_wrapper_Fn___int_;
        std___cpp2rust_callable_base_int_::constructor_2(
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
            &std___cpp2rust_callable_std_reference_wrapper_Fn___int_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*_a0).f_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_ {
    pub __base: std___cpp2rust_callable_base_int_,
    f_: *mut Fn_,
}
impl std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__VTable =
        std___cpp2rust_callable_base_int__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_>(
                c"St19__cpp2rust_callableISt17reference_wrapperIK2FnEiJEE",
            ),
            __cast: |__this, __type| unsafe {
                let __p = derived_ptr!(
                    __this,
                    std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_,
                    __base
                )
                    as *mut std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_;
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                if __type
                    == ::std::any::TypeId::of::<
                        std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_,
                    >()
                {
                    return __p.cast();
                }
                ::core::ptr::null_mut()
            },
            __delete: |__this| unsafe {
                let __p = derived_ptr!(
                    __this,
                    std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_,
                    __base
                )
                    as *mut std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_;
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p));
            },
            __destroy: |__this| unsafe {
                let __p = derived_ptr!(
                    __this,
                    std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_,
                    __base
                )
                    as *mut std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_;
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            call: |__this| unsafe {
                std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_::call(
                    LvalueRef::bind(derived_ptr!(
                        __this.as_ptr() as *mut std___cpp2rust_callable_base_int_,
                        std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_,
                        __base
                    )
                        as *mut std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_),
                )
            },
            clone: |__this| unsafe {
                std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_::clone(
                    LvalueRef::bind(derived_ptr!(
                        __this.as_ptr() as *const std___cpp2rust_callable_base_int_,
                        std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_,
                        __base
                    )
                        as *const std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_),
                )
            },
            type_: |__this| unsafe {
                std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_::type_(
                    LvalueRef::bind(derived_ptr!(
                        __this.as_ptr() as *const std___cpp2rust_callable_base_int_,
                        std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_,
                        __base
                    )
                        as *const std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_),
                )
            },
        };
    pub unsafe fn call_virtual(
        this: LvalueRef<std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_>,
    ) -> i32 {
        std___cpp2rust_callable_base_int_::call_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *mut std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_,
            __base
        )
            as *mut std___cpp2rust_callable_base_int_))
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_>>,
    ) -> *mut std___cpp2rust_callable_base_int_ {
        std___cpp2rust_callable_base_int_::clone_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_,
            __base
        )
            as *const std___cpp2rust_callable_base_int_))
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_int_::type__virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_,
            __base
        )
            as *const std___cpp2rust_callable_base_int_))
    }
}
impl std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_ {
    unsafe fn delete_virtual(
        __p: *mut std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_,
    ) {
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int_;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_>,
    ) {
        let __p =
            this.as_ptr() as *mut std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_;
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int_;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_ {
    pub unsafe fn constructor_1(this: *mut Self, f: LvalueRef<Const<*mut Fn_>>) {
        let f = f.as_ptr() as *const *mut Fn_;
        std___cpp2rust_callable_base_int_::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write(*f);
    }
    pub unsafe fn constructor_2(this: *mut Self, f: RvalueRef<*mut Fn_>) {
        let f = f.as_ptr() as *mut *mut Fn_;
        std___cpp2rust_callable_base_int_::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write(*f);
    }
    pub unsafe fn call(this: LvalueRef<Self>) -> i32 {
        let this =
            this.as_ptr() as *mut std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_;
        {
            return reference_wrapper_operator_Call_6(LvalueRef::bind(&(*this).f_)) as i32;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn clone(this: LvalueRef<Const<Self>>) -> *mut std___cpp2rust_callable_base_int_ {
        let this =
            this.as_ptr() as *const std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_;
        return base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_ =
                    Box::leak(Box::new(
                        <std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_>::zero_init(
                        ),
                    ));
                std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_::constructor_1(
                    __p,
                    LvalueRef::bind(&(*this).f_),
                );
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_int_;
    }
    pub unsafe fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this =
            this.as_ptr() as *const std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_;
        return LvalueRef::bind(
            (type_info_of_4(c"St17reference_wrapperIK2FnE".as_ptr())).as_ptr()
                as *const std_type_info,
        );
    }
    pub unsafe fn object(this: LvalueRef<Self>) -> *mut *mut Fn_ {
        let this =
            this.as_ptr() as *mut std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_;
        return &mut (*this).f_ as *mut *mut Fn_;
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_>>,
    ) {
        let _a0 =
            _a0.as_ptr() as *const std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_;
        std___cpp2rust_callable_base_int_::constructor_2(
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
            &std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*_a0).f_);
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_>,
    ) {
        let _a0 =
            _a0.as_ptr() as *mut std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_;
        std___cpp2rust_callable_base_int_::constructor_2(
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
            &std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*_a0).f_);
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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_in_place_index_t_2_ {
    __empty: EmptyObject,
}
pub static mut in_place_index_7: std::cell::LazyCell<std_in_place_index_t_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_0_>::default() });
pub static mut in_place_index_8: std::cell::LazyCell<std_in_place_index_t_1_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_1_>::default() });
pub static mut in_place_index_9: std::cell::LazyCell<std_in_place_index_t_2_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_2_>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_shared_ptr_int_ {
    pointer_: *mut i32,
    block_: *mut std___control_block,
}
impl std_shared_ptr_int_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std_shared_ptr_int_>>) {
        let other = other.as_ptr() as *const std_shared_ptr_int_;
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        std___control_block::acquire((*this).block_);
    }
    pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std_shared_ptr_int_>) {
        let other = other.as_ptr() as *mut std_shared_ptr_int_;
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        (*other).pointer_ = std::ptr::null_mut();
        (*other).block_ = std::ptr::null_mut();
    }
    pub unsafe fn swap(this: LvalueRef<Self>, other: LvalueRef<std_shared_ptr_int_>) {
        let this = this.as_ptr() as *mut std_shared_ptr_int_;
        let other = other.as_ptr() as *mut std_shared_ptr_int_;
        swap(
            (&mut (*this).pointer_).bind_lvalue(),
            (&mut (*other).pointer_).bind_lvalue(),
        );
        swap(
            (&mut (*this).block_).bind_lvalue(),
            (&mut (*other).block_).bind_lvalue(),
        );
    }
}
impl Destructible for std_shared_ptr_int_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_shared_ptr_int_;
        std___control_block::release((*this).block_);
    }
}
impl CopyAssignable for std_shared_ptr_int_ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_shared_ptr_int_>>,
    ) -> LvalueRef<std_shared_ptr_int_> {
        let this = this.as_ptr() as *mut std_shared_ptr_int_;
        let other = other.as_ptr() as *const std_shared_ptr_int_;
        {
            temporary!(__tmp_0: std_shared_ptr_int_ = ZeroInitialization::zero_init());
            std_shared_ptr_int_::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_0,
                        std_shared_ptr_int_::constructor_10(
                            &raw mut __tmp_0,
                            LvalueRef::bind(other)
                        )
                    ))),
                ),
                LvalueRef::bind(&mut (*this)),
            )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for std_shared_ptr_int_ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_shared_ptr_int_>,
    ) -> LvalueRef<std_shared_ptr_int_> {
        let this = this.as_ptr() as *mut std_shared_ptr_int_;
        let other = other.as_ptr() as *mut std_shared_ptr_int_;
        {
            temporary!(__tmp_1: std_shared_ptr_int_ = ZeroInitialization::zero_init());
            std_shared_ptr_int_::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_1,
                        std_shared_ptr_int_::constructor_12(
                            &raw mut __tmp_1,
                            RvalueRef::bind(other)
                        )
                    ))),
                ),
                LvalueRef::bind(&mut (*this)),
            )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl Default for std_shared_ptr_int_ {
    fn default() -> Self {
        unsafe {
            std_shared_ptr_int_ {
                pointer_: std::ptr::null_mut(),
                block_: std::ptr::null_mut(),
            }
        }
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
pub unsafe fn __cpp2rust_construct_10(object: LvalueRef<NoCopy>) {
    let object = object.as_ptr() as *mut NoCopy;
    construct_at_11(object);
}
pub unsafe fn __cpp2rust_construct_12(object: LvalueRef<NoCopy>, args: RvalueRef<NoCopy>) {
    let object = object.as_ptr() as *mut NoCopy;
    let args = args.as_ptr() as *mut NoCopy;
    construct_at_13(object, RvalueRef::bind(args));
}
pub unsafe fn __cpp2rust_construct_14(object: LvalueRef<i32>, args: RvalueRef<i32>) {
    let object = object.as_ptr() as *mut i32;
    let args = args.as_ptr() as *mut i32;
    construct_at_15(object, RvalueRef::bind(args));
}
pub unsafe fn __cpp2rust_construct_16(object: LvalueRef<NonTrivial>, args: RvalueRef<NonTrivial>) {
    let object = object.as_ptr() as *mut NonTrivial;
    let args = args.as_ptr() as *mut NonTrivial;
    construct_at_17(object, RvalueRef::bind(args));
}
pub unsafe fn __cpp2rust_construct_18(
    object: LvalueRef<std_shared_ptr_int_>,
    args: RvalueRef<std_shared_ptr_int_>,
) {
    let object = object.as_ptr() as *mut std_shared_ptr_int_;
    let args = args.as_ptr() as *mut std_shared_ptr_int_;
    construct_at_19(object, RvalueRef::bind(args));
}
pub unsafe fn __cpp2rust_construct_20(
    object: LvalueRef<std_function_int____>,
    args: RvalueRef<std_function_int____>,
) {
    let object = object.as_ptr() as *mut std_function_int____;
    let args = args.as_ptr() as *mut std_function_int____;
    construct_at_21(object, RvalueRef::bind(args));
}
pub unsafe fn __cpp2rust_construct_22(
    object: LvalueRef<NonTrivial>,
    args: LvalueRef<Const<NonTrivial>>,
) {
    let object = object.as_ptr() as *mut NonTrivial;
    let args = args.as_ptr() as *const NonTrivial;
    construct_at_23(object, LvalueRef::bind(args));
}
pub unsafe fn __cpp2rust_construct_24(object: LvalueRef<i32>, args: LvalueRef<Const<i32>>) {
    let object = object.as_ptr() as *mut i32;
    let args = args.as_ptr() as *const i32;
    construct_at_25(object, LvalueRef::bind(args));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_nullopt_t {
    __empty: EmptyObject,
}
impl std_nullopt_t {
    pub unsafe fn constructor_1(this: *mut Self, mut _a0: i32) {}
}
static mut trivial__27: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { false });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct std_optional_NoCopy_ {
    pub __base: std_cpp2rust_optional_storage_NoCopy__true_,
}
impl std_optional_NoCopy_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std_cpp2rust_optional_storage_NoCopy__true_::constructor_1(&raw mut (*this).__base);
    }
    pub unsafe fn reset(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_optional_NoCopy_;
        if (*this).__base.has_value_ {
            (*this).__base.has_value_ = false;
        }
    }
    pub unsafe fn operator_arrow_23(this: LvalueRef<Self>) -> *mut NoCopy {
        let this = this.as_ptr() as *mut std_optional_NoCopy_;
        return &mut (*this).__base.anon_26.value_;
    }
    pub unsafe fn emplace_18(this: LvalueRef<Self>) -> LvalueRef<NoCopy> {
        let this = this.as_ptr() as *mut std_optional_NoCopy_;
        std_optional_NoCopy_::reset(LvalueRef::bind(this));
        std_optional_NoCopy_::construct_36(LvalueRef::bind(this));
        return LvalueRef::bind(&mut (*this).__base.anon_26.value_);
    }
    unsafe fn construct_36(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_optional_NoCopy_;
        __cpp2rust_construct_10(LvalueRef::bind(&mut (*this).__base.anon_26.value_));
        (*this).__base.has_value_ = true;
    }
    unsafe fn construct_36_struct_NoCopy(this: LvalueRef<Self>, args: RvalueRef<NoCopy>) {
        let this = this.as_ptr() as *mut std_optional_NoCopy_;
        let args = args.as_ptr() as *mut NoCopy;
        __cpp2rust_construct_12(
            LvalueRef::bind(&mut (*this).__base.anon_26.value_),
            RvalueRef::bind(args),
        );
        (*this).__base.has_value_ = true;
    }
}
impl MoveAssignable for std_optional_NoCopy_ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_optional_NoCopy_>,
    ) -> LvalueRef<std_optional_NoCopy_> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std_optional_NoCopy_;
        let other = other.as_ptr() as *mut std_optional_NoCopy_;
        if (this) == (other) {
            return LvalueRef::bind(&mut (*this));
        }
        if !((*other).__base.has_value_) {
            std_optional_NoCopy_::reset(LvalueRef::bind(this));
        } else if (*this).__base.has_value_ {
            {
                let _arg0: *mut NoCopy = &mut (*other).__base.anon_26.value_;
                assign!((*this).__base.anon_26.value_ = RvalueRef(*_arg0))
            };
        } else {
            std_optional_NoCopy_::construct_36_struct_NoCopy(
                LvalueRef::bind(this),
                RvalueRef::bind(&mut (*other).__base.anon_26.value_),
            );
        }
        return LvalueRef::bind(&mut (*this));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_cpp2rust_optional_unusable_false_ {
    __empty: EmptyObject,
}
impl std_cpp2rust_optional_unusable_false_ {}
pub static mut cpp2rust_is_trivial_optional_28: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) && (true) && (true) && (true) && (true) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_cpp2rust_invoke_t {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub union anon_26 {
    pub none_: libc::c_char,
    pub value_: NoCopy,
}
impl Default for anon_26 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
impl anon_26 {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<anon_26>) {
        let _a0 = _a0.as_ptr() as *mut anon_26;
        this.write(unsafe { std::mem::zeroed() });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_cpp2rust_optional_storage_NoCopy__true_ {
    pub anon_26: anon_26,
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage_NoCopy__true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).anon_26).write(anon_26 {
            none_: (0 as libc::c_char),
        });
        (&raw mut (*this).has_value_).write(false);
    }
    pub unsafe fn constructor_6(
        this: *mut Self,
        _a0: RvalueRef<std_cpp2rust_optional_storage_NoCopy__true_>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std_cpp2rust_optional_storage_NoCopy__true_;
        anon_26::constructor_3(
            &raw mut (*this).anon_26,
            RvalueRef::bind(&mut (*_a0).anon_26),
        );
        (&raw mut (*this).has_value_).write((*_a0).has_value_);
    }
}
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
pub static mut variant_npos_34: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 as usize });
impl std_variant_NonTrivial__int_ {
    pub unsafe fn construct(this: *mut Self) {
        std___cpp2rust_variant_storage_false__NonTrivial__int_::constructor_2_1(
            &raw mut (*this).__base,
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_7),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
static mut __trivial_35: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) && (true) });
static mut __copies_38: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut __moves_41: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut __copy_assigns_44: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((true) && (true)) });
static mut __move_assigns_47: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((true) && (true)) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_variant_NonTrivial__int_ {
    pub __base: std___cpp2rust_variant_storage_false__NonTrivial__int_,
}
impl std_variant_NonTrivial__int_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        other: LvalueRef<Const<std_variant_NonTrivial__int_>>,
    ) {
        let other = other.as_ptr() as *const std_variant_NonTrivial__int_;
        std___cpp2rust_variant_storage_false__NonTrivial__int_::constructor_1(
            &raw mut (*this).__base,
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        std_variant_NonTrivial__int_::__copy_20_0(LvalueRef::bind(this), LvalueRef::bind(other));
    }
    pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std_variant_NonTrivial__int_>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let other = other.as_ptr() as *mut std_variant_NonTrivial__int_;
        std___cpp2rust_variant_storage_false__NonTrivial__int_::constructor_1(
            &raw mut (*this).__base,
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        std_variant_NonTrivial__int_::__move_21_0(LvalueRef::bind(this), LvalueRef::bind(other));
    }
    pub unsafe fn valueless_by_exception(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_variant_NonTrivial__int_;
        return ((*this).__base.__index as i32) == (((18446744073709551615 as usize) as u8) as i32);
    }
    pub unsafe fn index(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_variant_NonTrivial__int_;
        return if std_variant_NonTrivial__int_::valueless_by_exception(LvalueRef::bind(this)) {
            18446744073709551615 as usize
        } else {
            (*this).__base.__index as usize
        };
    }
    pub unsafe fn operator_assign_11_int_0_1_0(
        this: LvalueRef<Self>,
        value: RvalueRef<i32>,
    ) -> LvalueRef<std_variant_NonTrivial__int_> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std_variant_NonTrivial__int_;
        let value = value.as_ptr() as *mut i32;
        if ((*this).__base.__index as u64) == (1_u64) {
            (*((__cpp2rust_alternative_50(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                as *mut i32)) = *value;
        } else {
            std_variant_NonTrivial__int_::emplace_12_1_int_0(
                LvalueRef::bind(this),
                RvalueRef::bind(value),
            );
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_assign_11_struct_NonTrivial_0_0_0(
        this: LvalueRef<Self>,
        value: RvalueRef<NonTrivial>,
    ) -> LvalueRef<std_variant_NonTrivial__int_> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std_variant_NonTrivial__int_;
        let value = value.as_ptr() as *mut NonTrivial;
        if ((*this).__base.__index as u64) == (0_u64) {
            assign!(
                (*((__cpp2rust_alternative_51(LvalueRef::bind(&mut (*this).__base.__all),)).as_ptr()
                    as *mut NonTrivial)) = *value
            );
        } else {
            std_variant_NonTrivial__int_::emplace_12_0_struct_NonTrivial_0(
                LvalueRef::bind(this),
                RvalueRef::bind(value),
            );
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn emplace_12_1_int_0(
        this: LvalueRef<Self>,
        args: RvalueRef<i32>,
    ) -> LvalueRef<i32> {
        let this = this.as_ptr() as *mut std_variant_NonTrivial__int_;
        let args = args.as_ptr() as *mut i32;
        {
            std___cpp2rust_variant_storage_false__NonTrivial__int_::__reset(LvalueRef::bind(
                &raw mut (*this).__base,
            ));
            std_variant_NonTrivial__int_::__construct_19_1_int(
                LvalueRef::bind(this),
                RvalueRef::bind(args),
            );
        }
        return LvalueRef::bind(
            (__cpp2rust_alternative_50(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                as *mut i32,
        );
    }
    pub unsafe fn emplace_12_0_struct_NonTrivial_0(
        this: LvalueRef<Self>,
        args: RvalueRef<NonTrivial>,
    ) -> LvalueRef<NonTrivial> {
        let this = this.as_ptr() as *mut std_variant_NonTrivial__int_;
        let args = args.as_ptr() as *mut NonTrivial;
        {
            std___cpp2rust_variant_storage_false__NonTrivial__int_::__reset(LvalueRef::bind(
                &raw mut (*this).__base,
            ));
            std_variant_NonTrivial__int_::__construct_19_0_struct_NonTrivial(
                LvalueRef::bind(this),
                RvalueRef::bind(args),
            );
        }
        return LvalueRef::bind(
            (__cpp2rust_alternative_51(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                as *mut NonTrivial,
        );
    }
    pub unsafe fn emplace_12_1_const_int_ref_0(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<i32>>,
    ) -> LvalueRef<i32> {
        let this = this.as_ptr() as *mut std_variant_NonTrivial__int_;
        let args = args.as_ptr() as *const i32;
        {
            std___cpp2rust_variant_storage_false__NonTrivial__int_::__reset(LvalueRef::bind(
                &raw mut (*this).__base,
            ));
            std_variant_NonTrivial__int_::__construct_19_1_const_int_ref(
                LvalueRef::bind(this),
                LvalueRef::bind(args),
            );
        }
        return LvalueRef::bind(
            (__cpp2rust_alternative_50(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                as *mut i32,
        );
    }
    pub unsafe fn emplace_12_0_const_struct_NonTrivial_ref_0(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<NonTrivial>>,
    ) -> LvalueRef<NonTrivial> {
        let this = this.as_ptr() as *mut std_variant_NonTrivial__int_;
        let args = args.as_ptr() as *const NonTrivial;
        {
            std___cpp2rust_variant_storage_false__NonTrivial__int_::__reset(LvalueRef::bind(
                &raw mut (*this).__base,
            ));
            std_variant_NonTrivial__int_::__construct_19_0_const_struct_NonTrivial_ref(
                LvalueRef::bind(this),
                LvalueRef::bind(args),
            );
        }
        return LvalueRef::bind(
            (__cpp2rust_alternative_51(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                as *mut NonTrivial,
        );
    }
    unsafe fn __construct_19_1_int(this: LvalueRef<Self>, args: RvalueRef<i32>) {
        let this = this.as_ptr() as *mut std_variant_NonTrivial__int_;
        let args = args.as_ptr() as *mut i32;
        {}
        __cpp2rust_construct_14(
            LvalueRef::bind(
                (__cpp2rust_alternative_50(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut i32,
            ),
            RvalueRef::bind(args),
        );
        (*this).__base.__index = 1_u64 as u8;
    }
    unsafe fn __construct_19_0_struct_NonTrivial(
        this: LvalueRef<Self>,
        args: RvalueRef<NonTrivial>,
    ) {
        let this = this.as_ptr() as *mut std_variant_NonTrivial__int_;
        let args = args.as_ptr() as *mut NonTrivial;
        {}
        __cpp2rust_construct_16(
            LvalueRef::bind(
                (__cpp2rust_alternative_51(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut NonTrivial,
            ),
            RvalueRef::bind(args),
        );
        (*this).__base.__index = 0_u64 as u8;
    }
    unsafe fn __construct_19_0_const_struct_NonTrivial_ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<NonTrivial>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_NonTrivial__int_;
        let args = args.as_ptr() as *const NonTrivial;
        {}
        __cpp2rust_construct_22(
            LvalueRef::bind(
                (__cpp2rust_alternative_51(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut NonTrivial,
            ),
            LvalueRef::bind(args),
        );
        (*this).__base.__index = 0_u64 as u8;
    }
    unsafe fn __construct_19_1_const_int_ref(this: LvalueRef<Self>, args: LvalueRef<Const<i32>>) {
        let this = this.as_ptr() as *mut std_variant_NonTrivial__int_;
        let args = args.as_ptr() as *const i32;
        {}
        __cpp2rust_construct_24(
            LvalueRef::bind(
                (__cpp2rust_alternative_50(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut i32,
            ),
            LvalueRef::bind(args),
        );
        (*this).__base.__index = 1_u64 as u8;
    }
    unsafe fn __copy_20_0(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_NonTrivial__int_>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_NonTrivial__int_;
        let other = other.as_ptr() as *const std_variant_NonTrivial__int_;
        {
            if ((*other).__base.__index as u64) == (0_u64) {
                std_variant_NonTrivial__int_::__construct_19_0_const_struct_NonTrivial_ref(
                    LvalueRef::bind(this),
                    LvalueRef::bind(
                        (__cpp2rust_alternative_52(LvalueRef::bind(&(*other).__base.__all)))
                            .as_ptr() as *const NonTrivial,
                    ),
                );
            } else {
                std_variant_NonTrivial__int_::__copy_20_1(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __copy_20_1(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_NonTrivial__int_>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_NonTrivial__int_;
        let other = other.as_ptr() as *const std_variant_NonTrivial__int_;
        {
            if ((*other).__base.__index as u64) == (1_u64) {
                std_variant_NonTrivial__int_::__construct_19_1_const_int_ref(
                    LvalueRef::bind(this),
                    LvalueRef::bind(
                        (__cpp2rust_alternative_53(LvalueRef::bind(&(*other).__base.__all)))
                            .as_ptr() as *const i32,
                    ),
                );
            } else {
                std_variant_NonTrivial__int_::__copy_20_2(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __copy_20_2(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_NonTrivial__int_>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_NonTrivial__int_;
        let other = other.as_ptr() as *const std_variant_NonTrivial__int_;
        {}
    }
    unsafe fn __move_21_0(this: LvalueRef<Self>, other: LvalueRef<std_variant_NonTrivial__int_>) {
        let this = this.as_ptr() as *mut std_variant_NonTrivial__int_;
        let other = other.as_ptr() as *mut std_variant_NonTrivial__int_;
        {
            if ((*other).__base.__index as u64) == (0_u64) {
                std_variant_NonTrivial__int_::__construct_19_0_struct_NonTrivial(
                    LvalueRef::bind(this),
                    RvalueRef::bind(
                        (__cpp2rust_alternative_51(LvalueRef::bind(&mut (*other).__base.__all)))
                            .as_ptr() as *mut NonTrivial,
                    ),
                );
            } else {
                std_variant_NonTrivial__int_::__move_21_1(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __move_21_1(this: LvalueRef<Self>, other: LvalueRef<std_variant_NonTrivial__int_>) {
        let this = this.as_ptr() as *mut std_variant_NonTrivial__int_;
        let other = other.as_ptr() as *mut std_variant_NonTrivial__int_;
        {
            if ((*other).__base.__index as u64) == (1_u64) {
                std_variant_NonTrivial__int_::__construct_19_1_int(
                    LvalueRef::bind(this),
                    RvalueRef::bind(
                        (__cpp2rust_alternative_50(LvalueRef::bind(&mut (*other).__base.__all)))
                            .as_ptr() as *mut i32,
                    ),
                );
            } else {
                std_variant_NonTrivial__int_::__move_21_2(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __move_21_2(this: LvalueRef<Self>, other: LvalueRef<std_variant_NonTrivial__int_>) {
        let this = this.as_ptr() as *mut std_variant_NonTrivial__int_;
        let other = other.as_ptr() as *mut std_variant_NonTrivial__int_;
        {}
    }
    unsafe fn __emplace_copy_22_0(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_NonTrivial__int_>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_NonTrivial__int_;
        let other = other.as_ptr() as *const std_variant_NonTrivial__int_;
        {
            if ((*other).__base.__index as u64) != (0_u64) {
                std_variant_NonTrivial__int_::__emplace_copy_22_1(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            } else {
                std_variant_NonTrivial__int_::emplace_12_0_const_struct_NonTrivial_ref_0(
                    LvalueRef::bind(this),
                    LvalueRef::bind(
                        (__cpp2rust_alternative_52(LvalueRef::bind(&(*other).__base.__all)))
                            .as_ptr() as *const NonTrivial,
                    ),
                );
            }
        }
    }
    unsafe fn __emplace_copy_22_1(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_NonTrivial__int_>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_NonTrivial__int_;
        let other = other.as_ptr() as *const std_variant_NonTrivial__int_;
        {
            if ((*other).__base.__index as u64) != (1_u64) {
                std_variant_NonTrivial__int_::__emplace_copy_22_2(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            } else {
                std_variant_NonTrivial__int_::emplace_12_1_const_int_ref_0(
                    LvalueRef::bind(this),
                    LvalueRef::bind(
                        (__cpp2rust_alternative_53(LvalueRef::bind(&(*other).__base.__all)))
                            .as_ptr() as *const i32,
                    ),
                );
            }
        }
    }
    unsafe fn __emplace_copy_22_2(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_NonTrivial__int_>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_NonTrivial__int_;
        let other = other.as_ptr() as *const std_variant_NonTrivial__int_;
        {
            std___cpp2rust_variant_storage_false__NonTrivial__int_::__reset(LvalueRef::bind(
                &raw mut (*this).__base,
            ));
        }
    }
    unsafe fn __assign_23_0(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_NonTrivial__int_>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_NonTrivial__int_;
        let other = other.as_ptr() as *const std_variant_NonTrivial__int_;
        {
            if ((*this).__base.__index as u64) == (0_u64) {
                {
                    let _arg0: *const NonTrivial =
                        (__cpp2rust_alternative_52(LvalueRef::bind(&(*other).__base.__all)))
                            .as_ptr() as *const NonTrivial;
                    assign!(
                        (*((__cpp2rust_alternative_51(LvalueRef::bind(&mut (*this).__base.__all),))
                            .as_ptr() as *mut NonTrivial)) = *_arg0
                    )
                };
            } else {
                std_variant_NonTrivial__int_::__assign_23_1(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __assign_23_1(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_NonTrivial__int_>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_NonTrivial__int_;
        let other = other.as_ptr() as *const std_variant_NonTrivial__int_;
        {
            if ((*this).__base.__index as u64) == (1_u64) {
                (*((__cpp2rust_alternative_50(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut i32)) =
                    *((__cpp2rust_alternative_53(LvalueRef::bind(&(*other).__base.__all))).as_ptr()
                        as *const i32);
            } else {
                std_variant_NonTrivial__int_::__assign_23_2(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __assign_23_2(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_NonTrivial__int_>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_NonTrivial__int_;
        let other = other.as_ptr() as *const std_variant_NonTrivial__int_;
        {}
    }
    unsafe fn __assign_moved_24_0(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_NonTrivial__int_>,
    ) {
        let this = this.as_ptr() as *mut std_variant_NonTrivial__int_;
        let other = other.as_ptr() as *mut std_variant_NonTrivial__int_;
        {
            if ((*this).__base.__index as u64) == (0_u64) {
                {
                    let _arg0: *const NonTrivial =
                        (__cpp2rust_alternative_51(LvalueRef::bind(&mut (*other).__base.__all)))
                            .as_ptr() as *mut NonTrivial;
                    assign!(
                        (*((__cpp2rust_alternative_51(LvalueRef::bind(&mut (*this).__base.__all),))
                            .as_ptr() as *mut NonTrivial)) = *_arg0
                    )
                };
            } else {
                std_variant_NonTrivial__int_::__assign_moved_24_1(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __assign_moved_24_1(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_NonTrivial__int_>,
    ) {
        let this = this.as_ptr() as *mut std_variant_NonTrivial__int_;
        let other = other.as_ptr() as *mut std_variant_NonTrivial__int_;
        {
            if ((*this).__base.__index as u64) == (1_u64) {
                (*((__cpp2rust_alternative_50(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut i32)) =
                    *((__cpp2rust_alternative_50(LvalueRef::bind(&mut (*other).__base.__all)))
                        .as_ptr() as *mut i32);
            } else {
                std_variant_NonTrivial__int_::__assign_moved_24_2(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __assign_moved_24_2(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_NonTrivial__int_>,
    ) {
        let this = this.as_ptr() as *mut std_variant_NonTrivial__int_;
        let other = other.as_ptr() as *mut std_variant_NonTrivial__int_;
        {}
    }
}
impl CopyAssignable for std_variant_NonTrivial__int_ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_NonTrivial__int_>>,
    ) -> LvalueRef<std_variant_NonTrivial__int_> {
        let this = this.as_ptr() as *mut std_variant_NonTrivial__int_;
        let other = other.as_ptr() as *const std_variant_NonTrivial__int_;
        if ((*this).__base.__index as i32) == ((*other).__base.__index as i32) {
            std_variant_NonTrivial__int_::__assign_23_0(
                LvalueRef::bind(this),
                LvalueRef::bind(other),
            );
        } else {
            std_variant_NonTrivial__int_::__emplace_copy_22_0(
                LvalueRef::bind(this),
                LvalueRef::bind(other),
            );
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for std_variant_NonTrivial__int_ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_variant_NonTrivial__int_>,
    ) -> LvalueRef<std_variant_NonTrivial__int_> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std_variant_NonTrivial__int_;
        let other = other.as_ptr() as *mut std_variant_NonTrivial__int_;
        if ((*this).__base.__index as i32) == ((*other).__base.__index as i32) {
            std_variant_NonTrivial__int_::__assign_moved_24_0(
                LvalueRef::bind(this),
                LvalueRef::bind(other),
            );
        } else {
            std___cpp2rust_variant_storage_false__NonTrivial__int_::__reset(LvalueRef::bind(
                &raw mut (*this).__base,
            ));
            std_variant_NonTrivial__int_::__move_21_0(
                LvalueRef::bind(this),
                LvalueRef::bind(other),
            );
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_variant_int__Counted__std_shared_ptr_int__ {
    pub unsafe fn constructor_4_1(this: *mut Self, value: RvalueRef<i32>) {
        let value = value.as_ptr() as *mut i32;
        std___cpp2rust_variant_storage_false__int__Counted__std_shared_ptr_int__::constructor_2_1(
            &raw mut (*this).__base,
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_7),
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
static mut __trivial_54: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((false) && (false)) });
static mut __copies_57: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((true) && (true)) });
static mut __moves_60: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((true) && (true)) });
static mut __copy_assigns_63: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((true) && ((true) && (true))) });
static mut __move_assigns_66: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((true) && ((true) && (true))) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_variant_int__Counted__std_shared_ptr_int__ {
    pub __base: std___cpp2rust_variant_storage_false__int__Counted__std_shared_ptr_int__,
}
impl std_variant_int__Counted__std_shared_ptr_int__ {
    pub unsafe fn valueless_by_exception(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_variant_int__Counted__std_shared_ptr_int__;
        return ((*this).__base.__index as i32) == (((18446744073709551615 as usize) as u8) as i32);
    }
    pub unsafe fn emplace_12_2_struct_Throws_0(
        this: LvalueRef<Self>,
        args: RvalueRef<Throws_69>,
    ) -> LvalueRef<std_shared_ptr_int_> {
        let this = this.as_ptr() as *mut std_variant_int__Counted__std_shared_ptr_int__;
        let args = args.as_ptr() as *mut Throws_69;
        {
            object!(value, std_shared_ptr_int_, |value| {
                Throws_69::to_std_shared_ptr_int_(LvalueRef::bind(&raw const (*args)), value)
            });
            std___cpp2rust_variant_storage_false__int__Counted__std_shared_ptr_int__::__reset(
                LvalueRef::bind(&raw mut (*this).__base),
            );
            std_variant_int__Counted__std_shared_ptr_int__::__construct_19_2_class_std_shared_ptr_int_ ( LvalueRef::bind(this ) , RvalueRef ::bind ( & mut value ) , ) ;
        }
        return LvalueRef::bind(
            (__cpp2rust_alternative_70(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                as *mut std_shared_ptr_int_,
        );
    }
    pub unsafe fn emplace_14_class_std_shared_ptr_int__struct_Throws_0(
        this: LvalueRef<Self>,
        args: RvalueRef<Throws_69>,
    ) -> LvalueRef<std_shared_ptr_int_> {
        let this = this.as_ptr() as *mut std_variant_int__Counted__std_shared_ptr_int__;
        let args = args.as_ptr() as *mut Throws_69;
        return LvalueRef::bind(
            (std_variant_int__Counted__std_shared_ptr_int__::emplace_12_2_struct_Throws_0(
                LvalueRef::bind(this),
                RvalueRef::bind(args),
            ))
            .as_ptr() as *mut std_shared_ptr_int_,
        );
    }
    unsafe fn __construct_19_2_class_std_shared_ptr_int_(
        this: LvalueRef<Self>,
        args: RvalueRef<std_shared_ptr_int_>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__Counted__std_shared_ptr_int__;
        let args = args.as_ptr() as *mut std_shared_ptr_int_;
        {}
        __cpp2rust_construct_18(
            LvalueRef::bind(
                (__cpp2rust_alternative_70(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut std_shared_ptr_int_,
            ),
            RvalueRef::bind(args),
        );
        (*this).__base.__index = 2_u64 as u8;
    }
}
impl std_variant_int__std_function_int_____ {
    pub unsafe fn constructor_4_1(this: *mut Self, value: RvalueRef<i32>) {
        let value = value.as_ptr() as *mut i32;
        std___cpp2rust_variant_storage_false__int__std_function_int_____::constructor_2_1(
            &raw mut (*this).__base,
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_7),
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
static mut __trivial_71: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (false) });
static mut __copies_73: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut __moves_75: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut __copy_assigns_77: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((true) && (true)) });
static mut __move_assigns_79: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((true) && (true)) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_variant_int__std_function_int_____ {
    pub __base: std___cpp2rust_variant_storage_false__int__std_function_int_____,
}
impl std_variant_int__std_function_int_____ {
    pub unsafe fn valueless_by_exception(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_variant_int__std_function_int_____;
        return ((*this).__base.__index as i32) == (((18446744073709551615 as usize) as u8) as i32);
    }
    pub unsafe fn index(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_variant_int__std_function_int_____;
        return if std_variant_int__std_function_int_____::valueless_by_exception(LvalueRef::bind(
            this,
        )) {
            18446744073709551615 as usize
        } else {
            (*this).__base.__index as usize
        };
    }
    pub unsafe fn emplace_12_1_struct_ThrowOnCopy_ref_0(
        this: LvalueRef<Self>,
        args: LvalueRef<ThrowOnCopy_2>,
    ) -> LvalueRef<std_function_int____> {
        let this = this.as_ptr() as *mut std_variant_int__std_function_int_____;
        let args = args.as_ptr() as *mut ThrowOnCopy_2;
        {
            object!(
                value,
                std_function_int____::constructor_5_3(LvalueRef::bind(args))
            );
            std___cpp2rust_variant_storage_false__int__std_function_int_____::__reset(
                LvalueRef::bind(&raw mut (*this).__base),
            );
            std_variant_int__std_function_int_____::__construct_19_1_class_std_function_int__void__(
                LvalueRef::bind(this),
                RvalueRef::bind(&mut value),
            );
        }
        return LvalueRef::bind(
            (__cpp2rust_alternative_81(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                as *mut std_function_int____,
        );
    }
    unsafe fn __construct_19_1_class_std_function_int__void__(
        this: LvalueRef<Self>,
        args: RvalueRef<std_function_int____>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__std_function_int_____;
        let args = args.as_ptr() as *mut std_function_int____;
        {}
        __cpp2rust_construct_20(
            LvalueRef::bind(
                (__cpp2rust_alternative_81(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut std_function_int____,
            ),
            RvalueRef::bind(args),
        );
        (*this).__base.__index = 1_u64 as u8;
    }
}
pub unsafe fn __cpp2rust_index_among_82() -> usize {
    {
        return (1_usize).wrapping_add(__cpp2rust_index_among_83() as usize);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_index_among_83() -> usize {
    {
        return (1_usize).wrapping_add(__cpp2rust_index_among_84() as usize);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_index_among_84() -> usize {
    {
        return 0_usize;
    }
    panic!("ub: non-void function does not return a value")
}
pub static mut __cpp2rust_moves_into_variant_85: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut __cpp2rust_moves_into_variant_87: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut __cpp2rust_moves_into_variant_88: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut __cpp2rust_moves_into_variant_90: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut __cpp2rust_is_made_first_92: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe {
        (true)
            || ((((true) && ((::std::mem::size_of::<i32>()) <= (256_usize))) || (false))
                && (true)
                && (((true) && (true)) && ((true) && (true))))
    });
pub static mut __cpp2rust_is_made_first_96: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe {
        (false)
            || ((((false) && ((::std::mem::size_of::<NonTrivial>()) <= (256_usize))) || (false))
                && (true)
                && (((true) && (true)) && ((true) && (true))))
    });
pub static mut __cpp2rust_is_made_first_100: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe {
        (false)
            || ((((false) && ((::std::mem::size_of::<std_shared_ptr_int_>()) <= (256_usize)))
                || (true))
                && (true)
                && (((true) && (true)) && (((true) && (true)) && ((true) && (true)))))
    });
pub static mut __cpp2rust_is_made_first_104: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe {
        (false)
            || ((((false) && ((::std::mem::size_of::<std_function_int____>()) <= (256_usize)))
                || (true))
                && (true)
                && (((true) && (true)) && ((true) && (true))))
    });
pub static mut __cpp2rust_is_trivial_alternative_37: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && (true) && (true) });
pub static mut __cpp2rust_is_trivial_alternative_36: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) && (false) && (true) && (true) && (false) });
pub static mut __cpp2rust_is_trivial_alternative_56: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) && (false) && (false) && (false) && (false) });
pub static mut __cpp2rust_is_trivial_alternative_55: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) && (false) && (true) && (true) && (false) });
pub static mut __cpp2rust_is_trivial_alternative_72: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) && (false) && (false) && (false) && (false) });
impl std___cpp2rust_union_false__NonTrivial__int_ {
    pub unsafe fn construct_1(this: *mut Self, mut _a0: std_in_place_index_t_0_) {
        this.write(std___cpp2rust_union_false__NonTrivial__int_ {
            first: ::std::mem::ManuallyDrop::new(<NonTrivial>::default()),
        });
    }
}
impl std___cpp2rust_union_false__NonTrivial__int_ {
    pub unsafe fn construct_2(
        this: *mut Self,
        mut _a0: std_in_place_index_t_0_,
        args: RvalueRef<NonTrivial>,
    ) {
        let args = args.as_ptr() as *mut NonTrivial;
        this.write(std___cpp2rust_union_false__NonTrivial__int_ {
            first: ::std::mem::ManuallyDrop::new((*args).clone()),
        });
    }
}
impl std___cpp2rust_union_false__NonTrivial__int_ {
    pub unsafe fn construct_3(
        this: *mut Self,
        mut _a0: std_in_place_index_t_0_,
        args: LvalueRef<Const<NonTrivial>>,
    ) {
        let args = args.as_ptr() as *const NonTrivial;
        this.write(std___cpp2rust_union_false__NonTrivial__int_ {
            first: ::std::mem::ManuallyDrop::new((*args).clone()),
        });
    }
}
impl std___cpp2rust_union_false__NonTrivial__int_ {
    pub unsafe fn construct_4(
        this: *mut Self,
        mut _a0: std_in_place_index_t_1_,
        args: RvalueRef<i32>,
    ) {
        let args = args.as_ptr() as *mut i32;
        this.write(unsafe { std::mem::zeroed() });
        std___cpp2rust_union_false__int_::construct_1(
            (&raw const (*this).rest)
                .cast_mut()
                .cast::<std___cpp2rust_union_false__int_>(),
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_7),
            RvalueRef::bind(args),
        );
    }
}
impl std___cpp2rust_union_false__NonTrivial__int_ {
    pub unsafe fn construct_5(
        this: *mut Self,
        mut _a0: std_in_place_index_t_1_,
        args: LvalueRef<Const<i32>>,
    ) {
        let args = args.as_ptr() as *const i32;
        this.write(unsafe { std::mem::zeroed() });
        std___cpp2rust_union_false__int_::construct_2(
            (&raw const (*this).rest)
                .cast_mut()
                .cast::<std___cpp2rust_union_false__int_>(),
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_7),
            LvalueRef::bind(args),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub union std___cpp2rust_union_false__NonTrivial__int_ {
    pub none: libc::c_char,
    pub first: ::std::mem::ManuallyDrop<NonTrivial>,
    pub rest: ::std::mem::ManuallyDrop<std___cpp2rust_union_false__int_>,
}
impl Clone for std___cpp2rust_union_false__NonTrivial__int_ {
    fn clone(&self) -> Self {
        unsafe { std::ptr::read(self) }
    }
}
impl std___cpp2rust_union_false__NonTrivial__int_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(std___cpp2rust_union_false__NonTrivial__int_ {
            none: (0 as libc::c_char),
        });
    }
}
impl Destructible for std___cpp2rust_union_false__NonTrivial__int_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_union_false__NonTrivial__int_;
    }
}
impl std___cpp2rust_union_false__int_ {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut _a0: std_in_place_index_t_0_,
        args: RvalueRef<i32>,
    ) {
        let args = args.as_ptr() as *mut i32;
        this.write(std___cpp2rust_union_false__int_ { first: (*args) });
    }
}
impl std___cpp2rust_union_false__int_ {
    pub unsafe fn construct_2(
        this: *mut Self,
        mut _a0: std_in_place_index_t_0_,
        args: LvalueRef<Const<i32>>,
    ) {
        let args = args.as_ptr() as *const i32;
        this.write(std___cpp2rust_union_false__int_ { first: (*args) });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub union std___cpp2rust_union_false__int_ {
    pub none: libc::c_char,
    pub first: i32,
    pub rest: std___cpp2rust_union_false_,
}
impl std___cpp2rust_union_false__int_ {}
impl Destructible for std___cpp2rust_union_false__int_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_union_false__int_;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union std___cpp2rust_union_false_ {
    __empty: u8,
}
impl std___cpp2rust_union_false__int__Counted__std_shared_ptr_int__ {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut _a0: std_in_place_index_t_0_,
        args: RvalueRef<i32>,
    ) {
        let args = args.as_ptr() as *mut i32;
        this.write(
            std___cpp2rust_union_false__int__Counted__std_shared_ptr_int__ { first: (*args) },
        );
    }
}
impl std___cpp2rust_union_false__int__Counted__std_shared_ptr_int__ {
    pub unsafe fn construct_2(
        this: *mut Self,
        mut _a0: std_in_place_index_t_2_,
        args: RvalueRef<std_shared_ptr_int_>,
    ) {
        let args = args.as_ptr() as *mut std_shared_ptr_int_;
        this.write(unsafe { std::mem::zeroed() });
        std___cpp2rust_union_false__Counted__std_shared_ptr_int__::construct_1(
            (&raw const (*this).rest)
                .cast_mut()
                .cast::<std___cpp2rust_union_false__Counted__std_shared_ptr_int__>(),
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_8),
            RvalueRef::bind(args),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub union std___cpp2rust_union_false__int__Counted__std_shared_ptr_int__ {
    pub none: libc::c_char,
    pub first: i32,
    pub rest: ::std::mem::ManuallyDrop<std___cpp2rust_union_false__Counted__std_shared_ptr_int__>,
}
impl std___cpp2rust_union_false__int__Counted__std_shared_ptr_int__ {}
impl Destructible for std___cpp2rust_union_false__int__Counted__std_shared_ptr_int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this =
            this.as_ptr() as *mut std___cpp2rust_union_false__int__Counted__std_shared_ptr_int__;
    }
}
impl std___cpp2rust_union_false__Counted__std_shared_ptr_int__ {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut _a0: std_in_place_index_t_1_,
        args: RvalueRef<std_shared_ptr_int_>,
    ) {
        let args = args.as_ptr() as *mut std_shared_ptr_int_;
        this.write(unsafe { std::mem::zeroed() });
        std___cpp2rust_union_false__std_shared_ptr_int__::construct_1(
            (&raw const (*this).rest)
                .cast_mut()
                .cast::<std___cpp2rust_union_false__std_shared_ptr_int__>(),
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_7),
            RvalueRef::bind(args),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub union std___cpp2rust_union_false__Counted__std_shared_ptr_int__ {
    pub none: libc::c_char,
    pub first: ::std::mem::ManuallyDrop<Counted>,
    pub rest: ::std::mem::ManuallyDrop<std___cpp2rust_union_false__std_shared_ptr_int__>,
}
impl std___cpp2rust_union_false__Counted__std_shared_ptr_int__ {}
impl Destructible for std___cpp2rust_union_false__Counted__std_shared_ptr_int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_union_false__Counted__std_shared_ptr_int__;
    }
}
impl std___cpp2rust_union_false__std_shared_ptr_int__ {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut _a0: std_in_place_index_t_0_,
        args: RvalueRef<std_shared_ptr_int_>,
    ) {
        let args = args.as_ptr() as *mut std_shared_ptr_int_;
        this.write(unsafe { std::mem::zeroed() });
        std_shared_ptr_int_::constructor_12(
            (&raw const (*this).first)
                .cast_mut()
                .cast::<std_shared_ptr_int_>(),
            RvalueRef::bind(args),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub union std___cpp2rust_union_false__std_shared_ptr_int__ {
    pub none: libc::c_char,
    pub first: ::std::mem::ManuallyDrop<std_shared_ptr_int_>,
    pub rest: std___cpp2rust_union_false_,
}
impl std___cpp2rust_union_false__std_shared_ptr_int__ {}
impl Destructible for std___cpp2rust_union_false__std_shared_ptr_int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_union_false__std_shared_ptr_int__;
    }
}
impl std___cpp2rust_union_false__int__std_function_int_____ {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut _a0: std_in_place_index_t_0_,
        args: RvalueRef<i32>,
    ) {
        let args = args.as_ptr() as *mut i32;
        this.write(std___cpp2rust_union_false__int__std_function_int_____ { first: (*args) });
    }
}
impl std___cpp2rust_union_false__int__std_function_int_____ {
    pub unsafe fn construct_2(
        this: *mut Self,
        mut _a0: std_in_place_index_t_1_,
        args: RvalueRef<std_function_int____>,
    ) {
        let args = args.as_ptr() as *mut std_function_int____;
        this.write(unsafe { std::mem::zeroed() });
        std___cpp2rust_union_false__std_function_int_____::construct_1(
            (&raw const (*this).rest)
                .cast_mut()
                .cast::<std___cpp2rust_union_false__std_function_int_____>(),
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_7),
            RvalueRef::bind(args),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub union std___cpp2rust_union_false__int__std_function_int_____ {
    pub none: libc::c_char,
    pub first: i32,
    pub rest: ::std::mem::ManuallyDrop<std___cpp2rust_union_false__std_function_int_____>,
}
impl std___cpp2rust_union_false__int__std_function_int_____ {}
impl Destructible for std___cpp2rust_union_false__int__std_function_int_____ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_union_false__int__std_function_int_____;
    }
}
impl std___cpp2rust_union_false__std_function_int_____ {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut _a0: std_in_place_index_t_0_,
        args: RvalueRef<std_function_int____>,
    ) {
        let args = args.as_ptr() as *mut std_function_int____;
        this.write(unsafe { std::mem::zeroed() });
        std_function_int____::constructor_4(
            (&raw const (*this).first)
                .cast_mut()
                .cast::<std_function_int____>(),
            RvalueRef::bind(args),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub union std___cpp2rust_union_false__std_function_int_____ {
    pub none: libc::c_char,
    pub first: ::std::mem::ManuallyDrop<std_function_int____>,
    pub rest: std___cpp2rust_union_false_,
}
impl std___cpp2rust_union_false__std_function_int_____ {}
impl Destructible for std___cpp2rust_union_false__std_function_int_____ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_union_false__std_function_int_____;
    }
}
pub unsafe fn __cpp2rust_alternative_51(
    all: LvalueRef<std___cpp2rust_union_false__NonTrivial__int_>,
) -> LvalueRef<NonTrivial> {
    let all = all.as_ptr() as *mut std___cpp2rust_union_false__NonTrivial__int_;
    {
        return LvalueRef::bind(&mut (*(&raw const (*all).first).cast_mut().cast::<NonTrivial>()));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_50(
    all: LvalueRef<std___cpp2rust_union_false__NonTrivial__int_>,
) -> LvalueRef<i32> {
    let all = all.as_ptr() as *mut std___cpp2rust_union_false__NonTrivial__int_;
    {
        return LvalueRef::bind(
            (__cpp2rust_alternative_133(LvalueRef::bind(
                &mut (*(&raw const (*all).rest)
                    .cast_mut()
                    .cast::<std___cpp2rust_union_false__int_>()),
            )))
            .as_ptr() as *mut i32,
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_133(
    all: LvalueRef<std___cpp2rust_union_false__int_>,
) -> LvalueRef<i32> {
    let all = all.as_ptr() as *mut std___cpp2rust_union_false__int_;
    {
        return LvalueRef::bind(&mut (*all).first);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_134(
    all: LvalueRef<std___cpp2rust_union_false__int__Counted__std_shared_ptr_int__>,
) -> LvalueRef<i32> {
    let all = all.as_ptr() as *mut std___cpp2rust_union_false__int__Counted__std_shared_ptr_int__;
    {
        return LvalueRef::bind(&mut (*all).first);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_135(
    all: LvalueRef<std___cpp2rust_union_false__int__Counted__std_shared_ptr_int__>,
) -> LvalueRef<Counted> {
    let all = all.as_ptr() as *mut std___cpp2rust_union_false__int__Counted__std_shared_ptr_int__;
    {
        return LvalueRef::bind(
            (__cpp2rust_alternative_136(LvalueRef::bind(
                &mut (*(&raw const (*all).rest)
                    .cast_mut()
                    .cast::<std___cpp2rust_union_false__Counted__std_shared_ptr_int__>()),
            )))
            .as_ptr() as *mut Counted,
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_136(
    all: LvalueRef<std___cpp2rust_union_false__Counted__std_shared_ptr_int__>,
) -> LvalueRef<Counted> {
    let all = all.as_ptr() as *mut std___cpp2rust_union_false__Counted__std_shared_ptr_int__;
    {
        return LvalueRef::bind(&mut (*(&raw const (*all).first).cast_mut().cast::<Counted>()));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_70(
    all: LvalueRef<std___cpp2rust_union_false__int__Counted__std_shared_ptr_int__>,
) -> LvalueRef<std_shared_ptr_int_> {
    let all = all.as_ptr() as *mut std___cpp2rust_union_false__int__Counted__std_shared_ptr_int__;
    {
        return LvalueRef::bind(
            (__cpp2rust_alternative_137(LvalueRef::bind(
                &mut (*(&raw const (*all).rest)
                    .cast_mut()
                    .cast::<std___cpp2rust_union_false__Counted__std_shared_ptr_int__>()),
            )))
            .as_ptr() as *mut std_shared_ptr_int_,
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_137(
    all: LvalueRef<std___cpp2rust_union_false__Counted__std_shared_ptr_int__>,
) -> LvalueRef<std_shared_ptr_int_> {
    let all = all.as_ptr() as *mut std___cpp2rust_union_false__Counted__std_shared_ptr_int__;
    {
        return LvalueRef::bind(
            (__cpp2rust_alternative_138(LvalueRef::bind(
                &mut (*(&raw const (*all).rest)
                    .cast_mut()
                    .cast::<std___cpp2rust_union_false__std_shared_ptr_int__>()),
            )))
            .as_ptr() as *mut std_shared_ptr_int_,
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_138(
    all: LvalueRef<std___cpp2rust_union_false__std_shared_ptr_int__>,
) -> LvalueRef<std_shared_ptr_int_> {
    let all = all.as_ptr() as *mut std___cpp2rust_union_false__std_shared_ptr_int__;
    {
        return LvalueRef::bind(
            &mut (*(&raw const (*all).first)
                .cast_mut()
                .cast::<std_shared_ptr_int_>()),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_139(
    all: LvalueRef<std___cpp2rust_union_false__int__std_function_int_____>,
) -> LvalueRef<i32> {
    let all = all.as_ptr() as *mut std___cpp2rust_union_false__int__std_function_int_____;
    {
        return LvalueRef::bind(&mut (*all).first);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_81(
    all: LvalueRef<std___cpp2rust_union_false__int__std_function_int_____>,
) -> LvalueRef<std_function_int____> {
    let all = all.as_ptr() as *mut std___cpp2rust_union_false__int__std_function_int_____;
    {
        return LvalueRef::bind(
            (__cpp2rust_alternative_140(LvalueRef::bind(
                &mut (*(&raw const (*all).rest)
                    .cast_mut()
                    .cast::<std___cpp2rust_union_false__std_function_int_____>()),
            )))
            .as_ptr() as *mut std_function_int____,
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_140(
    all: LvalueRef<std___cpp2rust_union_false__std_function_int_____>,
) -> LvalueRef<std_function_int____> {
    let all = all.as_ptr() as *mut std___cpp2rust_union_false__std_function_int_____;
    {
        return LvalueRef::bind(
            &mut (*(&raw const (*all).first)
                .cast_mut()
                .cast::<std_function_int____>()),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_52(
    all: LvalueRef<Const<std___cpp2rust_union_false__NonTrivial__int_>>,
) -> LvalueRef<Const<NonTrivial>> {
    let all = all.as_ptr() as *const std___cpp2rust_union_false__NonTrivial__int_;
    {
        return LvalueRef::bind(&(*(&raw const (*all).first).cast_mut().cast::<NonTrivial>()));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_53(
    all: LvalueRef<Const<std___cpp2rust_union_false__NonTrivial__int_>>,
) -> LvalueRef<Const<i32>> {
    let all = all.as_ptr() as *const std___cpp2rust_union_false__NonTrivial__int_;
    {
        return LvalueRef::bind(
            (__cpp2rust_alternative_141(LvalueRef::bind(
                &(*(&raw const (*all).rest)
                    .cast_mut()
                    .cast::<std___cpp2rust_union_false__int_>()),
            )))
            .as_ptr() as *const i32,
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_141(
    all: LvalueRef<Const<std___cpp2rust_union_false__int_>>,
) -> LvalueRef<Const<i32>> {
    let all = all.as_ptr() as *const std___cpp2rust_union_false__int_;
    {
        return LvalueRef::bind(&(*all).first);
    }
    panic!("ub: non-void function does not return a value")
}
impl std___cpp2rust_variant_storage_false__NonTrivial__int_ {
    pub unsafe fn constructor_2_1(this: *mut Self, mut index: std_in_place_index_t_0_) {
        std___cpp2rust_union_false__NonTrivial__int_::construct_1(&raw mut (*this).__all, index);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__all));
            }
        });
        (&raw mut (*this).__index).write(0_u64 as u8);
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std___cpp2rust_variant_storage_false__NonTrivial__int_ {
    pub __all: std___cpp2rust_union_false__NonTrivial__int_,
    pub __index: u8,
}
impl std___cpp2rust_variant_storage_false__NonTrivial__int_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std___cpp2rust_union_false__NonTrivial__int_::constructor_1(&raw mut (*this).__all);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__all));
            }
        });
        (&raw mut (*this).__index).write((18446744073709551615 as usize) as u8);
    }
    pub unsafe fn __reset(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_variant_storage_false__NonTrivial__int_;
        std___cpp2rust_variant_storage_false__NonTrivial__int_::__destroy_7_0(LvalueRef::bind(
            this,
        ));
    }
    pub unsafe fn __destroy_7_0(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_variant_storage_false__NonTrivial__int_;
        {
            if ((*this).__index as u64) == (0_u64) {
                (*this).__index = (18446744073709551615 as usize) as u8;
                <NonTrivial as Destructible>::destroy(LvalueRef::bind(
                    &raw mut (*((__cpp2rust_alternative_51(LvalueRef::bind(&mut (*this).__all)))
                        .as_ptr() as *mut NonTrivial)),
                ));
            } else {
                std___cpp2rust_variant_storage_false__NonTrivial__int_::__destroy_7_1(
                    LvalueRef::bind(this),
                );
            }
        }
    }
    pub unsafe fn __destroy_7_1(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_variant_storage_false__NonTrivial__int_;
        {
            if ((*this).__index as u64) == (1_u64) {
                (*this).__index = (18446744073709551615 as usize) as u8;
                _ = (__cpp2rust_alternative_50(LvalueRef::bind(&mut (*this).__all))).as_ptr()
                    as *mut i32;
            } else {
                std___cpp2rust_variant_storage_false__NonTrivial__int_::__destroy_7_2(
                    LvalueRef::bind(this),
                );
            }
        }
    }
    pub unsafe fn __destroy_7_2(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_variant_storage_false__NonTrivial__int_;
        {}
    }
}
impl Destructible for std___cpp2rust_variant_storage_false__NonTrivial__int_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std___cpp2rust_variant_storage_false__NonTrivial__int_;
        std___cpp2rust_variant_storage_false__NonTrivial__int_::__reset(LvalueRef::bind(this));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__all));
    }
}
impl std___cpp2rust_variant_storage_false__int__Counted__std_shared_ptr_int__ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut index: std_in_place_index_t_0_,
        args: RvalueRef<i32>,
    ) {
        let args = args.as_ptr() as *mut i32;
        std___cpp2rust_union_false__int__Counted__std_shared_ptr_int__::construct_1(
            &raw mut (*this).__all,
            index,
            RvalueRef::bind(args),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__all));
            }
        });
        (&raw mut (*this).__index).write(0_u64 as u8);
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std___cpp2rust_variant_storage_false__int__Counted__std_shared_ptr_int__ {
    pub __all: std___cpp2rust_union_false__int__Counted__std_shared_ptr_int__,
    pub __index: u8,
}
impl std___cpp2rust_variant_storage_false__int__Counted__std_shared_ptr_int__ {
    pub unsafe fn __reset(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std___cpp2rust_variant_storage_false__int__Counted__std_shared_ptr_int__;
        std___cpp2rust_variant_storage_false__int__Counted__std_shared_ptr_int__::__destroy_7_0(
            LvalueRef::bind(this),
        );
    }
    pub unsafe fn __destroy_7_0(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std___cpp2rust_variant_storage_false__int__Counted__std_shared_ptr_int__;
        {
            if ((*this).__index as u64) == (0_u64) {
                (*this).__index = (18446744073709551615 as usize) as u8;
                _ = (__cpp2rust_alternative_134(LvalueRef::bind(&mut (*this).__all))).as_ptr()
                    as *mut i32;
            } else {
                std___cpp2rust_variant_storage_false__int__Counted__std_shared_ptr_int__::__destroy_7_1 ( LvalueRef::bind(this ) , ) ;
            }
        }
    }
    pub unsafe fn __destroy_7_1(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std___cpp2rust_variant_storage_false__int__Counted__std_shared_ptr_int__;
        {
            if ((*this).__index as u64) == (1_u64) {
                (*this).__index = (18446744073709551615 as usize) as u8;
                <Counted as Destructible>::destroy(LvalueRef::bind(
                    &raw mut (*((__cpp2rust_alternative_135(LvalueRef::bind(&mut (*this).__all)))
                        .as_ptr() as *mut Counted)),
                ));
            } else {
                std___cpp2rust_variant_storage_false__int__Counted__std_shared_ptr_int__::__destroy_7_2 ( LvalueRef::bind(this ) , ) ;
            }
        }
    }
    pub unsafe fn __destroy_7_2(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std___cpp2rust_variant_storage_false__int__Counted__std_shared_ptr_int__;
        {
            if ((*this).__index as u64) == (2_u64) {
                (*this).__index = (18446744073709551615 as usize) as u8;
                <std_shared_ptr_int_ as Destructible>::destroy(LvalueRef::bind(
                    &raw mut (*((__cpp2rust_alternative_70(LvalueRef::bind(&mut (*this).__all)))
                        .as_ptr() as *mut std_shared_ptr_int_)),
                ));
            } else {
                std___cpp2rust_variant_storage_false__int__Counted__std_shared_ptr_int__::__destroy_7_3 ( LvalueRef::bind(this ) , ) ;
            }
        }
    }
    pub unsafe fn __destroy_7_3(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std___cpp2rust_variant_storage_false__int__Counted__std_shared_ptr_int__;
        {}
    }
}
impl Destructible for std___cpp2rust_variant_storage_false__int__Counted__std_shared_ptr_int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr()
            as *mut std___cpp2rust_variant_storage_false__int__Counted__std_shared_ptr_int__;
        std___cpp2rust_variant_storage_false__int__Counted__std_shared_ptr_int__::__reset(
            LvalueRef::bind(this),
        );
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__all));
    }
}
impl std___cpp2rust_variant_storage_false__int__std_function_int_____ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut index: std_in_place_index_t_0_,
        args: RvalueRef<i32>,
    ) {
        let args = args.as_ptr() as *mut i32;
        std___cpp2rust_union_false__int__std_function_int_____::construct_1(
            &raw mut (*this).__all,
            index,
            RvalueRef::bind(args),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__all));
            }
        });
        (&raw mut (*this).__index).write(0_u64 as u8);
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std___cpp2rust_variant_storage_false__int__std_function_int_____ {
    pub __all: std___cpp2rust_union_false__int__std_function_int_____,
    pub __index: u8,
}
impl std___cpp2rust_variant_storage_false__int__std_function_int_____ {
    pub unsafe fn __reset(this: LvalueRef<Self>) {
        let this =
            this.as_ptr() as *mut std___cpp2rust_variant_storage_false__int__std_function_int_____;
        std___cpp2rust_variant_storage_false__int__std_function_int_____::__destroy_7_0(
            LvalueRef::bind(this),
        );
    }
    pub unsafe fn __destroy_7_0(this: LvalueRef<Self>) {
        let this =
            this.as_ptr() as *mut std___cpp2rust_variant_storage_false__int__std_function_int_____;
        {
            if ((*this).__index as u64) == (0_u64) {
                (*this).__index = (18446744073709551615 as usize) as u8;
                _ = (__cpp2rust_alternative_139(LvalueRef::bind(&mut (*this).__all))).as_ptr()
                    as *mut i32;
            } else {
                std___cpp2rust_variant_storage_false__int__std_function_int_____::__destroy_7_1(
                    LvalueRef::bind(this),
                );
            }
        }
    }
    pub unsafe fn __destroy_7_1(this: LvalueRef<Self>) {
        let this =
            this.as_ptr() as *mut std___cpp2rust_variant_storage_false__int__std_function_int_____;
        {
            if ((*this).__index as u64) == (1_u64) {
                (*this).__index = (18446744073709551615 as usize) as u8;
                <std_function_int____ as Destructible>::destroy(LvalueRef::bind(
                    &raw mut (*((__cpp2rust_alternative_81(LvalueRef::bind(&mut (*this).__all)))
                        .as_ptr() as *mut std_function_int____)),
                ));
            } else {
                std___cpp2rust_variant_storage_false__int__std_function_int_____::__destroy_7_2(
                    LvalueRef::bind(this),
                );
            }
        }
    }
    pub unsafe fn __destroy_7_2(this: LvalueRef<Self>) {
        let this =
            this.as_ptr() as *mut std___cpp2rust_variant_storage_false__int__std_function_int_____;
        {}
    }
}
impl Destructible for std___cpp2rust_variant_storage_false__int__std_function_int_____ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this =
            this.as_ptr() as *mut std___cpp2rust_variant_storage_false__int__std_function_int_____;
        std___cpp2rust_variant_storage_false__int__std_function_int_____::__reset(LvalueRef::bind(
            this,
        ));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__all));
    }
}
impl std_variant_NonTrivial__int_ {}
impl std_variant_int__Counted__std_shared_ptr_int__ {}
impl std_variant_int__std_function_int_____ {}
pub unsafe fn get_142(v: LvalueRef<std_variant_NonTrivial__int_>) -> LvalueRef<NonTrivial> {
    let v = v.as_ptr() as *mut std_variant_NonTrivial__int_;
    if (std_variant_NonTrivial__int_::index(LvalueRef::bind(&raw const (*v)))) != (0_u64 as usize) {
        throwing___throw_bad_variant_access_143();
    }
    return LvalueRef::bind(
        (__cpp2rust_alternative_51(LvalueRef::bind(&mut (*v).__base.__all))).as_ptr()
            as *mut NonTrivial,
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Fancy {
    p_: *mut i32,
}
impl Fancy {
    pub unsafe fn constructor_1(this: *mut Self, mut p: *mut i32) {
        (&raw mut (*this).p_).write(p);
    }
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> *mut i32 {
        let this = this.as_ptr() as *const Fancy;
        return (*this).p_;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_pointer_traits_Fancy_ {
    __empty: EmptyObject,
}
impl std_pointer_traits_Fancy_ {
    pub unsafe fn to_address(p: LvalueRef<Const<Fancy>>) -> *mut i32 {
        let p = p.as_ptr() as *const Fancy;
        return Fancy::get(LvalueRef::bind(&raw const (*p)));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Arrow {
    p_: *mut i32,
}
impl Arrow {
    pub unsafe fn constructor_1(this: *mut Self, mut p: *mut i32) {
        (&raw mut (*this).p_).write(p);
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut i32 {
        let this = this.as_ptr() as *const Arrow;
        return (*this).p_;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct NoCopy {
    pub v: i32,
}
impl NoCopy {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<NoCopy>) {
        let _a0 = _a0.as_ptr() as *mut NoCopy;
        (&raw mut (*this).v).write((*_a0).v);
    }
}
impl Default for NoCopy {
    fn default() -> Self {
        unsafe { NoCopy { v: 1 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct NonTrivial {
    pub x: i32,
}
impl NonTrivial {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut p: i32) {
        (&raw mut (*this).x).write(p);
    }
}
impl Destructible for NonTrivial {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut NonTrivial;
        libc::puts(c"gone".as_ptr());
    }
}
impl Default for NonTrivial {
    fn default() -> Self {
        unsafe { NonTrivial { x: 0 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Compose_NonTrivial_ {
    pub __base: NonTrivial,
    pub v: std_variant_NonTrivial__int_,
}
impl Compose_NonTrivial_ {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Compose_NonTrivial_>>) {
        let _a0 = _a0.as_ptr() as *const Compose_NonTrivial_;
        (&raw mut (*this).__base).write((*_a0).__base.clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        std_variant_NonTrivial__int_::constructor_2(&raw mut (*this).v, LvalueRef::bind(&(*_a0).v));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).v));
            }
        });
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Compose_NonTrivial_>) {
        let _a0 = _a0.as_ptr() as *mut Compose_NonTrivial_;
        (&raw mut (*this).__base).write(unsafe { (*&mut (*_a0).__base).clone() });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        std_variant_NonTrivial__int_::constructor_3(
            &raw mut (*this).v,
            RvalueRef::bind(&mut (*_a0).v),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).v));
            }
        });
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__base).write(<NonTrivial>::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        std_variant_NonTrivial__int_::construct(&raw mut (*this).v);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).v));
            }
        });
    }
}
pub unsafe fn bad_144(v: LvalueRef<std_variant_int__Counted__std_shared_ptr_int__>) -> bool {
    let v = v.as_ptr() as *mut std_variant_int__Counted__std_shared_ptr_int__;
    match ::libcc2rs::catch::<()>(&["i"], || unsafe {
        {
            temporary!(__tmp_2: Throws_69 = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_2 = <Throws_69>::default());
                std_variant_int__Counted__std_shared_ptr_int__::emplace_14_class_std_shared_ptr_int__struct_Throws_0 ( LvalueRef::bind(&raw mut ( * v ) ) , RvalueRef ::bind ( & mut __tmp_2 ) , )
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut i32>("i") {
                return std_variant_int__Counted__std_shared_ptr_int__::valueless_by_exception(
                    LvalueRef::bind(&raw const (*v)),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    return false;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Throws_69 {
    __empty: EmptyObject,
}
impl Throws_69 {
    pub unsafe fn to_std_shared_ptr_int_(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_shared_ptr_int_,
    ) {
        let this = this.as_ptr() as *const Throws_69;
        ::libcc2rs::throw_unsafe(
            Box::leak(Box::new(1)) as *mut i32,
            "int",
            [("i", |__p| Box::new(__p))],
        );
        panic!("ub: non-void function does not return a value")
    }
}
pub unsafe fn copies_145(v: LvalueRef<std_variant_int__std_function_int_____>) -> i32 {
    let v = v.as_ptr() as *mut std_variant_int__std_function_int_____;
    let mut t: ThrowOnCopy_2 = <ThrowOnCopy_2>::default();
    match ::libcc2rs::catch::<()>(&["i"], || unsafe {
        std_variant_int__std_function_int_____::emplace_12_1_struct_ThrowOnCopy_ref_0(
            LvalueRef::bind(&raw mut (*v)),
            LvalueRef::bind(&mut t),
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut i32>("i") {
                let mut i: i32 = *__thrown;
                return i;
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    return 0;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(
    CppRecord,
    TriviallyDefaultConstructible,
    Destructible,
    TriviallyDestructible,
    Memberwise,
    MoveAssignable,
)]
#[memberwise(copy_assign)]
pub struct ThrowOnCopy_2 {
    __empty: EmptyObject,
}
impl ThrowOnCopy_2 {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<ThrowOnCopy_2>>) {
        let _a0 = _a0.as_ptr() as *const ThrowOnCopy_2;
        ::libcc2rs::throw_unsafe(
            Box::leak(Box::new(2)) as *mut i32,
            "int",
            [("i", |__p| Box::new(__p))],
        );
    }
    pub unsafe fn operator_call(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut ThrowOnCopy_2;
        return 1;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Counted {
    pub i: i32,
}
impl Counted {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).i).write(0);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut live_146)).prefix_inc();
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Counted>>) {
        let _a0 = _a0.as_ptr() as *const Counted;
        (&raw mut (*this).i).write(0);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut live_146)).prefix_inc();
    }
}
impl Destructible for Counted {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Counted;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut live_146)).prefix_dec();
    }
}
pub static mut live_146: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn same_147(f: LvalueRef<std_function_int____>, obj: LvalueRef<Fn_>) -> bool {
    let f = f.as_ptr() as *mut std_function_int____;
    let obj = obj.as_ptr() as *mut Fn_;
    let mut p: *mut *mut Fn_ =
        std_function_int____::target_15_class_std_reference_wrapper_struct_Fn_(LvalueRef::bind(
            &raw mut (*f),
        ));
    return (!(p).is_null()) && ((*(p).cast_const()) == (obj));
}
pub unsafe fn same_148(f: LvalueRef<std_function_int____>, obj: LvalueRef<Const<Fn_>>) -> bool {
    let f = f.as_ptr() as *mut std_function_int____;
    let obj = obj.as_ptr() as *const Fn_;
    let mut p: *mut *mut Fn_ =
        std_function_int____::target_15_class_std_reference_wrapper_const_struct_Fn_(
            LvalueRef::bind(&raw mut (*f)),
        );
    return (!(p).is_null()) && (((*(p).cast_const()).cast_const()) == (obj));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Fn_ {
    __empty: EmptyObject,
}
impl Fn_ {
    pub unsafe fn operator_call_1(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const Fn_;
        return 42;
    }
    pub unsafe fn operator_call_2(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut Fn_;
        return 17;
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut i: i32 = 5;
    object!(f, Fancy::constructor_1(&mut i as *mut i32));
    object!(a, Arrow::constructor_1(&mut i as *mut i32));
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        *to_address_149(LvalueRef::bind(&f)),
        *to_address_150(LvalueRef::bind(&a)),
    );
    object!(o, std_optional_NoCopy_::constructor_1());
    object!(q, std_optional_NoCopy_::constructor_1());
    std_optional_NoCopy_::emplace_18(LvalueRef::bind(&raw mut o));
    std_optional_NoCopy_::emplace_18(LvalueRef::bind(&raw mut q));
    (*std_optional_NoCopy_::operator_arrow_23(LvalueRef::bind(&raw mut o))).v = 4;
    assign!(q = RvalueRef(o));
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (*std_optional_NoCopy_::operator_arrow_23(LvalueRef::bind(&raw mut q))).v,
    );
    {
        object!(c, Compose_NonTrivial_::constructor_1());
        {
            temporary!(__tmp_3: i32 = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_3 = 3);
                std_variant_NonTrivial__int_::operator_assign_11_int_0_1_0(
                    LvalueRef::bind(&raw mut c.v),
                    RvalueRef::bind(&mut __tmp_3),
                )
            }
        };
        {
            temporary!(__tmp_4: NonTrivial = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_4, NonTrivial::constructor_2(&raw mut __tmp_4, 8));
                std_variant_NonTrivial__int_::operator_assign_11_struct_NonTrivial_0_0_0(
                    LvalueRef::bind(&raw mut c.v),
                    RvalueRef::bind(&mut __tmp_4),
                )
            }
        };
        libc::printf(
            c"%d %d\n".as_ptr() as *const libc::c_char,
            (*((get_142(LvalueRef::bind(&mut c.v))).as_ptr() as *mut NonTrivial)).x,
            c.__base.x,
        );
    }
    object!(v, std_variant_int__Counted__std_shared_ptr_int__, |v| {
        temporary!(__tmp_5: i32 = ZeroInitialization::zero_init());
        std_variant_int__Counted__std_shared_ptr_int__::constructor_4_1(
            v,
            RvalueRef::bind(temporary!(__tmp_5 = 3)),
        )
    });
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        bad_144(LvalueRef::bind(&mut v)) as i32,
    );
    object!(w, std_variant_int__std_function_int_____, |w| {
        temporary!(__tmp_6: i32 = ZeroInitialization::zero_init());
        std_variant_int__std_function_int_____::constructor_4_1(
            w,
            RvalueRef::bind(temporary!(__tmp_6 = 4)),
        )
    });
    libc::printf(
        c"%d %zu\n".as_ptr() as *const libc::c_char,
        copies_145(LvalueRef::bind(&mut w)),
        (std_variant_int__std_function_int_____::index(LvalueRef::bind(&raw const w)))
            .wrapping_add(1_usize),
    );
    let mut x: Fn_ = <Fn_>::default();
    let y: *const Fn_ = &x;
    object!(g, std_function_int____, |g| {
        temporary!(__tmp_7: *mut Fn_ = ZeroInitialization::zero_init());
        std_function_int____::constructor_5_1(
            g,
            RvalueRef::bind(temporary!(__tmp_7 = ref_151(LvalueRef::bind(&mut x),))),
        )
    });
    object!(h, std_function_int____, |h| {
        temporary!(__tmp_8: *mut Fn_ = ZeroInitialization::zero_init());
        std_function_int____::constructor_5_2(
            h,
            RvalueRef::bind(temporary!(__tmp_8 = cref_152(LvalueRef::bind(&x),))),
        )
    });
    libc::printf(
        c"%d %d %d %d %d\n".as_ptr() as *const libc::c_char,
        std_function_int____::operator_call(LvalueRef::bind(&raw const g)),
        std_function_int____::operator_call(LvalueRef::bind(&raw const h)),
        same_147(LvalueRef::bind(&mut g), LvalueRef::bind(&mut x)) as i32,
        same_148(LvalueRef::bind(&mut h), LvalueRef::bind(y)) as i32,
        same_147(LvalueRef::bind(&mut h), LvalueRef::bind(&mut x)) as i32,
    );
    0
}
pub unsafe fn ref_151(object: LvalueRef<Fn_>) -> *mut Fn_ {
    let object = object.as_ptr() as *mut Fn_;
    return (object).bind_lvalue().as_ptr();
}
pub unsafe fn cref_152(object: LvalueRef<Const<Fn_>>) -> *mut Fn_ {
    let object = object.as_ptr() as *const Fn_;
    return (object).bind_lvalue_const().as_ptr() as *mut Fn_;
}
pub unsafe fn reference_wrapper_operator_Call_5(wrapper: LvalueRef<Const<*mut Fn_>>) -> i32 {
    let wrapper = wrapper.as_ptr() as *const *mut Fn_;
    return __invoke_0(LvalueRef::bind(*wrapper));
}
pub unsafe fn reference_wrapper_operator_Call_6(wrapper: LvalueRef<Const<*mut Fn_>>) -> i32 {
    let wrapper = wrapper.as_ptr() as *const *mut Fn_;
    return __invoke_1(LvalueRef::bind((*wrapper).cast_const()));
}
pub unsafe fn to_address_153(mut p: *mut i32) -> *mut i32 {
    return p;
}
pub unsafe fn to_address_149(p: LvalueRef<Const<Fancy>>) -> *mut i32 {
    let p = p.as_ptr() as *const Fancy;
    {
        return std_pointer_traits_Fancy_::to_address(LvalueRef::bind(p));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn to_address_150(p: LvalueRef<Const<Arrow>>) -> *mut i32 {
    let p = p.as_ptr() as *const Arrow;
    {
        return to_address_153(Arrow::operator_arrow(LvalueRef::bind(&raw const (*p))));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn raw_address_154(object: LvalueRef<NoCopy>) -> *mut ::libc::c_void {
    let object = object.as_ptr() as *mut NoCopy;
    return ((object) as *const ::libc::c_void).cast_mut();
}
pub unsafe fn raw_address_155(object: LvalueRef<i32>) -> *mut ::libc::c_void {
    let object = object.as_ptr() as *mut i32;
    return ((object) as *const ::libc::c_void).cast_mut();
}
pub unsafe fn raw_address_156(object: LvalueRef<NonTrivial>) -> *mut ::libc::c_void {
    let object = object.as_ptr() as *mut NonTrivial;
    return ((object) as *const ::libc::c_void).cast_mut();
}
pub unsafe fn raw_address_157(object: LvalueRef<std_shared_ptr_int_>) -> *mut ::libc::c_void {
    let object = object.as_ptr() as *mut std_shared_ptr_int_;
    return ((object) as *const ::libc::c_void).cast_mut();
}
pub unsafe fn raw_address_158(object: LvalueRef<std_function_int____>) -> *mut ::libc::c_void {
    let object = object.as_ptr() as *mut std_function_int____;
    return ((object) as *const ::libc::c_void).cast_mut();
}
pub unsafe fn raw_address_159(
    object: LvalueRef<std___cpp2rust_union_false__NonTrivial__int_>,
) -> *mut ::libc::c_void {
    let object = object.as_ptr() as *mut std___cpp2rust_union_false__NonTrivial__int_;
    return ((object) as *const ::libc::c_void).cast_mut();
}
pub unsafe fn raw_address_160(
    object: LvalueRef<std___cpp2rust_union_false__int__Counted__std_shared_ptr_int__>,
) -> *mut ::libc::c_void {
    let object =
        object.as_ptr() as *mut std___cpp2rust_union_false__int__Counted__std_shared_ptr_int__;
    return ((object) as *const ::libc::c_void).cast_mut();
}
pub unsafe fn raw_address_161(
    object: LvalueRef<std___cpp2rust_union_false__int__std_function_int_____>,
) -> *mut ::libc::c_void {
    let object = object.as_ptr() as *mut std___cpp2rust_union_false__int__std_function_int_____;
    return ((object) as *const ::libc::c_void).cast_mut();
}
pub unsafe fn construct_at_11(mut location: *mut NoCopy) -> *mut NoCopy {
    {
        return {
            let __p: *mut NoCopy = (raw_address_154(LvalueRef::bind(&mut (*location)))).cast();
            (__p).write(<NoCopy>::default());
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn construct_at_13(mut location: *mut NoCopy, args: RvalueRef<NoCopy>) -> *mut NoCopy {
    let args = args.as_ptr() as *mut NoCopy;
    {
        return {
            let __p: *mut NoCopy = (raw_address_154(LvalueRef::bind(&mut (*location)))).cast();
            NoCopy::constructor_3(__p, RvalueRef::bind(args));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn construct_at_15(mut location: *mut i32, args: RvalueRef<i32>) -> *mut i32 {
    let args = args.as_ptr() as *mut i32;
    {
        return {
            let __p: *mut i32 = (raw_address_155(LvalueRef::bind(&mut (*location)))).cast();
            (__p).write(*args);
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn construct_at_17(
    mut location: *mut NonTrivial,
    args: RvalueRef<NonTrivial>,
) -> *mut NonTrivial {
    let args = args.as_ptr() as *mut NonTrivial;
    {
        return {
            let __p: *mut NonTrivial = (raw_address_156(LvalueRef::bind(&mut (*location)))).cast();
            (__p).write((*args).clone());
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn construct_at_19(
    mut location: *mut std_shared_ptr_int_,
    args: RvalueRef<std_shared_ptr_int_>,
) -> *mut std_shared_ptr_int_ {
    let args = args.as_ptr() as *mut std_shared_ptr_int_;
    {
        return {
            let __p: *mut std_shared_ptr_int_ =
                (raw_address_157(LvalueRef::bind(&mut (*location)))).cast();
            std_shared_ptr_int_::constructor_12(__p, RvalueRef::bind(args));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn construct_at_21(
    mut location: *mut std_function_int____,
    args: RvalueRef<std_function_int____>,
) -> *mut std_function_int____ {
    let args = args.as_ptr() as *mut std_function_int____;
    {
        return {
            let __p: *mut std_function_int____ =
                (raw_address_158(LvalueRef::bind(&mut (*location)))).cast();
            std_function_int____::constructor_4(__p, RvalueRef::bind(args));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn construct_at_162(
    mut location: *mut std___cpp2rust_union_false__NonTrivial__int_,
    args_1: LvalueRef<Const<std_in_place_index_t_1_>>,
    args_2: RvalueRef<i32>,
) -> *mut std___cpp2rust_union_false__NonTrivial__int_ {
    let args_1 = args_1.as_ptr() as *const std_in_place_index_t_1_;
    let args_2 = args_2.as_ptr() as *mut i32;
    {
        return {
            let __p: *mut std___cpp2rust_union_false__NonTrivial__int_ =
                (raw_address_159(LvalueRef::bind(&mut (*location)))).cast();
            std___cpp2rust_union_false__NonTrivial__int_::construct_4(
                __p,
                *args_1,
                RvalueRef::bind(args_2),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn construct_at_163(
    mut location: *mut std___cpp2rust_union_false__NonTrivial__int_,
    args_1: LvalueRef<Const<std_in_place_index_t_0_>>,
    args_2: RvalueRef<NonTrivial>,
) -> *mut std___cpp2rust_union_false__NonTrivial__int_ {
    let args_1 = args_1.as_ptr() as *const std_in_place_index_t_0_;
    let args_2 = args_2.as_ptr() as *mut NonTrivial;
    {
        return {
            let __p: *mut std___cpp2rust_union_false__NonTrivial__int_ =
                (raw_address_159(LvalueRef::bind(&mut (*location)))).cast();
            std___cpp2rust_union_false__NonTrivial__int_::construct_2(
                __p,
                *args_1,
                RvalueRef::bind(args_2),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn construct_at_164(
    mut location: *mut std___cpp2rust_union_false__int__Counted__std_shared_ptr_int__,
    args_1: LvalueRef<Const<std_in_place_index_t_2_>>,
    args_2: RvalueRef<std_shared_ptr_int_>,
) -> *mut std___cpp2rust_union_false__int__Counted__std_shared_ptr_int__ {
    let args_1 = args_1.as_ptr() as *const std_in_place_index_t_2_;
    let args_2 = args_2.as_ptr() as *mut std_shared_ptr_int_;
    {
        return {
            let __p: *mut std___cpp2rust_union_false__int__Counted__std_shared_ptr_int__ =
                (raw_address_160(LvalueRef::bind(&mut (*location)))).cast();
            std___cpp2rust_union_false__int__Counted__std_shared_ptr_int__::construct_2(
                __p,
                *args_1,
                RvalueRef::bind(args_2),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn construct_at_165(
    mut location: *mut std___cpp2rust_union_false__int__std_function_int_____,
    args_1: LvalueRef<Const<std_in_place_index_t_1_>>,
    args_2: RvalueRef<std_function_int____>,
) -> *mut std___cpp2rust_union_false__int__std_function_int_____ {
    let args_1 = args_1.as_ptr() as *const std_in_place_index_t_1_;
    let args_2 = args_2.as_ptr() as *mut std_function_int____;
    {
        return {
            let __p: *mut std___cpp2rust_union_false__int__std_function_int_____ =
                (raw_address_161(LvalueRef::bind(&mut (*location)))).cast();
            std___cpp2rust_union_false__int__std_function_int_____::construct_2(
                __p,
                *args_1,
                RvalueRef::bind(args_2),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn construct_at_23(
    mut location: *mut NonTrivial,
    args: LvalueRef<Const<NonTrivial>>,
) -> *mut NonTrivial {
    let args = args.as_ptr() as *const NonTrivial;
    {
        return {
            let __p: *mut NonTrivial = (raw_address_156(LvalueRef::bind(&mut (*location)))).cast();
            (__p).write((*args).clone());
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn construct_at_25(mut location: *mut i32, args: LvalueRef<Const<i32>>) -> *mut i32 {
    let args = args.as_ptr() as *const i32;
    {
        return {
            let __p: *mut i32 = (raw_address_155(LvalueRef::bind(&mut (*location)))).cast();
            (__p).write(*args);
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn construct_at_166(
    mut location: *mut std___cpp2rust_union_false__NonTrivial__int_,
    args_1: LvalueRef<Const<std_in_place_index_t_0_>>,
    args_2: LvalueRef<Const<NonTrivial>>,
) -> *mut std___cpp2rust_union_false__NonTrivial__int_ {
    let args_1 = args_1.as_ptr() as *const std_in_place_index_t_0_;
    let args_2 = args_2.as_ptr() as *const NonTrivial;
    {
        return {
            let __p: *mut std___cpp2rust_union_false__NonTrivial__int_ =
                (raw_address_159(LvalueRef::bind(&mut (*location)))).cast();
            std___cpp2rust_union_false__NonTrivial__int_::construct_3(
                __p,
                *args_1,
                LvalueRef::bind(args_2),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn construct_at_167(
    mut location: *mut std___cpp2rust_union_false__NonTrivial__int_,
    args_1: LvalueRef<Const<std_in_place_index_t_1_>>,
    args_2: LvalueRef<Const<i32>>,
) -> *mut std___cpp2rust_union_false__NonTrivial__int_ {
    let args_1 = args_1.as_ptr() as *const std_in_place_index_t_1_;
    let args_2 = args_2.as_ptr() as *const i32;
    {
        return {
            let __p: *mut std___cpp2rust_union_false__NonTrivial__int_ =
                (raw_address_159(LvalueRef::bind(&mut (*location)))).cast();
            std___cpp2rust_union_false__NonTrivial__int_::construct_5(
                __p,
                *args_1,
                LvalueRef::bind(args_2),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn type_info_of_4(mut name: *const libc::c_char) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        throwing___throw_bad_typeid_170();
    }
    {
        let mut node: *mut Node_168 = *std::cell::LazyCell::force_mut(&mut *&raw mut first_169);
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
    (*std::cell::LazyCell::force_mut(&mut *&raw mut first_169)) = {
        let __p: *mut Node_168 = Box::leak(Box::new(<Node_168>::zero_init()));
        {
            std_type_info::constructor_1(&raw mut (*__p).info, name);
            (&raw mut (*__p).next).write(*std::cell::LazyCell::force_mut(&mut *&raw mut first_169));
        };
        __p
    };
    return LvalueRef::bind(&(*(*std::cell::LazyCell::force_mut(&mut *&raw mut first_169))).info);
}
pub unsafe fn throwing___throw_bad_typeid_170() {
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
pub unsafe fn throwing___throw_bad_function_call_3() {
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
pub unsafe fn throwing___throw_bad_variant_access_143() {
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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Node_168 {
    pub info: std_type_info,
    pub next: *mut Node_168,
}
static mut first_169: std::cell::LazyCell<*mut Node_168> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
impl CopyAssignable for std_variant_int__Counted__std_shared_ptr_int__ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_variant_int__Counted__std_shared_ptr_int__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_variant_int__Counted__std_shared_ptr_int__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_variant_int__Counted__std_shared_ptr_int__::move_assign is never defined")
    }
}
impl CopyAssignable for std_variant_int__std_function_int_____ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_variant_int__std_function_int_____::copy_assign is never defined")
    }
}
impl MoveAssignable for std_variant_int__std_function_int_____ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_variant_int__std_function_int_____::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_index_7);
    std::cell::LazyCell::force(&*&raw const in_place_index_8);
    std::cell::LazyCell::force(&*&raw const in_place_index_9);
    std::cell::LazyCell::force(&*&raw const trivial__27);
    std::cell::LazyCell::force(&*&raw const cpp2rust_is_trivial_optional_28);
    std::cell::LazyCell::force(&*&raw const variant_npos_34);
    std::cell::LazyCell::force(&*&raw const __trivial_35);
    std::cell::LazyCell::force(&*&raw const __copies_38);
    std::cell::LazyCell::force(&*&raw const __moves_41);
    std::cell::LazyCell::force(&*&raw const __copy_assigns_44);
    std::cell::LazyCell::force(&*&raw const __move_assigns_47);
    std::cell::LazyCell::force(&*&raw const __trivial_54);
    std::cell::LazyCell::force(&*&raw const __copies_57);
    std::cell::LazyCell::force(&*&raw const __moves_60);
    std::cell::LazyCell::force(&*&raw const __copy_assigns_63);
    std::cell::LazyCell::force(&*&raw const __move_assigns_66);
    std::cell::LazyCell::force(&*&raw const __trivial_71);
    std::cell::LazyCell::force(&*&raw const __copies_73);
    std::cell::LazyCell::force(&*&raw const __moves_75);
    std::cell::LazyCell::force(&*&raw const __copy_assigns_77);
    std::cell::LazyCell::force(&*&raw const __move_assigns_79);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_moves_into_variant_85);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_moves_into_variant_87);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_moves_into_variant_88);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_moves_into_variant_90);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_made_first_92);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_made_first_96);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_made_first_100);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_made_first_104);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_trivial_alternative_37);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_trivial_alternative_36);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_trivial_alternative_56);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_trivial_alternative_55);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_trivial_alternative_72);
    std::cell::LazyCell::force(&*&raw const live_146);
}
