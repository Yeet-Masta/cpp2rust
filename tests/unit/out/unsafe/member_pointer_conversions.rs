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
    f: LvalueRef<
        Const<MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<Base>>, i32) -> i32>>>,
    >,
    object: LvalueRef<Base>,
    args: RvalueRef<i32>,
) -> i32 {
    let f = (f.as_ptr()
        as *const MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<Base>>, i32) -> i32>>);
    let object = (object.as_ptr() as *mut Base);
    let args = (args.as_ptr() as *mut i32);
    return (*f).call(LvalueRef::bind(object), (*args));
}
pub unsafe fn __cpp2rust_invoke_memfun_ref_1(
    f: LvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<Base>, i32) -> i32>>>,
    object: LvalueRef<Base>,
    args: RvalueRef<i32>,
) -> i32 {
    let f =
        (f.as_ptr() as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<Base>, i32) -> i32>>);
    let object = (object.as_ptr() as *mut Base);
    let args = (args.as_ptr() as *mut i32);
    return (*f).call(LvalueRef::bind(object), (*args));
}
pub unsafe fn __cpp2rust_invoke_memfun_deref_2(
    f: LvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<Base>, i32) -> i32>>>,
    object: LvalueRef<*mut Derived>,
    args: RvalueRef<i32>,
) -> i32 {
    let f =
        (f.as_ptr() as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<Base>, i32) -> i32>>);
    let object = (object.as_ptr() as *mut *mut Derived);
    let args = (args.as_ptr() as *mut i32);
    return (*f).call(LvalueRef::bind(&mut (*(*object)).__base_1), (*args));
}
pub unsafe fn __cpp2rust_invoke_memobj_ref_3(
    f: RvalueRef<DataMemberPointer>,
    object: LvalueRef<Derived>,
) -> LvalueRef<i32> {
    let f = (f.as_ptr() as *mut DataMemberPointer);
    let object = (object.as_ptr() as *mut Derived);
    return LvalueRef::bind(
        &mut (*(&mut (*object).__base_1 as *mut Base)
            .wrapping_byte_offset((*f).offset())
            .cast::<i32>()),
    );
}
pub unsafe fn __invoke_4(
    f: LvalueRef<
        Const<MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<Base>>, i32) -> i32>>>,
    >,
    args_1: LvalueRef<Base>,
    args_2: RvalueRef<i32>,
) -> i32 {
    let f = (f.as_ptr()
        as *const MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<Base>>, i32) -> i32>>);
    let args_1 = (args_1.as_ptr() as *mut Base);
    let args_2 = (args_2.as_ptr() as *mut i32);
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
pub unsafe fn __invoke_5(
    f: LvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<Base>, i32) -> i32>>>,
    args_1: LvalueRef<Base>,
    args_2: RvalueRef<i32>,
) -> i32 {
    let f =
        (f.as_ptr() as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<Base>, i32) -> i32>>);
    let args_1 = (args_1.as_ptr() as *mut Base);
    let args_2 = (args_2.as_ptr() as *mut i32);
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
pub unsafe fn __invoke_6(
    f: LvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<Base>, i32) -> i32>>>,
    args_1: LvalueRef<*mut Derived>,
    args_2: RvalueRef<i32>,
) -> i32 {
    let f =
        (f.as_ptr() as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<Base>, i32) -> i32>>);
    let args_1 = (args_1.as_ptr() as *mut *mut Derived);
    let args_2 = (args_2.as_ptr() as *mut i32);
    {
        {
            {
                return __cpp2rust_invoke_memfun_deref_2(
                    LvalueRef::bind(f),
                    LvalueRef::bind(args_1),
                    RvalueRef::bind(args_2),
                );
            }
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_7(
    f: RvalueRef<DataMemberPointer>,
    args: LvalueRef<Derived>,
) -> LvalueRef<i32> {
    let f = (f.as_ptr() as *mut DataMemberPointer);
    let args = (args.as_ptr() as *mut Derived);
    {
        {
            {
                {
                    return LvalueRef::bind(
                        ((__cpp2rust_invoke_memobj_ref_3(RvalueRef::bind(f), LvalueRef::bind(args)))
                            .as_ptr() as *mut i32),
                    );
                }
            }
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
impl std_function_int__Base_ref__int__ {
    pub unsafe fn constructor_5_1(
        this: *mut Self,
        f: RvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<Base>, i32) -> i32>>>,
    ) {
        let f = (f.as_ptr()
            as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<Base>, i32) -> i32>>);
        (&raw mut (*this).callable_).write(
            std_function_int__Base_ref__int__::make_17_int__Base_ptr__int_(RvalueRef::bind(f)),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_function_int__Base_ref__int__ {
    callable_: *mut std___cpp2rust_callable_base_int__Base_ref__int_,
}
impl std_function_int__Base_ref__int__ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        args_0: LvalueRef<Base>,
        mut args_1: i32,
    ) -> i32 {
        let this = (this.as_ptr() as *const std_function_int__Base_ref__int__);
        let args_0 = (args_0.as_ptr() as *mut Base);
        if ((*this).callable_).is_null() {
            std::process::abort();
        }
        return std___cpp2rust_callable_base_int__Base_ref__int_::call_virtual(
            LvalueRef::bind(&raw mut (*(*this).callable_)),
            LvalueRef::bind(args_0),
            args_1,
        );
    }
    unsafe fn make_17_int__Base_ptr__int_(
        f: RvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<Base>, i32) -> i32>>>,
    ) -> *mut std___cpp2rust_callable_base_int__Base_ref__int_ {
        let f = (f.as_ptr()
            as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<Base>, i32) -> i32>>);
        {
            if (*f).is_null() {
                return std::ptr::null_mut();
            }
        }
        return (base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_  = Box::leak(Box::new(<std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_ >::zero_init()));
                std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_::constructor_2(
                    __p,
                    RvalueRef::bind(f),
                );
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_int__Base_ref__int_);
    }
}
impl Destructible for std_function_int__Base_ref__int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_function_int__Base_ref__int__);
        {
            let __p = (*this).callable_;
            if !__p.is_null() {
                let __p = (__p as *mut std___cpp2rust_callable_base_int__Base_ref__int_);
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std___cpp2rust_callable_base_int__Base_ref__int_ {
    pub __vptr: VPtr<std___cpp2rust_callable_base_int__Base_ref__int__VTable>,
}
pub struct std___cpp2rust_callable_base_int__Base_ref__int__VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(
        *mut std___cpp2rust_callable_base_int__Base_ref__int_,
        ::std::any::TypeId,
    ) -> *mut (),
    pub __delete: unsafe fn(*mut std___cpp2rust_callable_base_int__Base_ref__int_),
    pub __destroy: unsafe fn(*mut std___cpp2rust_callable_base_int__Base_ref__int_),
    pub call: unsafe fn(
        LvalueRef<std___cpp2rust_callable_base_int__Base_ref__int_>,
        LvalueRef<Base>,
        i32,
    ) -> i32,
    pub clone: unsafe fn(
        LvalueRef<Const<std___cpp2rust_callable_base_int__Base_ref__int_>>,
    ) -> *mut std___cpp2rust_callable_base_int__Base_ref__int_,
    pub type_: unsafe fn(
        LvalueRef<Const<std___cpp2rust_callable_base_int__Base_ref__int_>>,
    ) -> LvalueRef<Const<std_type_info>>,
}
impl std___cpp2rust_callable_base_int__Base_ref__int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__Base_ref__int__VTable =
        std___cpp2rust_callable_base_int__Base_ref__int__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_base_int__Base_ref__int_>(
                c"St24__cpp2rust_callable_baseIiJR4BaseiEE",
            ),
            __cast: |__this, __type| unsafe {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                if __type
                    == ::std::any::TypeId::of::<std___cpp2rust_callable_base_int__Base_ref__int_>()
                {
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
        this: LvalueRef<std___cpp2rust_callable_base_int__Base_ref__int_>,
        __a0: LvalueRef<Base>,
        __a1: i32,
    ) -> i32 {
        let __f = (*(this.as_ptr() as *mut std___cpp2rust_callable_base_int__Base_ref__int_))
            .__vptr
            .get()
            .call;
        __f(this, __a0, __a1)
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_int__Base_ref__int_>>,
    ) -> *mut std___cpp2rust_callable_base_int__Base_ref__int_ {
        let __f = (*(this.as_ptr() as *const std___cpp2rust_callable_base_int__Base_ref__int_))
            .__vptr
            .get()
            .clone;
        __f(this)
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_int__Base_ref__int_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        let __f = (*(this.as_ptr() as *const std___cpp2rust_callable_base_int__Base_ref__int_))
            .__vptr
            .get()
            .type_;
        __f(this)
    }
}
impl Polymorphic for std___cpp2rust_callable_base_int__Base_ref__int_ {
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut std___cpp2rust_callable_base_int__Base_ref__int_,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut std___cpp2rust_callable_base_int__Base_ref__int_);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___cpp2rust_callable_base_int__Base_ref__int_ {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_callable_base_int__Base_ref__int_) {
        let __p = (__p as *mut std___cpp2rust_callable_base_int__Base_ref__int_);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_int__Base_ref__int_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_base_int__Base_ref__int_>) {
        let __p = (this.as_ptr() as *mut std___cpp2rust_callable_base_int__Base_ref__int_);
        let __p = (__p as *mut std___cpp2rust_callable_base_int__Base_ref__int_);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_int__Base_ref__int_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_callable_base_int__Base_ref__int_>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std___cpp2rust_callable_base_int__Base_ref__int_);
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_int__Base_ref__int_::__VTABLE_0,
        ));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_int__Base_ref__int_::__VTABLE_0,
        ));
    }
}
impl Destructible for std___cpp2rust_callable_base_int__Base_ref__int_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___cpp2rust_callable_base_int__Base_ref__int_);
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_int__Base_ref__int_::__VTABLE_0,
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
pub struct std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_ {
    pub __base: std___cpp2rust_callable_base_int__Base_ref__int_,
    f_: MemberFunctionPointer<Option<unsafe fn(LvalueRef<Base>, i32) -> i32>>,
}
impl std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__Base_ref__int__VTable =
        std___cpp2rust_callable_base_int__Base_ref__int__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_>(
                c"St19__cpp2rust_callableIM4BaseFiiEiJRS0_iEE",
            ),
            __cast: |__this, __type| unsafe {
                let __p = (derived_ptr!(
                    __this,
                    std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_,
                    __base
                )
                    as *mut std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_);
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                if __type
                    == ::std::any::TypeId::of::<
                        std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_,
                    >()
                {
                    return __p.cast();
                }
                if __type
                    == ::std::any::TypeId::of::<std___cpp2rust_callable_base_int__Base_ref__int_>()
                {
                    return (base_ptr!(__p, __base)
                        as *mut std___cpp2rust_callable_base_int__Base_ref__int_)
                        .cast();
                }
                ::core::ptr::null_mut()
            },
            __delete: |__this| unsafe {
                let __p = (derived_ptr!(
                    __this,
                    std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_,
                    __base
                )
                    as *mut std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_);
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p));
            },
            __destroy: |__this| unsafe {
                let __p = (derived_ptr!(
                    __this,
                    std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_,
                    __base
                )
                    as *mut std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_);
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            call: |__this, __a0, __a1| unsafe {
                std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_::call(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *mut std___cpp2rust_callable_base_int__Base_ref__int_ ), std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_, __base) as *mut std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_ )), __a0,__a1,)
            },
            clone: |__this| unsafe {
                std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_::clone(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *const std___cpp2rust_callable_base_int__Base_ref__int_ ), std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_, __base) as *const std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_ )), )
            },
            type_: |__this| unsafe {
                std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_::type_(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *const std___cpp2rust_callable_base_int__Base_ref__int_ ), std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_, __base) as *const std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_ )), )
            },
        };
    pub unsafe fn call_virtual(
        this: LvalueRef<std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_>,
        __a0: LvalueRef<Base>,
        __a1: i32,
    ) -> i32 {
        std___cpp2rust_callable_base_int__Base_ref__int_::call_virtual(
            LvalueRef::bind(
                (base_ptr!(
                    (this.as_ptr()
                        as *mut std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_),
                    __base
                ) as *mut std___cpp2rust_callable_base_int__Base_ref__int_),
            ),
            __a0,
            __a1,
        )
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_>>,
    ) -> *mut std___cpp2rust_callable_base_int__Base_ref__int_ {
        std___cpp2rust_callable_base_int__Base_ref__int_::clone_virtual(LvalueRef::bind(
            (base_ptr!(
                (this.as_ptr()
                    as *const std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_),
                __base
            ) as *const std___cpp2rust_callable_base_int__Base_ref__int_),
        ))
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_int__Base_ref__int_::type__virtual(LvalueRef::bind(
            (base_ptr!(
                (this.as_ptr()
                    as *const std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_),
                __base
            ) as *const std___cpp2rust_callable_base_int__Base_ref__int_),
        ))
    }
}
impl Upcast<std___cpp2rust_callable_base_int__Base_ref__int_>
    for std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_,
    ) -> *mut std___cpp2rust_callable_base_int__Base_ref__int_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__Base_ref__int_)
    }
}
impl Downcast<std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_>
    for std___cpp2rust_callable_base_int__Base_ref__int_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_callable_base_int__Base_ref__int_,
    ) -> *mut std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_,
            __base
        ) as *mut std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_)
    }
}
impl Polymorphic for std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_ {
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__Base_ref__int_);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_ {
    unsafe fn delete_virtual(
        __p: *mut std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_,
    ) {
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__Base_ref__int_);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_>,
    ) {
        let __p = (this.as_ptr()
            as *mut std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_);
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__Base_ref__int_);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        f: LvalueRef<Const<MemberFunctionPointer<Option<unsafe fn(LvalueRef<Base>, i32) -> i32>>>>,
    ) {
        let f = (f.as_ptr()
            as *const MemberFunctionPointer<Option<unsafe fn(LvalueRef<Base>, i32) -> i32>>);
        std___cpp2rust_callable_base_int__Base_ref__int_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*f));
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        f: RvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<Base>, i32) -> i32>>>,
    ) {
        let f = (f.as_ptr()
            as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<Base>, i32) -> i32>>);
        std___cpp2rust_callable_base_int__Base_ref__int_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*f));
    }
    pub unsafe fn call(this: LvalueRef<Self>, args_0: LvalueRef<Base>, mut args_1: i32) -> i32 {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_);
        let args_0 = (args_0.as_ptr() as *mut Base);
        {
            return __invoke_5(
                LvalueRef::bind(&mut (*this).f_),
                LvalueRef::bind(args_0),
                RvalueRef::bind(&mut args_1),
            );
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn clone(
        this: LvalueRef<Const<Self>>,
    ) -> *mut std___cpp2rust_callable_base_int__Base_ref__int_ {
        let this = (this.as_ptr()
            as *const std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_);
        return (base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_  = Box::leak(Box::new(<std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_ >::zero_init()));
                std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_::constructor_1(
                    __p,
                    LvalueRef::bind(&(*this).f_),
                );
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_int__Base_ref__int_);
    }
    pub unsafe fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = (this.as_ptr()
            as *const std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_);
        return LvalueRef::bind(
            ((type_info_of_8(c"M4BaseFiiE".as_ptr())).as_ptr() as *const std_type_info),
        );
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_>>,
    ) {
        let _a0 = (_a0.as_ptr()
            as *const std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_);
        std___cpp2rust_callable_base_int__Base_ref__int_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*_a0).f_);
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_>,
    ) {
        let _a0 =
            (_a0.as_ptr() as *mut std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_);
        std___cpp2rust_callable_base_int__Base_ref__int_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*_a0).f_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_allocator_arg_t {
    __empty: u8,
}
impl std___cpp2rust_tuple_elements_0__Derived_ptr__std___cpp2rust_placeholder_1__ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<*mut Derived>,
        rest: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
    ) {
        let first = (first.as_ptr() as *mut *mut Derived);
        let rest = (rest.as_ptr() as *const std___cpp2rust_placeholder_1_);
        std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            LvalueRef::bind(rest),
        );
        (&raw mut (*this).element).write((*first));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_0__Derived_ptr__std___cpp2rust_placeholder_1__ {
    pub __base: std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__,
    pub element: *mut Derived,
}
impl Upcast<std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__>
    for std___cpp2rust_tuple_elements_0__Derived_ptr__std___cpp2rust_placeholder_1__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__Derived_ptr__std___cpp2rust_placeholder_1__,
    ) -> *mut std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__ {
        (base_ptr!(__p, __base)
            as *mut std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__Derived_ptr__std___cpp2rust_placeholder_1__>
    for std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__,
    ) -> *mut std___cpp2rust_tuple_elements_0__Derived_ptr__std___cpp2rust_placeholder_1__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_0__Derived_ptr__std___cpp2rust_placeholder_1__,
            __base
        )
            as *mut std___cpp2rust_tuple_elements_0__Derived_ptr__std___cpp2rust_placeholder_1__)
    }
}
impl Upcast<std___cpp2rust_tuple_elements_2_>
    for std___cpp2rust_tuple_elements_0__Derived_ptr__std___cpp2rust_placeholder_1__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__Derived_ptr__std___cpp2rust_placeholder_1__,
    ) -> *mut std___cpp2rust_tuple_elements_2_ {
        (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_tuple_elements_2_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__Derived_ptr__std___cpp2rust_placeholder_1__>
    for std___cpp2rust_tuple_elements_2_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_2_,
    ) -> *mut std___cpp2rust_tuple_elements_0__Derived_ptr__std___cpp2rust_placeholder_1__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_0__Derived_ptr__std___cpp2rust_placeholder_1__,
            __base.__base
        )
            as *mut std___cpp2rust_tuple_elements_0__Derived_ptr__std___cpp2rust_placeholder_1__)
    }
}
impl std___cpp2rust_tuple_elements_0__Derived_ptr__std___cpp2rust_placeholder_1__ {}
impl std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
    ) {
        let first = (first.as_ptr() as *const std___cpp2rust_placeholder_1_);
        (&raw mut (*this).__base).write(<std___cpp2rust_tuple_elements_2_>::default());
        (&raw mut (*this).element).write((*first));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__ {
    pub __base: std___cpp2rust_tuple_elements_2_,
    pub element: std___cpp2rust_placeholder_1_,
}
impl Upcast<std___cpp2rust_tuple_elements_2_>
    for std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__,
    ) -> *mut std___cpp2rust_tuple_elements_2_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_2_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__>
    for std___cpp2rust_tuple_elements_2_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_2_,
    ) -> *mut std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__,
            __base
        ) as *mut std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__)
    }
}
impl std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_2_ {
    __empty: u8,
}
impl std___cpp2rust_tuple_elements_2_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tuple_elements_2_ {
    fn default() -> Self {
        unsafe { std___cpp2rust_tuple_elements_2_ { __empty: 0 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_elements_tag {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_indices_0__1_ {
    __empty: u8,
}
pub unsafe fn __cpp2rust_element_9(
    elements: LvalueRef<
        std___cpp2rust_tuple_elements_0__Derived_ptr__std___cpp2rust_placeholder_1__,
    >,
) -> LvalueRef<*mut Derived> {
    let elements = (elements.as_ptr()
        as *mut std___cpp2rust_tuple_elements_0__Derived_ptr__std___cpp2rust_placeholder_1__);
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_10(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__>,
) -> LvalueRef<std___cpp2rust_placeholder_1_> {
    let elements =
        (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__);
    return LvalueRef::bind(&mut (*elements).element);
}
impl std_tuple_Derived_ptr__std___cpp2rust_placeholder_1__ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        values_0: RvalueRef<*mut Derived>,
        values_1: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
    ) {
        let values_0 = (values_0.as_ptr() as *mut *mut Derived);
        let values_1 = (values_1.as_ptr() as *const std___cpp2rust_placeholder_1_);
        std___cpp2rust_tuple_elements_0__Derived_ptr__std___cpp2rust_placeholder_1__::constructor_2_1(&raw mut (*this).__elements, <std___cpp2rust_elements_tag >::default() , RvalueRef::bind(values_0 ), LvalueRef::bind(values_1 )) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_Derived_ptr__std___cpp2rust_placeholder_1__ {
    pub __elements: std___cpp2rust_tuple_elements_0__Derived_ptr__std___cpp2rust_placeholder_1__,
}
pub unsafe fn get_11(
    t: LvalueRef<std_tuple_Derived_ptr__std___cpp2rust_placeholder_1__>,
) -> LvalueRef<*mut Derived> {
    let t = (t.as_ptr() as *mut std_tuple_Derived_ptr__std___cpp2rust_placeholder_1__);
    return LvalueRef::bind(
        ((__cpp2rust_element_9(LvalueRef::bind(&mut (*t).__elements))).as_ptr()
            as *mut *mut Derived),
    );
}
pub unsafe fn get_12(
    t: LvalueRef<std_tuple_Derived_ptr__std___cpp2rust_placeholder_1__>,
) -> LvalueRef<std___cpp2rust_placeholder_1_> {
    let t = (t.as_ptr() as *mut std_tuple_Derived_ptr__std___cpp2rust_placeholder_1__);
    return LvalueRef::bind(
        ((__cpp2rust_element_10(LvalueRef::bind(&mut (*t).__elements.__base))).as_ptr()
            as *mut std___cpp2rust_placeholder_1_),
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_placeholder_1_ {
    __empty: u8,
}
pub static mut _1_13: libcc2rs::LazyStatic<std___cpp2rust_placeholder_1_> =
    libcc2rs::LazyStatic::new(|| unsafe { <std___cpp2rust_placeholder_1_>::default() });
impl std___cpp2rust_bind_int__Base_ptr__int___Derived_ptr__std___cpp2rust_placeholder_1__ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        f: RvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<Base>, i32) -> i32>>>,
        bound_2: RvalueRef<*mut Derived>,
        bound_3: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
    ) {
        let f = (f.as_ptr()
            as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<Base>, i32) -> i32>>);
        let bound_2 = (bound_2.as_ptr() as *mut *mut Derived);
        let bound_3 = (bound_3.as_ptr() as *const std___cpp2rust_placeholder_1_);
        (&raw mut (*this).f_).write((*f));
        std_tuple_Derived_ptr__std___cpp2rust_placeholder_1__::constructor_3_1(
            &raw mut (*this).bound_,
            RvalueRef::bind(bound_2),
            LvalueRef::bind(bound_3),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Copy,
    Clone,
    VaArg,
    CppRecord,
    Destructible,
    TriviallyDestructible,
    CopyAssignable,
    MoveAssignable,
)]
pub struct std___cpp2rust_bind_int__Base_ptr__int___Derived_ptr__std___cpp2rust_placeholder_1__ {
    f_: MemberFunctionPointer<Option<unsafe fn(LvalueRef<Base>, i32) -> i32>>,
    bound_: std_tuple_Derived_ptr__std___cpp2rust_placeholder_1__,
}
impl std___cpp2rust_bind_int__Base_ptr__int___Derived_ptr__std___cpp2rust_placeholder_1__ {
    pub unsafe fn operator_call_2_int(this: LvalueRef<Self>, args: RvalueRef<i32>) -> i32 {
        let this = (this.as_ptr() as *mut std___cpp2rust_bind_int__Base_ptr__int___Derived_ptr__std___cpp2rust_placeholder_1__ );
        let args = (args.as_ptr() as *mut i32);
        return std___cpp2rust_bind_int__Base_ptr__int___Derived_ptr__std___cpp2rust_placeholder_1__::__call_4_0_1_int ( LvalueRef::bind(this ) , <std___cpp2rust_indices_0__1_ >::default() , RvalueRef ::bind ( args ) , ) ;
    }
    unsafe fn __call_4_0_1_int(
        this: LvalueRef<Self>,
        mut _a0: std___cpp2rust_indices_0__1_,
        args: RvalueRef<i32>,
    ) -> i32 {
        let this = (this.as_ptr() as *mut std___cpp2rust_bind_int__Base_ptr__int___Derived_ptr__std___cpp2rust_placeholder_1__ );
        let args = (args.as_ptr() as *mut i32);
        return ({
            let _f: *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<Base>, i32) -> i32>> =
                &mut (*this).f_;
            let _args_1: *mut *mut Derived = ((std___cpp2rust_bound_Derived_ptr__void_::get_1_int(
                LvalueRef::bind(
                    ((get_11(LvalueRef::bind(&mut (*this).bound_))).as_ptr() as *mut *mut Derived),
                ),
                RvalueRef::bind(args),
            ))
            .as_ptr() as *mut *mut Derived);
            let _args_2: *mut i32 =
                ((std___cpp2rust_bound_std___cpp2rust_placeholder_1___void_::get_1_int(
                    LvalueRef::bind(
                        ((get_12(LvalueRef::bind(&mut (*this).bound_))).as_ptr()
                            as *mut std___cpp2rust_placeholder_1_),
                    ),
                    RvalueRef::bind(args),
                ))
                .as_ptr() as *mut i32);
            __invoke_6(
                LvalueRef::bind(_f),
                LvalueRef::bind(_args_1),
                RvalueRef::bind(_args_2),
            )
        });
    }
}
pub unsafe fn __cpp2rust_nth_argument_14(arg: RvalueRef<i32>) -> RvalueRef<i32> {
    let arg = (arg.as_ptr() as *mut i32);
    {
        return RvalueRef::bind(arg);
    }
    panic!("ub: non-void function does not return a value")
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_Derived_ptr__result_int_ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_Derived_ptr__void_ {
    __empty: u8,
}
impl std___cpp2rust_bound_Derived_ptr__void_ {
    pub unsafe fn get_1_int(
        bound: LvalueRef<*mut Derived>,
        _a1: RvalueRef<i32>,
    ) -> LvalueRef<*mut Derived> {
        let bound = (bound.as_ptr() as *mut *mut Derived);
        let _a1 = (_a1.as_ptr() as *mut i32);
        return LvalueRef::bind(bound);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_1___result_int_ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_1___void_ {
    __empty: u8,
}
impl std___cpp2rust_bound_std___cpp2rust_placeholder_1___void_ {
    pub unsafe fn get_1_int(
        _a0: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
        args: RvalueRef<i32>,
    ) -> RvalueRef<i32> {
        let _a0 = (_a0.as_ptr() as *const std___cpp2rust_placeholder_1_);
        let args = (args.as_ptr() as *mut i32);
        return RvalueRef::bind(
            ((__cpp2rust_nth_argument_14(RvalueRef::bind(args))).as_ptr() as *mut i32),
        );
    }
}
impl std___cpp2rust_bind_int__Base_ptr__int___Derived_ptr__std___cpp2rust_placeholder_1__ {}
pub unsafe fn bind_15(
    f: RvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<Base>, i32) -> i32>>>,
    args_1: RvalueRef<*mut Derived>,
    args_2: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
) -> std___cpp2rust_bind_int__Base_ptr__int___Derived_ptr__std___cpp2rust_placeholder_1__ {
    let f =
        (f.as_ptr() as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<Base>, i32) -> i32>>);
    let args_1 = (args_1.as_ptr() as *mut *mut Derived);
    let args_2 = (args_2.as_ptr() as *const std___cpp2rust_placeholder_1_);
    return {
        let mut __v: std___cpp2rust_bind_int__Base_ptr__int___Derived_ptr__std___cpp2rust_placeholder_1__  = ZeroInitialization::zero_init();
        std___cpp2rust_bind_int__Base_ptr__int___Derived_ptr__std___cpp2rust_placeholder_1__::constructor_1_1(&raw mut __v, <std___cpp2rust_elements_tag >::default() , RvalueRef::bind(f ), RvalueRef::bind(args_1 ), LvalueRef::bind(args_2 )) ;
        __v
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_mem_fn_int__Base_ptr__int__const_ {
    member_: MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<Base>>, i32) -> i32>>,
}
impl std___cpp2rust_mem_fn_int__Base_ptr__int__const_ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut member: MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<Base>>, i32) -> i32>>,
    ) {
        (&raw mut (*this).member_).write(member);
    }
    pub unsafe fn operator_call_2_struct_Base_ref_int(
        this: LvalueRef<Const<Self>>,
        args_0: LvalueRef<Base>,
        args_1: RvalueRef<i32>,
    ) -> i32 {
        let this = (this.as_ptr() as *const std___cpp2rust_mem_fn_int__Base_ptr__int__const_);
        let args_0 = (args_0.as_ptr() as *mut Base);
        let args_1 = (args_1.as_ptr() as *mut i32);
        return __invoke_4(
            LvalueRef::bind(&(*this).member_),
            LvalueRef::bind(args_0),
            RvalueRef::bind(args_1),
        );
    }
}
pub unsafe fn mem_fn_16(
    mut member: MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<Base>>, i32) -> i32>>,
) -> std___cpp2rust_mem_fn_int__Base_ptr__int__const_ {
    return {
        let mut __v: std___cpp2rust_mem_fn_int__Base_ptr__int__const_ =
            ZeroInitialization::zero_init();
        std___cpp2rust_mem_fn_int__Base_ptr__int__const_::constructor_1(&raw mut __v, member);
        __v
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Other {
    pub pad: i64,
}
impl Other {
    pub unsafe fn other(this: LvalueRef<Self>, mut x: i32) -> i32 {
        let this = (this.as_ptr() as *mut Other);
        return (((x as i64) + ((*this).pad)) as i32);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Other {
    fn default() -> Self {
        unsafe { Other { pad: 1_i64 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Base {
    pub __vptr: VPtr<Base_VTable>,
    pub k: i32,
}
pub struct Base_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut Base, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut Base),
    pub __destroy: unsafe fn(*mut Base),
    pub v: unsafe fn(LvalueRef<Base>, i32) -> i32,
}
impl Base {
    const __VTABLE_0: Base_VTable = Base_VTable {
        __type: TypeInfo::of::<Base>(c"4Base"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Base>() {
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
        v: |__this, __a0| unsafe { Base::v(LvalueRef::bind((__this.as_ptr() as *mut Base)), __a0) },
    };
    pub unsafe fn v_virtual(this: LvalueRef<Base>, __a0: i32) -> i32 {
        let __f = (*(this.as_ptr() as *mut Base)).__vptr.get().v;
        __f(this, __a0)
    }
}
impl Polymorphic for Base {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut Base) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut Base);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl Base {
    unsafe fn delete_virtual(__p: *mut Base) {
        let __p = (__p as *mut Base);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Base {
    unsafe fn destroy_virtual(this: LvalueRef<Base>) {
        let __p = (this.as_ptr() as *mut Base);
        let __p = (__p as *mut Base);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Base {
    pub unsafe fn v(this: LvalueRef<Self>, mut x: i32) -> i32 {
        let this = (this.as_ptr() as *mut Base);
        return ((x) + ((*this).k));
    }
    pub unsafe fn plain(this: LvalueRef<Const<Self>>, mut x: i32) -> i32 {
        let this = (this.as_ptr() as *const Base);
        return ((x) * ((*this).k));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Base>>) {
        let _a0 = (_a0.as_ptr() as *const Base);
        (&raw mut (*this).__vptr).write(VPtr::new(&Base::__VTABLE_0));
        (&raw mut (*this).k).write((*_a0).k);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&Base::__VTABLE_0));
        (&raw mut (*this).k).write(2);
    }
}
impl Destructible for Base {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Base);
        (&raw mut (*this).__vptr).write(VPtr::new(&Base::__VTABLE_0));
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
pub struct Derived {
    pub __base: Other,
    pub __base_1: Base,
    pub extra: i32,
}
impl Derived {
    const __VTABLE_0: Base_VTable = Base_VTable {
        __type: TypeInfo::of::<Derived>(c"7Derived"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, Derived, __base_1) as *mut Derived);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Derived>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Other>() {
                return (base_ptr!(__p, __base) as *mut Other).cast();
            }
            if __type == ::std::any::TypeId::of::<Base>() {
                return (base_ptr!(__p, __base_1) as *mut Base).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, Derived, __base_1) as *mut Derived);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, Derived, __base_1) as *mut Derived);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        v: |__this, __a0| unsafe {
            Derived::v(
                LvalueRef::bind(
                    (derived_ptr!((__this.as_ptr() as *mut Base), Derived, __base_1)
                        as *mut Derived),
                ),
                __a0,
            )
        },
    };
    pub unsafe fn v_virtual(this: LvalueRef<Derived>, __a0: i32) -> i32 {
        Base::v_virtual(
            LvalueRef::bind((base_ptr!((this.as_ptr() as *mut Derived), __base_1) as *mut Base)),
            __a0,
        )
    }
}
impl Upcast<Other> for Derived {
    unsafe fn upcast(__p: *mut Derived) -> *mut Other {
        (base_ptr!(__p, __base) as *mut Other)
    }
}
impl Downcast<Derived> for Other {
    unsafe fn downcast(__p: *mut Other) -> *mut Derived {
        (derived_ptr!(__p, Derived, __base) as *mut Derived)
    }
}
impl Upcast<Base> for Derived {
    unsafe fn upcast(__p: *mut Derived) -> *mut Base {
        (base_ptr!(__p, __base_1) as *mut Base)
    }
}
impl Downcast<Derived> for Base {
    unsafe fn downcast(__p: *mut Base) -> *mut Derived {
        (derived_ptr!(__p, Derived, __base_1) as *mut Derived)
    }
}
impl Polymorphic for Derived {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut Derived) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base_1) as *mut Base);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl Derived {
    unsafe fn delete_virtual(__p: *mut Derived) {
        let __p = (base_ptr!(__p, __base_1) as *mut Base);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Derived {
    unsafe fn destroy_virtual(this: LvalueRef<Derived>) {
        let __p = (this.as_ptr() as *mut Derived);
        let __p = (base_ptr!(__p, __base_1) as *mut Base);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Derived {
    pub unsafe fn v(this: LvalueRef<Self>, mut x: i32) -> i32 {
        let this = (this.as_ptr() as *mut Derived);
        return ((x) - ((*this).__base_1.k));
    }
    pub unsafe fn own(this: LvalueRef<Self>) -> i32 {
        let this = (this.as_ptr() as *mut Derived);
        return (*this).extra;
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Derived>>) {
        let _a0 = (_a0.as_ptr() as *const Derived);
        (&raw mut (*this).__base).write((*_a0).__base);
        Base::constructor_2(&raw mut (*this).__base_1, LvalueRef::bind(&(*_a0).__base_1));
        (&raw mut (*this).__base_1.__vptr).write(VPtr::new(&Derived::__VTABLE_0));
        (&raw mut (*this).extra).write((*_a0).extra);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Derived>) {
        let _a0 = (_a0.as_ptr() as *mut Derived);
        (&raw mut (*this).__base).write((*_a0).__base);
        Base::constructor_2(
            &raw mut (*this).__base_1,
            LvalueRef::bind(&mut (*_a0).__base_1),
        );
        (&raw mut (*this).__base_1.__vptr).write(VPtr::new(&Derived::__VTABLE_0));
        (&raw mut (*this).extra).write((*_a0).extra);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__base).write(<Other>::default());
        Base::constructor_1(&raw mut (*this).__base_1);
        (&raw mut (*this).__base_1.__vptr).write(VPtr::new(&Derived::__VTABLE_0));
        (&raw mut (*this).extra).write(9);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Table {
    pub handler: MemberFunctionPointer<Option<unsafe fn(LvalueRef<Base>, i32) -> i32>>,
    pub name: *const libc::c_char,
}
impl Table {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Table {
    fn default() -> Self {
        unsafe {
            Table {
                handler: MemberFunctionPointer::null(),
                name: std::ptr::null(),
            }
        }
    }
}
pub unsafe fn apply_17(
    b: LvalueRef<Base>,
    mut m: MemberFunctionPointer<Option<unsafe fn(LvalueRef<Base>, i32) -> i32>>,
    mut x: i32,
) -> i32 {
    let b = (b.as_ptr() as *mut Base);
    return m.call(LvalueRef::bind(b), x);
}
pub unsafe fn fixed_18(mut b: *mut Base) -> i32 {
    return Base::v_virtual(LvalueRef::bind(&raw mut (*b)), 10);
}
pub unsafe fn invoke_19(
    mut t: *mut Derived,
    mut f: MemberFunctionPointer<Option<unsafe fn(LvalueRef<Derived>) -> i32>>,
) -> i32 {
    return f.call(LvalueRef::bind(&mut (*t)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(b, Base::constructor_1());
    object!(d, Derived::constructor_1());
    d.__base_1.k = 5;
    let mut m: MemberFunctionPointer<Option<unsafe fn(LvalueRef<Base>, i32) -> i32>> =
        MemberFunctionPointer::new(Some(
            Base::v_virtual as unsafe fn(LvalueRef<Base>, i32) -> i32,
        ));
    assert!(((!(m).is_null()) && (!((m).is_null()))));
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (apply_17(LvalueRef::bind(&mut b), m, 1)),
        (apply_17(LvalueRef::bind(&mut d.__base_1), m, 1)),
    );
    let mut c: MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<Base>>, i32) -> i32>> =
        MemberFunctionPointer::new(Some(
            Base::plain as unsafe fn(LvalueRef<Const<Base>>, i32) -> i32,
        ));
    let cb: *const Base = &d.__base_1;
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (c.call(LvalueRef::bind(cb), 3)),
    );
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (fixed_18((&mut b as *mut Base))),
        (fixed_18((&mut d.__base_1 as *mut Base))),
    );
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (invoke_19(
            (&mut d as *mut Derived),
            MemberFunctionPointer::new(Some(Derived::own as unsafe fn(LvalueRef<Derived>) -> i32)),
        )),
    );
    let mut dm: MemberFunctionPointer<Option<unsafe fn(LvalueRef<Derived>, i32) -> i32>> =
        (MemberFunctionPointer::new(Some(
            Base::v_virtual as unsafe fn(LvalueRef<Base>, i32) -> i32,
        )))
        .convert::<unsafe fn(LvalueRef<Derived>, i32) -> i32>(
            ((::std::mem::offset_of!(Derived, __base_1)) as isize),
        );
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (dm.call(LvalueRef::bind(&mut d), 7)),
    );
    let mut dp: MemberFunctionPointer<Option<unsafe fn(LvalueRef<Derived>, i32) -> i32>> =
        (MemberFunctionPointer::new(Some(
            Other::other as unsafe fn(LvalueRef<Other>, i32) -> i32,
        )))
        .convert::<unsafe fn(LvalueRef<Derived>, i32) -> i32>(
            ((::std::mem::offset_of!(Derived, __base)) as isize),
        );
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (dp.call(LvalueRef::bind(&mut d), 7)),
    );
    assert!(
        ((m) == (MemberFunctionPointer::new(Some(
            Base::v_virtual as unsafe fn(LvalueRef<Base>, i32) -> i32
        ))))
    );
    let mut t: [Table; 2] = [
        Table {
            handler: MemberFunctionPointer::new(Some(
                Base::v_virtual as unsafe fn(LvalueRef<Base>, i32) -> i32,
            )),
            name: c"v".as_ptr(),
        },
        Table {
            handler: MemberFunctionPointer::null(),
            name: c"none".as_ptr(),
        },
    ];
    {
        let mut __begin1: *mut Table = t.as_mut_ptr();
        let mut __end1: *mut Table = t.as_mut_ptr().offset((2_i64) as isize);
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let e: *mut Table = &mut (*__begin1);
            if !((*e).handler).is_null() {
                libc::printf(
                    c"%s %d\n".as_ptr() as *const libc::c_char,
                    ((*e).name),
                    ((*e).handler.call(LvalueRef::bind(&mut d.__base_1), 20)),
                );
            } else {
                libc::printf(c"%s\n".as_ptr() as *const libc::c_char, ((*e).name));
            }
        }
    }
    let mut field: DataMemberPointer =
        (DataMemberPointer::from_offset(::std::mem::offset_of!(Base, k) as isize))
            .convert(((::std::mem::offset_of!(Derived, __base_1)) as isize));
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (*(&mut d as *mut Derived)
            .wrapping_byte_offset((field).offset())
            .cast::<i32>()),
    );
    object!(all, (CxxVector<Base>), |all| Constructor::construct(
        (all),
        ((3_usize),)
    ));
    let mut i: i32 = 0;
    {
        let mut __begin1: RandomAccessIterator<Base> = (all).begin();
        let mut __end1: RandomAccessIterator<Base> = (all).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let e: *mut Base =
                &mut (*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut Base));
            (*e).k = i.postfix_inc();
        }
    }
    let mut f: std___cpp2rust_mem_fn_int__Base_ptr__int__const_ =
        mem_fn_16(MemberFunctionPointer::new(Some(
            Base::plain as unsafe fn(LvalueRef<Const<Base>>, i32) -> i32,
        )));
    {
        temporary!(__tmp_0: i32 = ZeroInitialization::zero_init());
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            ({
                temporary!(__tmp_0 = 21);
                std___cpp2rust_mem_fn_int__Base_ptr__int__const_ :: operator_call_2_struct_Base_ref_int ( LvalueRef::bind(&raw const f ) , LvalueRef ::bind ( & mut (*(all ).element((2_usize ))) ) , RvalueRef ::bind ( & mut __tmp_0 ) , )
            }),
        )
    };
    object!(g, (std_function_int__Base_ref__int__), |g| {
        temporary!(__tmp_1: MemberFunctionPointer< Option<unsafe fn(LvalueRef<Base >,i32 ,) -> i32 > > = ZeroInitialization::zero_init());
        std_function_int__Base_ref__int__::constructor_5_1(
            g,
            RvalueRef::bind(temporary!(
                __tmp_1 = MemberFunctionPointer::new(Some(
                    Base::v_virtual as unsafe fn(LvalueRef<Base>, i32) -> i32
                ))
            )),
        )
    });
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (std_function_int__Base_ref__int__::operator_call(
            LvalueRef::bind(&raw const g),
            LvalueRef::bind(&mut (*(all).element((1_usize)))),
            1,
        )),
    );
    let mut h : std___cpp2rust_bind_int__Base_ptr__int___Derived_ptr__std___cpp2rust_placeholder_1__ = { temporary!(__tmp_2: MemberFunctionPointer< Option<unsafe fn(LvalueRef<Base >,i32 ,) -> i32 > > = ZeroInitialization::zero_init());temporary!(__tmp_3: *mut Derived = ZeroInitialization::zero_init());( { temporary!(__tmp_2 = MemberFunctionPointer::new ( Some(Base::v_virtual as unsafe fn(LvalueRef<Base >,i32 ,) -> i32 ) ) ); temporary!(__tmp_3 = ( & mut d as *mut Derived ) ); bind_15 ( RvalueRef ::bind ( & mut __tmp_2 ) , RvalueRef ::bind ( & mut __tmp_3 ) , LvalueRef ::bind ( & (*libcc2rs::LazyStatic::get(&raw mut _1_13)) ) , ) } ) } ;
    {
        temporary!(__tmp_4: i32 = ZeroInitialization::zero_init());
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            ({
                temporary!(__tmp_4 = 100);
                std___cpp2rust_bind_int__Base_ptr__int___Derived_ptr__std___cpp2rust_placeholder_1__ :: operator_call_2_int ( LvalueRef::bind(&raw mut h ) , RvalueRef ::bind ( & mut __tmp_4 ) , )
            }),
        )
    };
    {
        temporary!(__tmp_5: DataMemberPointer = ZeroInitialization::zero_init());
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            (*(({
                temporary!(
                    __tmp_5 =
                        DataMemberPointer::from_offset(::std::mem::offset_of!(Base, k) as isize)
                );
                invoke_20(RvalueRef::bind(&mut __tmp_5), LvalueRef::bind(&mut d))
            })
            .as_ptr() as *mut i32)),
        )
    };
    0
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
pub unsafe fn invoke_20(
    f: RvalueRef<DataMemberPointer>,
    args: LvalueRef<Derived>,
) -> LvalueRef<i32> {
    let f = (f.as_ptr() as *mut DataMemberPointer);
    let args = (args.as_ptr() as *mut Derived);
    return LvalueRef::bind(
        ((__invoke_7(RvalueRef::bind(f), LvalueRef::bind(args))).as_ptr() as *mut i32),
    );
}
pub unsafe fn type_info_of_8(mut name: *const libc::c_char) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        std::process::abort();
    }
    {
        let mut node: *mut Node_21 = (*libcc2rs::LazyStatic::get(&raw mut first_22));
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
    (*libcc2rs::LazyStatic::get(&raw mut first_22)) = {
        let __p: *mut Node_21 = Box::leak(Box::new(<Node_21>::zero_init()));
        {
            std_type_info::constructor_1(&raw mut (*__p).info, name);
            (&raw mut (*__p).next).write((*libcc2rs::LazyStatic::get(&raw mut first_22)));
        };
        __p
    };
    return LvalueRef::bind(&(*(*libcc2rs::LazyStatic::get(&raw mut first_22))).info);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Node_21 {
    pub info: std_type_info,
    pub next: *mut Node_21,
}
static mut first_22: libcc2rs::LazyStatic<*mut Node_21> =
    libcc2rs::LazyStatic::new(|| unsafe { std::ptr::null_mut() });
impl Constructor<()> for Base {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        Base::constructor_1(__return);
    }
}
impl CopyAssignable for std_function_int__Base_ref__int__ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_function_int__Base_ref__int__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_function_int__Base_ref__int__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_function_int__Base_ref__int__::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_Derived_ptr__std___cpp2rust_placeholder_1__ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_tuple_Derived_ptr__std___cpp2rust_placeholder_1__::copy_assign is never defined"
        )
    }
}
impl MoveAssignable for std_tuple_Derived_ptr__std___cpp2rust_placeholder_1__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_tuple_Derived_ptr__std___cpp2rust_placeholder_1__::move_assign is never defined"
        )
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    libcc2rs::LazyStatic::get(&raw mut _1_13);
}
