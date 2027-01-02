#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn __cpp2rust_invoke_memfun_ref_0(
    f: LvalueRef<Const<MemberFunctionPointer<Option<unsafe fn(LvalueRef<X>, i32) -> i32>>>>,
    object: LvalueRef<X>,
    args: RvalueRef<i32>,
) -> i32 {
    let f = f.as_ptr() as *const MemberFunctionPointer<Option<unsafe fn(LvalueRef<X>, i32) -> i32>>;
    let object = object.as_ptr() as *mut X;
    let args = args.as_ptr() as *mut i32;
    return (*f).call(LvalueRef::bind(object), *args);
}
pub unsafe fn __cpp2rust_invoke_memfun_ref_1(
    f: LvalueRef<Const<MemberFunctionPointer<Option<unsafe fn(LvalueRef<X>, i32) -> i32>>>>,
    object: LvalueRef<X>,
    args: RvalueRef<i32>,
) -> i32 {
    let f = f.as_ptr() as *const MemberFunctionPointer<Option<unsafe fn(LvalueRef<X>, i32) -> i32>>;
    let object = object.as_ptr() as *mut X;
    let args = args.as_ptr() as *mut i32;
    return (*f).call(LvalueRef::bind(object), *args);
}
pub unsafe fn __cpp2rust_invoke_memfun_ref_2(
    f: LvalueRef<Const<MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>, i32) -> i32>>>>,
    object: LvalueRef<Volatile<X>>,
    args: RvalueRef<i32>,
) -> i32 {
    let f = f.as_ptr()
        as *const MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>, i32) -> i32>>;
    let object = object.as_ptr() as *mut X;
    let args = args.as_ptr() as *mut i32;
    return (*f).call(LvalueRef::bind(object), *args);
}
pub unsafe fn __cpp2rust_invoke_memfun_ref_3(
    f: LvalueRef<Const<MemberFunctionPointer<Option<unsafe fn(LvalueRef<X>, i32) -> i32>>>>,
    object: LvalueRef<Volatile<X>>,
    args: RvalueRef<i32>,
) -> i32 {
    let f = f.as_ptr() as *const MemberFunctionPointer<Option<unsafe fn(LvalueRef<X>, i32) -> i32>>;
    let object = object.as_ptr() as *mut X;
    let args = args.as_ptr() as *mut i32;
    return (*f).call(LvalueRef::bind(object), *args);
}
pub unsafe fn __cpp2rust_invoke_memfun_ref_4(
    f: LvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<X>, i32) -> i32>>>,
    object: LvalueRef<X>,
    args: RvalueRef<i32>,
) -> i32 {
    let f = f.as_ptr() as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<X>, i32) -> i32>>;
    let object = object.as_ptr() as *mut X;
    let args = args.as_ptr() as *mut i32;
    return (*f).call(LvalueRef::bind(object), *args);
}
pub unsafe fn __invoke_5(
    f: LvalueRef<Const<MemberFunctionPointer<Option<unsafe fn(LvalueRef<X>, i32) -> i32>>>>,
    args_1: LvalueRef<X>,
    args_2: RvalueRef<i32>,
) -> i32 {
    let f = f.as_ptr() as *const MemberFunctionPointer<Option<unsafe fn(LvalueRef<X>, i32) -> i32>>;
    let args_1 = args_1.as_ptr() as *mut X;
    let args_2 = args_2.as_ptr() as *mut i32;
    {
        {
            return __cpp2rust_invoke_memfun_ref_0(
                LvalueRef::bind(f),
                LvalueRef::bind(args_1),
                RvalueRef::bind(args_2),
            );
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_6(
    f: LvalueRef<Const<MemberFunctionPointer<Option<unsafe fn(LvalueRef<X>, i32) -> i32>>>>,
    args_1: LvalueRef<X>,
    args_2: RvalueRef<i32>,
) -> i32 {
    let f = f.as_ptr() as *const MemberFunctionPointer<Option<unsafe fn(LvalueRef<X>, i32) -> i32>>;
    let args_1 = args_1.as_ptr() as *mut X;
    let args_2 = args_2.as_ptr() as *mut i32;
    {
        {
            return __cpp2rust_invoke_memfun_ref_1(
                LvalueRef::bind(f),
                LvalueRef::bind(args_1),
                RvalueRef::bind(args_2),
            );
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_7(
    f: LvalueRef<Const<MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>, i32) -> i32>>>>,
    args_1: LvalueRef<Volatile<X>>,
    args_2: RvalueRef<i32>,
) -> i32 {
    let f = f.as_ptr()
        as *const MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>, i32) -> i32>>;
    let args_1 = args_1.as_ptr() as *mut X;
    let args_2 = args_2.as_ptr() as *mut i32;
    {
        {
            return __cpp2rust_invoke_memfun_ref_2(
                LvalueRef::bind(f),
                LvalueRef::bind(args_1),
                RvalueRef::bind(args_2),
            );
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_8(
    f: LvalueRef<Const<MemberFunctionPointer<Option<unsafe fn(LvalueRef<X>, i32) -> i32>>>>,
    args_1: LvalueRef<Volatile<X>>,
    args_2: RvalueRef<i32>,
) -> i32 {
    let f = f.as_ptr() as *const MemberFunctionPointer<Option<unsafe fn(LvalueRef<X>, i32) -> i32>>;
    let args_1 = args_1.as_ptr() as *mut X;
    let args_2 = args_2.as_ptr() as *mut i32;
    {
        {
            return __cpp2rust_invoke_memfun_ref_3(
                LvalueRef::bind(f),
                LvalueRef::bind(args_1),
                RvalueRef::bind(args_2),
            );
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_9(
    f: LvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<X>, i32) -> i32>>>,
    args_1: LvalueRef<X>,
    args_2: RvalueRef<i32>,
) -> i32 {
    let f = f.as_ptr() as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<X>, i32) -> i32>>;
    let args_1 = args_1.as_ptr() as *mut X;
    let args_2 = args_2.as_ptr() as *mut i32;
    {
        {
            return __cpp2rust_invoke_memfun_ref_4(
                LvalueRef::bind(f),
                LvalueRef::bind(args_1),
                RvalueRef::bind(args_2),
            );
        }
    }
    panic!("ub: non-void function does not return a value")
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
impl std_function_int__X_ref__int__ {
    pub unsafe fn constructor_5_1(
        this: *mut Self,
        f: RvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<X>, i32) -> i32>>>,
    ) {
        let f =
            f.as_ptr() as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<X>, i32) -> i32>>;
        (&raw mut (*this).callable_).write(
            std_function_int__X_ref__int__::make_17_int__X_ptr__int__volatile(RvalueRef::bind(f)),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_function_int__X_ref__int__ {
    callable_: *mut std___cpp2rust_callable_base_int__X_ref__int_,
}
impl std_function_int__X_ref__int__ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        args_0: LvalueRef<X>,
        mut args_1: i32,
    ) -> i32 {
        let this = this.as_ptr() as *const std_function_int__X_ref__int__;
        let args_0 = args_0.as_ptr() as *mut X;
        if ((*this).callable_).is_null() {
            std::process::abort();
        }
        return std___cpp2rust_callable_base_int__X_ref__int_::call_virtual(
            LvalueRef::bind(&raw mut (*(*this).callable_)),
            LvalueRef::bind(args_0),
            args_1,
        );
    }
    unsafe fn make_17_int__X_ptr__int__volatile(
        f: RvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<X>, i32) -> i32>>>,
    ) -> *mut std___cpp2rust_callable_base_int__X_ref__int_ {
        let f =
            f.as_ptr() as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<X>, i32) -> i32>>;
        {
            if (*f).is_null() {
                return std::ptr::null_mut();
            }
        }
        return base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_  = Box::leak(Box::new(<std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_ >::zero_init()));
                std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_::constructor_2(
                    __p,
                    RvalueRef::bind(f),
                );
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_int__X_ref__int_;
    }
}
impl Destructible for std_function_int__X_ref__int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_function_int__X_ref__int__;
        {
            let __p = (*this).callable_;
            if !__p.is_null() {
                let __p = __p as *mut std___cpp2rust_callable_base_int__X_ref__int_;
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std___cpp2rust_callable_base_int__X_ref__int_ {
    pub __vptr: VPtr<std___cpp2rust_callable_base_int__X_ref__int__VTable>,
}
pub struct std___cpp2rust_callable_base_int__X_ref__int__VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(
        *mut std___cpp2rust_callable_base_int__X_ref__int_,
        ::std::any::TypeId,
    ) -> *mut (),
    pub __delete: unsafe fn(*mut std___cpp2rust_callable_base_int__X_ref__int_),
    pub __destroy: unsafe fn(*mut std___cpp2rust_callable_base_int__X_ref__int_),
    pub call: unsafe fn(
        LvalueRef<std___cpp2rust_callable_base_int__X_ref__int_>,
        LvalueRef<X>,
        i32,
    ) -> i32,
    pub clone: unsafe fn(
        LvalueRef<Const<std___cpp2rust_callable_base_int__X_ref__int_>>,
    ) -> *mut std___cpp2rust_callable_base_int__X_ref__int_,
    pub type_: unsafe fn(
        LvalueRef<Const<std___cpp2rust_callable_base_int__X_ref__int_>>,
    ) -> LvalueRef<Const<std_type_info>>,
}
impl std___cpp2rust_callable_base_int__X_ref__int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__X_ref__int__VTable =
        std___cpp2rust_callable_base_int__X_ref__int__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_base_int__X_ref__int_>(
                c"St24__cpp2rust_callable_baseIiJR1XiEE",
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
            call: |__this, __a0, __a1| pure_virtual_call(),
            clone: |__this| pure_virtual_call(),
            type_: |__this| pure_virtual_call(),
        };
    pub unsafe fn call_virtual(
        this: LvalueRef<std___cpp2rust_callable_base_int__X_ref__int_>,
        __a0: LvalueRef<X>,
        __a1: i32,
    ) -> i32 {
        let __f = (*(this.as_ptr() as *mut std___cpp2rust_callable_base_int__X_ref__int_))
            .__vptr
            .get()
            .call;
        __f(this, __a0, __a1)
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_int__X_ref__int_>>,
    ) -> *mut std___cpp2rust_callable_base_int__X_ref__int_ {
        let __f = (*(this.as_ptr() as *const std___cpp2rust_callable_base_int__X_ref__int_))
            .__vptr
            .get()
            .clone;
        __f(this)
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_int__X_ref__int_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        let __f = (*(this.as_ptr() as *const std___cpp2rust_callable_base_int__X_ref__int_))
            .__vptr
            .get()
            .type_;
        __f(this)
    }
}
impl std___cpp2rust_callable_base_int__X_ref__int_ {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_callable_base_int__X_ref__int_) {
        let __p = __p as *mut std___cpp2rust_callable_base_int__X_ref__int_;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_int__X_ref__int_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_base_int__X_ref__int_>) {
        let __p = this.as_ptr() as *mut std___cpp2rust_callable_base_int__X_ref__int_;
        let __p = __p as *mut std___cpp2rust_callable_base_int__X_ref__int_;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_int__X_ref__int_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_callable_base_int__X_ref__int_>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___cpp2rust_callable_base_int__X_ref__int_;
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_int__X_ref__int_::__VTABLE_0,
        ));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_int__X_ref__int_::__VTABLE_0,
        ));
    }
}
impl Destructible for std___cpp2rust_callable_base_int__X_ref__int_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_callable_base_int__X_ref__int_;
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_int__X_ref__int_::__VTABLE_0,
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
pub struct std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_ {
    pub __base: std___cpp2rust_callable_base_int__X_ref__int_,
    f_: MemberFunctionPointer<Option<unsafe fn(LvalueRef<X>, i32) -> i32>>,
}
impl std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__X_ref__int__VTable =
        std___cpp2rust_callable_base_int__X_ref__int__VTable {
            __type: TypeInfo::of::<
                std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_,
            >(c"St19__cpp2rust_callableIM1XVFiiEiJRS0_iEE"),
            __cast: |__this, __type| unsafe {
                let __p = derived_ptr!(
                    __this,
                    std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_,
                    __base
                )
                    as *mut std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_;
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                if __type
                    == ::std::any::TypeId::of::<
                        std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_,
                    >()
                {
                    return __p.cast();
                }
                ::core::ptr::null_mut()
            },
            __delete: |__this| unsafe {
                let __p = derived_ptr!(
                    __this,
                    std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_,
                    __base
                )
                    as *mut std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_;
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p));
            },
            __destroy: |__this| unsafe {
                let __p = derived_ptr!(
                    __this,
                    std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_,
                    __base
                )
                    as *mut std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_;
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            call: |__this, __a0, __a1| unsafe {
                std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_::call(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std___cpp2rust_callable_base_int__X_ref__int_  , std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_, __base) as *mut std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_  ), __a0,__a1,)
            },
            clone: |__this| unsafe {
                std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_::clone(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *const std___cpp2rust_callable_base_int__X_ref__int_  , std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_, __base) as *const std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_  ), )
            },
            type_: |__this| unsafe {
                std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_::type_(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *const std___cpp2rust_callable_base_int__X_ref__int_  , std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_, __base) as *const std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_  ), )
            },
        };
    pub unsafe fn call_virtual(
        this: LvalueRef<std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_>,
        __a0: LvalueRef<X>,
        __a1: i32,
    ) -> i32 {
        std___cpp2rust_callable_base_int__X_ref__int_::call_virtual(
            LvalueRef::bind(base_ptr!(
                this.as_ptr()
                    as *mut std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_,
                __base
            )
                as *mut std___cpp2rust_callable_base_int__X_ref__int_),
            __a0,
            __a1,
        )
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_>>,
    ) -> *mut std___cpp2rust_callable_base_int__X_ref__int_ {
        std___cpp2rust_callable_base_int__X_ref__int_::clone_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr()
                as *const std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_,
            __base
        )
            as *const std___cpp2rust_callable_base_int__X_ref__int_))
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_int__X_ref__int_::type__virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr()
                as *const std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_,
            __base
        )
            as *const std___cpp2rust_callable_base_int__X_ref__int_))
    }
}
impl std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_ {
    unsafe fn delete_virtual(
        __p: *mut std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_,
    ) {
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__X_ref__int_;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_>,
    ) {
        let __p = this.as_ptr()
            as *mut std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_;
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__X_ref__int_;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        f: LvalueRef<Const<MemberFunctionPointer<Option<unsafe fn(LvalueRef<X>, i32) -> i32>>>>,
    ) {
        let f =
            f.as_ptr() as *const MemberFunctionPointer<Option<unsafe fn(LvalueRef<X>, i32) -> i32>>;
        std___cpp2rust_callable_base_int__X_ref__int_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write(*f);
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        f: RvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<X>, i32) -> i32>>>,
    ) {
        let f =
            f.as_ptr() as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<X>, i32) -> i32>>;
        std___cpp2rust_callable_base_int__X_ref__int_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write(*f);
    }
    pub unsafe fn call(this: LvalueRef<Self>, args_0: LvalueRef<X>, mut args_1: i32) -> i32 {
        let this = this.as_ptr()
            as *mut std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_;
        let args_0 = args_0.as_ptr() as *mut X;
        {
            return __invoke_9(
                LvalueRef::bind(&mut (*this).f_),
                LvalueRef::bind(args_0),
                RvalueRef::bind(&mut args_1),
            );
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn clone(
        this: LvalueRef<Const<Self>>,
    ) -> *mut std___cpp2rust_callable_base_int__X_ref__int_ {
        let this = this.as_ptr()
            as *const std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_;
        return base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_  = Box::leak(Box::new(<std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_ >::zero_init()));
                std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_::constructor_1(
                    __p,
                    LvalueRef::bind(&(*this).f_),
                );
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_int__X_ref__int_;
    }
    pub unsafe fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = this.as_ptr()
            as *const std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_;
        return LvalueRef::bind(
            (type_info_of_10(c"M1XVFiiE".as_ptr())).as_ptr() as *const std_type_info
        );
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_>>,
    ) {
        let _a0 = _a0.as_ptr()
            as *const std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_;
        std___cpp2rust_callable_base_int__X_ref__int_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*_a0).f_);
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_>,
    ) {
        let _a0 = _a0.as_ptr()
            as *mut std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_;
        std___cpp2rust_callable_base_int__X_ref__int_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*_a0).f_);
    }
}
pub static mut in_place_index_11: std::cell::LazyCell<std_in_place_index_t_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_0_>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_mem_fn_int__X_ptr__int__ {
    member_: MemberFunctionPointer<Option<unsafe fn(LvalueRef<X>, i32) -> i32>>,
}
impl std___cpp2rust_mem_fn_int__X_ptr__int__ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut member: MemberFunctionPointer<Option<unsafe fn(LvalueRef<X>, i32) -> i32>>,
    ) {
        (&raw mut (*this).member_).write(member);
    }
    pub unsafe fn operator_call_2_struct_X_ref_int(
        this: LvalueRef<Const<Self>>,
        args_0: LvalueRef<X>,
        args_1: RvalueRef<i32>,
    ) -> i32 {
        let this = this.as_ptr() as *const std___cpp2rust_mem_fn_int__X_ptr__int__;
        let args_0 = args_0.as_ptr() as *mut X;
        let args_1 = args_1.as_ptr() as *mut i32;
        return __invoke_5(
            LvalueRef::bind(&(*this).member_),
            LvalueRef::bind(args_0),
            RvalueRef::bind(args_1),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_mem_fn_int__X_ptr__int__volatile_ {
    member_: MemberFunctionPointer<Option<unsafe fn(LvalueRef<X>, i32) -> i32>>,
}
impl std___cpp2rust_mem_fn_int__X_ptr__int__volatile_ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut member: MemberFunctionPointer<Option<unsafe fn(LvalueRef<X>, i32) -> i32>>,
    ) {
        (&raw mut (*this).member_).write(member);
    }
    pub unsafe fn operator_call_2_struct_X_ref_int(
        this: LvalueRef<Const<Self>>,
        args_0: LvalueRef<X>,
        args_1: RvalueRef<i32>,
    ) -> i32 {
        let this = this.as_ptr() as *const std___cpp2rust_mem_fn_int__X_ptr__int__volatile_;
        let args_0 = args_0.as_ptr() as *mut X;
        let args_1 = args_1.as_ptr() as *mut i32;
        return __invoke_6(
            LvalueRef::bind(&(*this).member_),
            LvalueRef::bind(args_0),
            RvalueRef::bind(args_1),
        );
    }
    pub unsafe fn operator_call_2_volatile_struct_X_ref_int(
        this: LvalueRef<Const<Self>>,
        args_0: LvalueRef<Volatile<X>>,
        args_1: RvalueRef<i32>,
    ) -> i32 {
        let this = this.as_ptr() as *const std___cpp2rust_mem_fn_int__X_ptr__int__volatile_;
        let args_0 = args_0.as_ptr() as *mut X;
        let args_1 = args_1.as_ptr() as *mut i32;
        return __invoke_8(
            LvalueRef::bind(&(*this).member_),
            LvalueRef::bind(args_0),
            RvalueRef::bind(args_1),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_mem_fn_int__X_ptr__int__const_volatile_ {
    member_: MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>, i32) -> i32>>,
}
impl std___cpp2rust_mem_fn_int__X_ptr__int__const_volatile_ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut member: MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>, i32) -> i32>>,
    ) {
        (&raw mut (*this).member_).write(member);
    }
    pub unsafe fn operator_call_2_volatile_struct_X_ref_int(
        this: LvalueRef<Const<Self>>,
        args_0: LvalueRef<Volatile<X>>,
        args_1: RvalueRef<i32>,
    ) -> i32 {
        let this = this.as_ptr() as *const std___cpp2rust_mem_fn_int__X_ptr__int__const_volatile_;
        let args_0 = args_0.as_ptr() as *mut X;
        let args_1 = args_1.as_ptr() as *mut i32;
        return __invoke_7(
            LvalueRef::bind(&(*this).member_),
            LvalueRef::bind(args_0),
            RvalueRef::bind(args_1),
        );
    }
}
pub unsafe fn mem_fn_12(
    mut member: MemberFunctionPointer<Option<unsafe fn(LvalueRef<X>, i32) -> i32>>,
) -> std___cpp2rust_mem_fn_int__X_ptr__int__ {
    return {
        let mut __v: std___cpp2rust_mem_fn_int__X_ptr__int__ = ZeroInitialization::zero_init();
        std___cpp2rust_mem_fn_int__X_ptr__int__::constructor_1(&raw mut __v, member);
        __v
    };
}
pub unsafe fn mem_fn_13(
    mut member: MemberFunctionPointer<Option<unsafe fn(LvalueRef<X>, i32) -> i32>>,
) -> std___cpp2rust_mem_fn_int__X_ptr__int__volatile_ {
    return {
        let mut __v: std___cpp2rust_mem_fn_int__X_ptr__int__volatile_ =
            ZeroInitialization::zero_init();
        std___cpp2rust_mem_fn_int__X_ptr__int__volatile_::constructor_1(&raw mut __v, member);
        __v
    };
}
pub unsafe fn mem_fn_14(
    mut member: MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>, i32) -> i32>>,
) -> std___cpp2rust_mem_fn_int__X_ptr__int__const_volatile_ {
    return {
        let mut __v: std___cpp2rust_mem_fn_int__X_ptr__int__const_volatile_ =
            ZeroInitialization::zero_init();
        std___cpp2rust_mem_fn_int__X_ptr__int__const_volatile_::constructor_1(&raw mut __v, member);
        __v
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct X {
    pub n: i32,
}
impl X {
    pub unsafe fn func(this: LvalueRef<Self>, mut i: i32) -> i32 {
        let this = this.as_ptr() as *mut X;
        return (i) + ((*this).n);
    }
    pub unsafe fn func_v(this: LvalueRef<Self>, mut s: i32) -> i32 {
        let this = this.as_ptr() as *mut X;
        return (s) + (::libcc2rs::volatile_load_unsafe(&mut (*this).n));
    }
    pub unsafe fn func_cv(this: LvalueRef<Const<Self>>, mut d: i32) -> i32 {
        let this = this.as_ptr() as *const X;
        return (d) + (::libcc2rs::volatile_load_unsafe((&(*this).n as *const i32).cast_mut()));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for X {
    fn default() -> Self {
        unsafe { X { n: 2 } }
    }
}
pub unsafe fn call_15(
    c: LvalueRef<X>,
    mut f: MemberFunctionPointer<Option<unsafe fn(LvalueRef<X>, i32) -> i32>>,
    mut a: i32,
) -> i32 {
    let c = c.as_ptr() as *mut X;
    return f.call(LvalueRef::bind(c), a);
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut x: X = <X>::default();
    let mut vx: X = <X>::default();
    {
        temporary!(__tmp_4: std___cpp2rust_mem_fn_int__X_ptr__int__ = ZeroInitialization::zero_init());
        temporary!(__tmp_5: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_6: std___cpp2rust_mem_fn_int__X_ptr__int__volatile_ = ZeroInitialization::zero_init());
        temporary!(__tmp_7: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_8: std___cpp2rust_mem_fn_int__X_ptr__int__const_volatile_ = ZeroInitialization::zero_init());
        temporary!(__tmp_9: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_10: std___cpp2rust_mem_fn_int__X_ptr__int__volatile_ = ZeroInitialization::zero_init());
        temporary!(__tmp_11: i32 = ZeroInitialization::zero_init());
        {
            match (match (match ({
                let mut __tmp_3 = {
                    {
                        let __object = &(*(temporary!(
                            __tmp_4 = mem_fn_12(MemberFunctionPointer::new(Some(
                                X::func as unsafe fn(LvalueRef<X>, i32) -> i32
                            )),)
                        )));
                        temporary!(__tmp_5 = 1);
                        std___cpp2rust_mem_fn_int__X_ptr__int__::operator_call_2_struct_X_ref_int(
                            LvalueRef::bind(__object),
                            LvalueRef::bind(&mut x),
                            RvalueRef::bind(&mut __tmp_5),
                        )
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put(__tmp_3);
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream,)
            {
                (__tmp_2,) => {
                    (  * __tmp_2   ).put(   { let __object = & ( * (temporary!(__tmp_6 = mem_fn_13 ( MemberFunctionPointer::new ( Some(X::func_v as unsafe fn(LvalueRef<X >,i32 ,) -> i32 ) ) , ) ) ) ) ; temporary!(__tmp_7 = 2 ); std___cpp2rust_mem_fn_int__X_ptr__int__volatile_ :: operator_call_2_struct_X_ref_int ( LvalueRef::bind(__object) , LvalueRef ::bind ( & mut x ) , RvalueRef ::bind ( & mut __tmp_7 ) , ) }    );
                    &raw mut (*__tmp_2)
                }
            } as *mut Stream,)
            {
                (__tmp_1,) => {
                    (  * __tmp_1   ).put(   { let __object = & ( * (temporary!(__tmp_8 = mem_fn_14 ( MemberFunctionPointer::new ( Some(X::func_cv as unsafe fn(LvalueRef<Const<X >>,i32 ,) -> i32 ) ) , ) ) ) ) ; temporary!(__tmp_9 = 3 ); std___cpp2rust_mem_fn_int__X_ptr__int__const_volatile_ :: operator_call_2_volatile_struct_X_ref_int ( LvalueRef::bind(__object) , LvalueRef ::bind ( & mut vx ) , RvalueRef ::bind ( & mut __tmp_9 ) , ) }    );
                    &raw mut (*__tmp_1)
                }
            } as *mut Stream,)
            {
                (__tmp_0,) => {
                    (  * __tmp_0   ).put(   { let __object = & ( * (temporary!(__tmp_10 = mem_fn_13 ( MemberFunctionPointer::new ( Some(X::func_v as unsafe fn(LvalueRef<X >,i32 ,) -> i32 ) ) , ) ) ) ) ; temporary!(__tmp_11 = 4 ); std___cpp2rust_mem_fn_int__X_ptr__int__volatile_ :: operator_call_2_volatile_struct_X_ref_int ( LvalueRef::bind(__object) , LvalueRef ::bind ( & mut vx ) , RvalueRef ::bind ( & mut __tmp_11 ) , ) }    );
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        }
    };
    object!(f, std_function_int__X_ref__int__, |f| {
        temporary!(__tmp_12: MemberFunctionPointer< Option<unsafe fn(LvalueRef<X >,i32 ,) -> i32 > > = ZeroInitialization::zero_init());
        std_function_int__X_ref__int__::constructor_5_1(
            f,
            RvalueRef::bind(temporary!(
                __tmp_12 = MemberFunctionPointer::new(Some(
                    X::func_v as unsafe fn(LvalueRef<X>, i32) -> i32
                ))
            )),
        )
    });
    {
        match (match ({
            let mut __tmp_15 = {
                std_function_int__X_ref__int__::operator_call(
                    LvalueRef::bind(&raw const f),
                    LvalueRef::bind(&mut x),
                    5,
                )
            };
            {
                (*libcc2rs::cout_unsafe()).put(__tmp_15);
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream,)
        {
            (__tmp_14,) => {
                (*__tmp_14).put(call_15(
                    LvalueRef::bind(&mut x),
                    MemberFunctionPointer::new(Some(
                        X::func_v as unsafe fn(LvalueRef<X>, i32) -> i32,
                    )),
                    7,
                ));
                &raw mut (*__tmp_14)
            }
        } as *mut Stream,)
        {
            (__tmp_13,) => {
                (*__tmp_13).put(X::func_v(LvalueRef::bind(&raw mut vx), 8));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    0
}
pub unsafe fn type_info_of_10(mut name: *const libc::c_char) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        std::process::abort();
    }
    {
        let mut node: *mut Node_16 = *std::cell::LazyCell::force_mut(&mut *&raw mut first_17);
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
    (*std::cell::LazyCell::force_mut(&mut *&raw mut first_17)) = {
        let __p: *mut Node_16 = Box::leak(Box::new(<Node_16>::zero_init()));
        {
            std_type_info::constructor_1(&raw mut (*__p).info, name);
            (&raw mut (*__p).next).write(*std::cell::LazyCell::force_mut(&mut *&raw mut first_17));
        };
        __p
    };
    return LvalueRef::bind(&(*(*std::cell::LazyCell::force_mut(&mut *&raw mut first_17))).info);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Node_16 {
    pub info: std_type_info,
    pub next: *mut Node_16,
}
static mut first_17: std::cell::LazyCell<*mut Node_16> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
impl CopyAssignable for std_function_int__X_ref__int__ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_function_int__X_ref__int__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_function_int__X_ref__int__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_function_int__X_ref__int__::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_index_11);
}
