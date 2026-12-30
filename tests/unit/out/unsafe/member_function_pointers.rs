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
pub struct std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____
{
    container_: *mut CxxVector<Vec<libc::c_char>>,
}
impl std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ { pub unsafe fn constructor_1 ( this: *mut Self , container: LvalueRef<CxxVector<Vec<libc::c_char>> >, ) { let container = (container.as_ptr() as *mut CxxVector<Vec<libc::c_char>> ); (&raw mut (*this).container_).write(( container ) ); } pub unsafe fn operator_assign_2 ( this: LvalueRef<Self> , value: LvalueRef<Const<Vec<libc::c_char> >>, ) -> LvalueRef<std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ > { let this = (this.as_ptr() as *mut std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ ); let value = (value.as_ptr() as *const Vec<libc::c_char> ); CxxVector::push_back((( * this ) . container_ ).bind_lvalue(), (value ).bind_lvalue_const()) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_deref ( this: LvalueRef<Self> , ) -> LvalueRef<std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ > { let this = (this.as_ptr() as *mut std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ ); return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_inc_5 ( this: LvalueRef<Self> , ) -> LvalueRef<std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ > { let this = (this.as_ptr() as *mut std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ ); return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl IteratorTraits for std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ { type DifferenceType = () ; type ValueType = () ; type Pointer = () ; type Reference = () ; type IteratorCategory = OutputIteratorTag ; }pub unsafe fn back_inserter_0 ( container: LvalueRef<CxxVector<Vec<libc::c_char>> >, ) -> std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____{
    let container = (container.as_ptr() as *mut CxxVector<Vec<libc::c_char>>);
    return {
        let mut __v: std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____  = ZeroInitialization::zero_init();
        std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____::constructor_1(&raw mut __v, LvalueRef::bind(container )) ;
        __v
    };
}
pub unsafe fn __cpp2rust_invoke_memfun_ref_1(
    f: LvalueRef<
        Const<
            MemberFunctionPointer<
                Option<unsafe fn(LvalueRef<Const<P>>, LvalueRef<Const<P>>) -> bool>,
            >,
        >,
    >,
    object: LvalueRef<P>,
    args: LvalueRef<P>,
) -> bool {
    let f = (f.as_ptr()
        as *const MemberFunctionPointer<
            Option<unsafe fn(LvalueRef<Const<P>>, LvalueRef<Const<P>>) -> bool>,
        >);
    let object = (object.as_ptr() as *mut P);
    let args = (args.as_ptr() as *mut P);
    return (*f).call(LvalueRef::bind(object), LvalueRef::bind(args));
}
pub unsafe fn __cpp2rust_invoke_memfun_ref_2(
    f: LvalueRef<
        MemberFunctionPointer<
            Option<unsafe fn(LvalueRef<Const<P>>) -> LvalueRef<Const<Vec<libc::c_char>>>>,
        >,
    >,
    object: LvalueRef<P>,
) -> LvalueRef<Const<Vec<libc::c_char>>> {
    let f = (f.as_ptr()
        as *mut MemberFunctionPointer<
            Option<unsafe fn(LvalueRef<Const<P>>) -> LvalueRef<Const<Vec<libc::c_char>>>>,
        >);
    let object = (object.as_ptr() as *mut P);
    return LvalueRef::bind(
        (((*f).call(LvalueRef::bind(object))).as_ptr() as *const Vec<libc::c_char>),
    );
}
pub unsafe fn __cpp2rust_invoke_memfun_ref_3(
    f: LvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<P>, i32)>>>,
    object: LvalueRef<P>,
    args: RvalueRef<i32>,
) {
    let f = (f.as_ptr() as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<P>, i32)>>);
    let object = (object.as_ptr() as *mut P);
    let args = (args.as_ptr() as *mut i32);
    (*f).call(LvalueRef::bind(object), (*args));
    return;
}
pub unsafe fn __cpp2rust_invoke_memfun_deref_4(
    f: LvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<P>, i32)>>>,
    object: RvalueRef<*mut P>,
    args: RvalueRef<i32>,
) {
    let f = (f.as_ptr() as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<P>, i32)>>);
    let object = (object.as_ptr() as *mut *mut P);
    let args = (args.as_ptr() as *mut i32);
    (*f).call(LvalueRef::bind(&mut (*(*object))), (*args));
    return;
}
pub unsafe fn __cpp2rust_invoke_memobj_ref_5(
    f: LvalueRef<Const<DataMemberPointer>>,
    object: LvalueRef<P>,
) -> LvalueRef<Vec<libc::c_char>> {
    let f = (f.as_ptr() as *const DataMemberPointer);
    let object = (object.as_ptr() as *mut P);
    return LvalueRef::bind(
        &mut (*(object)
            .wrapping_byte_offset((*f).offset())
            .cast::<Vec<libc::c_char>>()),
    );
}
pub unsafe fn __invoke_6(
    f: LvalueRef<
        Const<
            MemberFunctionPointer<
                Option<unsafe fn(LvalueRef<Const<P>>, LvalueRef<Const<P>>) -> bool>,
            >,
        >,
    >,
    args_1: LvalueRef<P>,
    args_2: LvalueRef<P>,
) -> bool {
    let f = (f.as_ptr()
        as *const MemberFunctionPointer<
            Option<unsafe fn(LvalueRef<Const<P>>, LvalueRef<Const<P>>) -> bool>,
        >);
    let args_1 = (args_1.as_ptr() as *mut P);
    let args_2 = (args_2.as_ptr() as *mut P);
    {
        {
            return ({
                let _object: *mut P = args_1;
                let _args: *mut P = args_2;
                __cpp2rust_invoke_memfun_ref_1(
                    LvalueRef::bind(f),
                    LvalueRef::bind(_object),
                    LvalueRef::bind(_args),
                )
            });
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_7(
    f: LvalueRef<Const<DataMemberPointer>>,
    args: LvalueRef<P>,
) -> LvalueRef<Vec<libc::c_char>> {
    let f = (f.as_ptr() as *const DataMemberPointer);
    let args = (args.as_ptr() as *mut P);
    {
        {
            {
                {
                    return LvalueRef::bind(
                        ((__cpp2rust_invoke_memobj_ref_5(LvalueRef::bind(f), LvalueRef::bind(args)))
                            .as_ptr() as *mut Vec<libc::c_char>),
                    );
                }
            }
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_8(
    f: LvalueRef<
        MemberFunctionPointer<
            Option<unsafe fn(LvalueRef<Const<P>>) -> LvalueRef<Const<Vec<libc::c_char>>>>,
        >,
    >,
    args: LvalueRef<P>,
) -> LvalueRef<Const<Vec<libc::c_char>>> {
    let f = (f.as_ptr()
        as *mut MemberFunctionPointer<
            Option<unsafe fn(LvalueRef<Const<P>>) -> LvalueRef<Const<Vec<libc::c_char>>>>,
        >);
    let args = (args.as_ptr() as *mut P);
    {
        {
            return LvalueRef::bind(
                ((__cpp2rust_invoke_memfun_ref_2(LvalueRef::bind(f), LvalueRef::bind(args)))
                    .as_ptr() as *const Vec<libc::c_char>),
            );
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_9(
    f: LvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<P>, i32)>>>,
    args_1: RvalueRef<*mut P>,
    args_2: RvalueRef<i32>,
) {
    let f = (f.as_ptr() as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<P>, i32)>>);
    let args_1 = (args_1.as_ptr() as *mut *mut P);
    let args_2 = (args_2.as_ptr() as *mut i32);
    {
        {
            {
                __cpp2rust_invoke_memfun_deref_4(
                    LvalueRef::bind(f),
                    RvalueRef::bind(args_1),
                    RvalueRef::bind(args_2),
                );
                return;
            }
        }
    }
}
pub unsafe fn __invoke_10(
    f: LvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<P>, i32)>>>,
    args_1: LvalueRef<P>,
    args_2: RvalueRef<i32>,
) {
    let f = (f.as_ptr() as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<P>, i32)>>);
    let args_1 = (args_1.as_ptr() as *mut P);
    let args_2 = (args_2.as_ptr() as *mut i32);
    {
        {
            __cpp2rust_invoke_memfun_ref_3(
                LvalueRef::bind(f),
                LvalueRef::bind(args_1),
                RvalueRef::bind(args_2),
            );
            return;
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_std_basic_string_char__ {
    __empty: u8,
}
impl std_less_std_basic_string_char__ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Vec<libc::c_char>>>,
        b: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_less_std_basic_string_char__);
        let a = (a.as_ptr() as *const Vec<libc::c_char>);
        let b = (b.as_ptr() as *const Vec<libc::c_char>);
        return (*a).compare_chars((*b).chars()).is_lt();
    }
}
impl std_function_void__P_ptr__int__ {
    pub unsafe fn constructor_5_1(
        this: *mut Self,
        f: RvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<P>, i32)>>>,
    ) {
        let f = (f.as_ptr() as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<P>, i32)>>);
        (&raw mut (*this).callable_).write(
            std_function_void__P_ptr__int__::make_14_void__P_ptr__int_(RvalueRef::bind(f)),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_function_void__P_ptr__int__ {
    callable_: *mut std___cpp2rust_callable_base_void__P_ptr__int_,
}
impl std_function_void__P_ptr__int__ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut args_0: *mut P, mut args_1: i32) {
        let this = (this.as_ptr() as *const std_function_void__P_ptr__int__);
        if ((*this).callable_).is_null() {
            std::process::abort();
        }
        std___cpp2rust_callable_base_void__P_ptr__int_::call_virtual(
            LvalueRef::bind(&raw mut (*(*this).callable_)),
            args_0,
            args_1,
        );
        return;
    }
    unsafe fn make_14_void__P_ptr__int_(
        f: RvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<P>, i32)>>>,
    ) -> *mut std___cpp2rust_callable_base_void__P_ptr__int_ {
        let f = (f.as_ptr() as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<P>, i32)>>);
        {
            if (*f).is_null() {
                return std::ptr::null_mut();
            }
        }
        return (base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_ =
                    Box::leak(Box::new(
                        <std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_>::zero_init(),
                    ));
                std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_::constructor_2(
                    __p,
                    RvalueRef::bind(f),
                );
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_void__P_ptr__int_);
    }
}
impl Destructible for std_function_void__P_ptr__int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_function_void__P_ptr__int__);
        {
            let __p = (*this).callable_;
            if !__p.is_null() {
                let __p = (__p as *mut std___cpp2rust_callable_base_void__P_ptr__int_);
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
}
impl std_function_void__P_ref__int__ {
    pub unsafe fn constructor_5_1(
        this: *mut Self,
        f: LvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<P>, i32)>>>,
    ) {
        let f = (f.as_ptr() as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<P>, i32)>>);
        (&raw mut (*this).callable_).write(
            std_function_void__P_ref__int__::make_14_void__P_ptrref__int_(LvalueRef::bind(f)),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_function_void__P_ref__int__ {
    callable_: *mut std___cpp2rust_callable_base_void__P_ref__int_,
}
impl std_function_void__P_ref__int__ {
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_function_void__P_ref__int__);
        return !(((*this).callable_).is_null());
    }
    unsafe fn make_14_void__P_ptrref__int_(
        f: LvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<P>, i32)>>>,
    ) -> *mut std___cpp2rust_callable_base_void__P_ref__int_ {
        let f = (f.as_ptr() as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<P>, i32)>>);
        {
            if (*f).is_null() {
                return std::ptr::null_mut();
            }
        }
        return (base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_ =
                    Box::leak(Box::new(
                        <std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_>::zero_init(),
                    ));
                std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_::constructor_1(
                    __p,
                    LvalueRef::bind(f),
                );
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_void__P_ref__int_);
    }
}
impl Destructible for std_function_void__P_ref__int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_function_void__P_ref__int__);
        {
            let __p = (*this).callable_;
            if !__p.is_null() {
                let __p = (__p as *mut std___cpp2rust_callable_base_void__P_ref__int_);
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std___cpp2rust_callable_base_void__P_ptr__int_ {
    pub __vptr: VPtr<std___cpp2rust_callable_base_void__P_ptr__int__VTable>,
}
pub struct std___cpp2rust_callable_base_void__P_ptr__int__VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(
        *mut std___cpp2rust_callable_base_void__P_ptr__int_,
        ::std::any::TypeId,
    ) -> *mut (),
    pub __delete: unsafe fn(*mut std___cpp2rust_callable_base_void__P_ptr__int_),
    pub call: unsafe fn(LvalueRef<std___cpp2rust_callable_base_void__P_ptr__int_>, *mut P, i32),
    pub clone: unsafe fn(
        LvalueRef<Const<std___cpp2rust_callable_base_void__P_ptr__int_>>,
    ) -> *mut std___cpp2rust_callable_base_void__P_ptr__int_,
}
impl std___cpp2rust_callable_base_void__P_ptr__int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_void__P_ptr__int__VTable =
        std___cpp2rust_callable_base_void__P_ptr__int__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_base_void__P_ptr__int_>(
                c"St24__cpp2rust_callable_baseIvJP1PiEE",
            ),
            __cast: |__this, __type| unsafe {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                if __type
                    == ::std::any::TypeId::of::<std___cpp2rust_callable_base_void__P_ptr__int_>()
                {
                    return __p.cast();
                }
                ::core::ptr::null_mut()
            },
            __delete: |_| pure_virtual_call(),
            call: |__this, __a0, __a1| pure_virtual_call(),
            clone: |__this| pure_virtual_call(),
        };
    pub unsafe fn call_virtual(
        this: LvalueRef<std___cpp2rust_callable_base_void__P_ptr__int_>,
        __a0: *mut P,
        __a1: i32,
    ) {
        let __f = (*(this.as_ptr() as *mut std___cpp2rust_callable_base_void__P_ptr__int_))
            .__vptr
            .get()
            .call;
        __f(this, __a0, __a1)
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_void__P_ptr__int_>>,
    ) -> *mut std___cpp2rust_callable_base_void__P_ptr__int_ {
        let __f = (*(this.as_ptr() as *const std___cpp2rust_callable_base_void__P_ptr__int_))
            .__vptr
            .get()
            .clone;
        __f(this)
    }
}
impl Polymorphic for std___cpp2rust_callable_base_void__P_ptr__int_ {
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut std___cpp2rust_callable_base_void__P_ptr__int_,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut std___cpp2rust_callable_base_void__P_ptr__int_);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___cpp2rust_callable_base_void__P_ptr__int_ {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_callable_base_void__P_ptr__int_) {
        let __p = (__p as *mut std___cpp2rust_callable_base_void__P_ptr__int_);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_void__P_ptr__int_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_callable_base_void__P_ptr__int_>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std___cpp2rust_callable_base_void__P_ptr__int_);
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_void__P_ptr__int_::__VTABLE_0,
        ));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_void__P_ptr__int_::__VTABLE_0,
        ));
    }
}
impl Destructible for std___cpp2rust_callable_base_void__P_ptr__int_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___cpp2rust_callable_base_void__P_ptr__int_);
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_void__P_ptr__int_::__VTABLE_0,
        ));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std___cpp2rust_callable_base_void__P_ref__int_ {
    pub __vptr: VPtr<std___cpp2rust_callable_base_void__P_ref__int__VTable>,
}
pub struct std___cpp2rust_callable_base_void__P_ref__int__VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(
        *mut std___cpp2rust_callable_base_void__P_ref__int_,
        ::std::any::TypeId,
    ) -> *mut (),
    pub __delete: unsafe fn(*mut std___cpp2rust_callable_base_void__P_ref__int_),
    pub call:
        unsafe fn(LvalueRef<std___cpp2rust_callable_base_void__P_ref__int_>, LvalueRef<P>, i32),
    pub clone: unsafe fn(
        LvalueRef<Const<std___cpp2rust_callable_base_void__P_ref__int_>>,
    ) -> *mut std___cpp2rust_callable_base_void__P_ref__int_,
}
impl std___cpp2rust_callable_base_void__P_ref__int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_void__P_ref__int__VTable =
        std___cpp2rust_callable_base_void__P_ref__int__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_base_void__P_ref__int_>(
                c"St24__cpp2rust_callable_baseIvJR1PiEE",
            ),
            __cast: |__this, __type| unsafe {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                if __type
                    == ::std::any::TypeId::of::<std___cpp2rust_callable_base_void__P_ref__int_>()
                {
                    return __p.cast();
                }
                ::core::ptr::null_mut()
            },
            __delete: |_| pure_virtual_call(),
            call: |__this, __a0, __a1| pure_virtual_call(),
            clone: |__this| pure_virtual_call(),
        };
    pub unsafe fn call_virtual(
        this: LvalueRef<std___cpp2rust_callable_base_void__P_ref__int_>,
        __a0: LvalueRef<P>,
        __a1: i32,
    ) {
        let __f = (*(this.as_ptr() as *mut std___cpp2rust_callable_base_void__P_ref__int_))
            .__vptr
            .get()
            .call;
        __f(this, __a0, __a1)
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_void__P_ref__int_>>,
    ) -> *mut std___cpp2rust_callable_base_void__P_ref__int_ {
        let __f = (*(this.as_ptr() as *const std___cpp2rust_callable_base_void__P_ref__int_))
            .__vptr
            .get()
            .clone;
        __f(this)
    }
}
impl Polymorphic for std___cpp2rust_callable_base_void__P_ref__int_ {
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut std___cpp2rust_callable_base_void__P_ref__int_,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut std___cpp2rust_callable_base_void__P_ref__int_);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___cpp2rust_callable_base_void__P_ref__int_ {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_callable_base_void__P_ref__int_) {
        let __p = (__p as *mut std___cpp2rust_callable_base_void__P_ref__int_);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_void__P_ref__int_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_callable_base_void__P_ref__int_>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std___cpp2rust_callable_base_void__P_ref__int_);
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_void__P_ref__int_::__VTABLE_0,
        ));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_void__P_ref__int_::__VTABLE_0,
        ));
    }
}
impl Destructible for std___cpp2rust_callable_base_void__P_ref__int_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___cpp2rust_callable_base_void__P_ref__int_);
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_void__P_ref__int_::__VTABLE_0,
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
pub struct std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_ {
    pub __base: std___cpp2rust_callable_base_void__P_ptr__int_,
    f_: MemberFunctionPointer<Option<unsafe fn(LvalueRef<P>, i32)>>,
}
impl std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_void__P_ptr__int__VTable =
        std___cpp2rust_callable_base_void__P_ptr__int__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_>(
                c"St19__cpp2rust_callableIM1PFviEvJPS0_iEE",
            ),
            __cast: |__this, __type| unsafe {
                let __p = (derived_ptr!(
                    __this,
                    std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_,
                    __base
                )
                    as *mut std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_);
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                if __type
                    == ::std::any::TypeId::of::<
                        std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_,
                    >()
                {
                    return __p.cast();
                }
                if __type
                    == ::std::any::TypeId::of::<std___cpp2rust_callable_base_void__P_ptr__int_>()
                {
                    return (base_ptr!(__p, __base)
                        as *mut std___cpp2rust_callable_base_void__P_ptr__int_)
                        .cast();
                }
                ::core::ptr::null_mut()
            },
            __delete: |__this| unsafe {
                let __p = (derived_ptr!(
                    __this,
                    std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_,
                    __base
                )
                    as *mut std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_);
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p));
            },
            call: |__this, __a0, __a1| unsafe {
                std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_::call(
                    LvalueRef::bind(
                        (derived_ptr!(
                            (__this.as_ptr()
                                as *mut std___cpp2rust_callable_base_void__P_ptr__int_),
                            std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_,
                            __base
                        )
                            as *mut std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_),
                    ),
                    __a0,
                    __a1,
                )
            },
            clone: |__this| unsafe {
                std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_::clone(
                    LvalueRef::bind(
                        (derived_ptr!(
                            (__this.as_ptr()
                                as *const std___cpp2rust_callable_base_void__P_ptr__int_),
                            std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_,
                            __base
                        )
                            as *const std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_),
                    ),
                )
            },
        };
    pub unsafe fn call_virtual(
        this: LvalueRef<std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_>,
        __a0: *mut P,
        __a1: i32,
    ) {
        std___cpp2rust_callable_base_void__P_ptr__int_::call_virtual(
            LvalueRef::bind(
                (base_ptr!(
                    (this.as_ptr()
                        as *mut std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_),
                    __base
                ) as *mut std___cpp2rust_callable_base_void__P_ptr__int_),
            ),
            __a0,
            __a1,
        )
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_>>,
    ) -> *mut std___cpp2rust_callable_base_void__P_ptr__int_ {
        std___cpp2rust_callable_base_void__P_ptr__int_::clone_virtual(LvalueRef::bind(
            (base_ptr!(
                (this.as_ptr()
                    as *const std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_),
                __base
            ) as *const std___cpp2rust_callable_base_void__P_ptr__int_),
        ))
    }
}
impl Upcast<std___cpp2rust_callable_base_void__P_ptr__int_>
    for std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_,
    ) -> *mut std___cpp2rust_callable_base_void__P_ptr__int_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_void__P_ptr__int_)
    }
}
impl Downcast<std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_>
    for std___cpp2rust_callable_base_void__P_ptr__int_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_callable_base_void__P_ptr__int_,
    ) -> *mut std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_,
            __base
        ) as *mut std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_)
    }
}
impl Polymorphic for std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_ {
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_void__P_ptr__int_);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_ {
    unsafe fn delete_virtual(
        __p: *mut std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_,
    ) {
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_void__P_ptr__int_);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        f: LvalueRef<Const<MemberFunctionPointer<Option<unsafe fn(LvalueRef<P>, i32)>>>>,
    ) {
        let f = (f.as_ptr() as *const MemberFunctionPointer<Option<unsafe fn(LvalueRef<P>, i32)>>);
        std___cpp2rust_callable_base_void__P_ptr__int_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*f));
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        f: RvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<P>, i32)>>>,
    ) {
        let f = (f.as_ptr() as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<P>, i32)>>);
        std___cpp2rust_callable_base_void__P_ptr__int_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*f));
    }
    pub unsafe fn call(this: LvalueRef<Self>, mut args_0: *mut P, mut args_1: i32) {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_);
        {
            __invoke_9(
                LvalueRef::bind(&mut (*this).f_),
                RvalueRef::bind(&mut args_0),
                RvalueRef::bind(&mut args_1),
            );
            return;
        }
    }
    pub unsafe fn clone(
        this: LvalueRef<Const<Self>>,
    ) -> *mut std___cpp2rust_callable_base_void__P_ptr__int_ {
        let this =
            (this.as_ptr() as *const std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_);
        return (base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_ =
                    Box::leak(Box::new(
                        <std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_>::zero_init(),
                    ));
                std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_::constructor_1(
                    __p,
                    LvalueRef::bind(&(*this).f_),
                );
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_void__P_ptr__int_);
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_>>,
    ) {
        let _a0 =
            (_a0.as_ptr() as *const std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_);
        std___cpp2rust_callable_base_void__P_ptr__int_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*_a0).f_);
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_>,
    ) {
        let _a0 =
            (_a0.as_ptr() as *mut std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_);
        std___cpp2rust_callable_base_void__P_ptr__int_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_::__VTABLE_0,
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
pub struct std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_ {
    pub __base: std___cpp2rust_callable_base_void__P_ref__int_,
    f_: MemberFunctionPointer<Option<unsafe fn(LvalueRef<P>, i32)>>,
}
impl std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_void__P_ref__int__VTable =
        std___cpp2rust_callable_base_void__P_ref__int__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_>(
                c"St19__cpp2rust_callableIM1PFviEvJRS0_iEE",
            ),
            __cast: |__this, __type| unsafe {
                let __p = (derived_ptr!(
                    __this,
                    std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_,
                    __base
                )
                    as *mut std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_);
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                if __type
                    == ::std::any::TypeId::of::<
                        std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_,
                    >()
                {
                    return __p.cast();
                }
                if __type
                    == ::std::any::TypeId::of::<std___cpp2rust_callable_base_void__P_ref__int_>()
                {
                    return (base_ptr!(__p, __base)
                        as *mut std___cpp2rust_callable_base_void__P_ref__int_)
                        .cast();
                }
                ::core::ptr::null_mut()
            },
            __delete: |__this| unsafe {
                let __p = (derived_ptr!(
                    __this,
                    std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_,
                    __base
                )
                    as *mut std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_);
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p));
            },
            call: |__this, __a0, __a1| unsafe {
                std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_::call(
                    LvalueRef::bind(
                        (derived_ptr!(
                            (__this.as_ptr()
                                as *mut std___cpp2rust_callable_base_void__P_ref__int_),
                            std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_,
                            __base
                        )
                            as *mut std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_),
                    ),
                    __a0,
                    __a1,
                )
            },
            clone: |__this| unsafe {
                std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_::clone(
                    LvalueRef::bind(
                        (derived_ptr!(
                            (__this.as_ptr()
                                as *const std___cpp2rust_callable_base_void__P_ref__int_),
                            std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_,
                            __base
                        )
                            as *const std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_),
                    ),
                )
            },
        };
    pub unsafe fn call_virtual(
        this: LvalueRef<std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_>,
        __a0: LvalueRef<P>,
        __a1: i32,
    ) {
        std___cpp2rust_callable_base_void__P_ref__int_::call_virtual(
            LvalueRef::bind(
                (base_ptr!(
                    (this.as_ptr()
                        as *mut std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_),
                    __base
                ) as *mut std___cpp2rust_callable_base_void__P_ref__int_),
            ),
            __a0,
            __a1,
        )
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_>>,
    ) -> *mut std___cpp2rust_callable_base_void__P_ref__int_ {
        std___cpp2rust_callable_base_void__P_ref__int_::clone_virtual(LvalueRef::bind(
            (base_ptr!(
                (this.as_ptr()
                    as *const std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_),
                __base
            ) as *const std___cpp2rust_callable_base_void__P_ref__int_),
        ))
    }
}
impl Upcast<std___cpp2rust_callable_base_void__P_ref__int_>
    for std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_,
    ) -> *mut std___cpp2rust_callable_base_void__P_ref__int_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_void__P_ref__int_)
    }
}
impl Downcast<std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_>
    for std___cpp2rust_callable_base_void__P_ref__int_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_callable_base_void__P_ref__int_,
    ) -> *mut std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_,
            __base
        ) as *mut std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_)
    }
}
impl Polymorphic for std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_ {
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_void__P_ref__int_);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_ {
    unsafe fn delete_virtual(
        __p: *mut std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_,
    ) {
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_void__P_ref__int_);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        f: LvalueRef<Const<MemberFunctionPointer<Option<unsafe fn(LvalueRef<P>, i32)>>>>,
    ) {
        let f = (f.as_ptr() as *const MemberFunctionPointer<Option<unsafe fn(LvalueRef<P>, i32)>>);
        std___cpp2rust_callable_base_void__P_ref__int_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*f));
    }
    pub unsafe fn call(this: LvalueRef<Self>, args_0: LvalueRef<P>, mut args_1: i32) {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_);
        let args_0 = (args_0.as_ptr() as *mut P);
        {
            __invoke_10(
                LvalueRef::bind(&mut (*this).f_),
                LvalueRef::bind(args_0),
                RvalueRef::bind(&mut args_1),
            );
            return;
        }
    }
    pub unsafe fn clone(
        this: LvalueRef<Const<Self>>,
    ) -> *mut std___cpp2rust_callable_base_void__P_ref__int_ {
        let this =
            (this.as_ptr() as *const std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_);
        return (base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_ =
                    Box::leak(Box::new(
                        <std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_>::zero_init(),
                    ));
                std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_::constructor_1(
                    __p,
                    LvalueRef::bind(&(*this).f_),
                );
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_void__P_ref__int_);
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_>>,
    ) {
        let _a0 =
            (_a0.as_ptr() as *const std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_);
        std___cpp2rust_callable_base_void__P_ref__int_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*_a0).f_);
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_>,
    ) {
        let _a0 =
            (_a0.as_ptr() as *mut std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_);
        std___cpp2rust_callable_base_void__P_ref__int_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*_a0).f_);
    }
}
impl std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1__ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
    ) {
        let first = (first.as_ptr() as *const std___cpp2rust_placeholder_1_);
        (&raw mut (*this).__base).write(<std___cpp2rust_tuple_elements_1_>::default());
        (&raw mut (*this).element).write((*first));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1__ {
    pub __base: std___cpp2rust_tuple_elements_1_,
    pub element: std___cpp2rust_placeholder_1_,
}
impl Upcast<std___cpp2rust_tuple_elements_1_>
    for std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1__,
    ) -> *mut std___cpp2rust_tuple_elements_1_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_1_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1__>
    for std___cpp2rust_tuple_elements_1_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_1_,
    ) -> *mut std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1__,
            __base
        ) as *mut std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1__)
    }
}
impl std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1__ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_1_ {
    __empty: u8,
}
impl std___cpp2rust_tuple_elements_1_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tuple_elements_1_ {
    fn default() -> Self {
        unsafe { std___cpp2rust_tuple_elements_1_ { __empty: 0 } }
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
pub struct std___cpp2rust_indices_0_ {
    __empty: u8,
}
pub unsafe fn __cpp2rust_element_11(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1__>,
) -> LvalueRef<std___cpp2rust_placeholder_1_> {
    let elements =
        (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1__);
    return LvalueRef::bind(&mut (*elements).element);
}
impl std_tuple_std___cpp2rust_placeholder_1__ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        values: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
    ) {
        let values = (values.as_ptr() as *const std___cpp2rust_placeholder_1_);
        std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1__::constructor_2_1(
            &raw mut (*this).__elements,
            <std___cpp2rust_elements_tag>::default(),
            LvalueRef::bind(values),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_std___cpp2rust_placeholder_1__ {
    pub __elements: std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1__,
}
pub unsafe fn get_12(
    t: LvalueRef<std_tuple_std___cpp2rust_placeholder_1__>,
) -> LvalueRef<std___cpp2rust_placeholder_1_> {
    let t = (t.as_ptr() as *mut std_tuple_std___cpp2rust_placeholder_1__);
    return LvalueRef::bind(
        ((__cpp2rust_element_11(LvalueRef::bind(&mut (*t).__elements))).as_ptr()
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
pub static mut _1_13: std::cell::LazyCell<std___cpp2rust_placeholder_1_> =
    std::cell::LazyCell::new(|| unsafe { <std___cpp2rust_placeholder_1_>::default() });
impl std___cpp2rust_bind_const_std_basic_string_char__ref_P_ptr____const__std___cpp2rust_placeholder_1__ { pub unsafe fn constructor_1_1 ( this: *mut Self , mut _a0: std___cpp2rust_elements_tag , f: RvalueRef<MemberFunctionPointer< Option<unsafe fn(LvalueRef<Const<P >>,) -> LvalueRef<Const<Vec<libc::c_char> >>> > >, bound: LvalueRef<Const<std___cpp2rust_placeholder_1_ >>, ) { let f = (f.as_ptr() as *mut MemberFunctionPointer< Option<unsafe fn(LvalueRef<Const<P >>,) -> LvalueRef<Const<Vec<libc::c_char> >>> > ); let bound = (bound.as_ptr() as *const std___cpp2rust_placeholder_1_ ); (&raw mut (*this).f_).write(( * f ) ); std_tuple_std___cpp2rust_placeholder_1__::constructor_2_1(&raw mut (*this).bound_, LvalueRef::bind(bound )) ;
} }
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
pub struct std___cpp2rust_bind_const_std_basic_string_char__ref_P_ptr____const__std___cpp2rust_placeholder_1__
{
    f_: MemberFunctionPointer<
        Option<unsafe fn(LvalueRef<Const<P>>) -> LvalueRef<Const<Vec<libc::c_char>>>>,
    >,
    bound_: std_tuple_std___cpp2rust_placeholder_1__,
}
impl std___cpp2rust_bind_const_std_basic_string_char__ref_P_ptr____const__std___cpp2rust_placeholder_1__ { pub unsafe fn operator_call_2_struct_P_ref ( this: LvalueRef<Self> , args: LvalueRef<P >, ) -> LvalueRef<Const<Vec<libc::c_char> >> { let this = (this.as_ptr() as *mut std___cpp2rust_bind_const_std_basic_string_char__ref_P_ptr____const__std___cpp2rust_placeholder_1__ ); let args = (args.as_ptr() as *mut P ); return LvalueRef ::bind ( ((std___cpp2rust_bind_const_std_basic_string_char__ref_P_ptr____const__std___cpp2rust_placeholder_1__ :: __call_4_0_struct_P_ref ( LvalueRef::bind(this ) , <std___cpp2rust_indices_0_ >::default() , LvalueRef ::bind ( args ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) ;
} unsafe fn __call_4_0_struct_P_ref ( this: LvalueRef<Self> , mut _a0 : std___cpp2rust_indices_0_ , args: LvalueRef<P >, ) -> LvalueRef<Const<Vec<libc::c_char> >> { let this = (this.as_ptr() as *mut std___cpp2rust_bind_const_std_basic_string_char__ref_P_ptr____const__std___cpp2rust_placeholder_1__ ); let args = (args.as_ptr() as *mut P ); return LvalueRef ::bind ( ((( { let _f: *mut MemberFunctionPointer< Option<unsafe fn(LvalueRef<Const<P >>,) -> LvalueRef<Const<Vec<libc::c_char> >>> >  = & mut ( * this ) . f_ ; let _args: *mut P  = ((std___cpp2rust_bound_std___cpp2rust_placeholder_1___void_::get_1_struct_P_ref ( LvalueRef ::bind ( ((get_12 ( LvalueRef ::bind ( & mut ( * this ) . bound_ ) , ) ).as_ptr() as *mut std___cpp2rust_placeholder_1_ ) ) , LvalueRef ::bind ( args ) , ) ).as_ptr() as *mut P ) ; __invoke_8 ( LvalueRef ::bind ( _f ) , LvalueRef ::bind ( _args ) , ) } ) ).as_ptr() as *const Vec<libc::c_char> ) ) ;
} }
pub unsafe fn __cpp2rust_nth_argument_14(arg: LvalueRef<P>) -> LvalueRef<P> {
    let arg = (arg.as_ptr() as *mut P);
    {
        return LvalueRef::bind(arg);
    }
    panic!("ub: non-void function does not return a value")
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_1___result_P_ref_ {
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
    pub unsafe fn get_1_struct_P_ref(
        _a0: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
        args: LvalueRef<P>,
    ) -> LvalueRef<P> {
        let _a0 = (_a0.as_ptr() as *const std___cpp2rust_placeholder_1_);
        let args = (args.as_ptr() as *mut P);
        return LvalueRef::bind(
            ((__cpp2rust_nth_argument_14(LvalueRef::bind(args))).as_ptr() as *mut P),
        );
    }
}
impl std___cpp2rust_bind_const_std_basic_string_char__ref_P_ptr____const__std___cpp2rust_placeholder_1__ { }pub unsafe fn bind_15 ( f: RvalueRef<MemberFunctionPointer< Option<unsafe fn(LvalueRef<Const<P >>,) -> LvalueRef<Const<Vec<libc::c_char> >>> > >, args: LvalueRef<Const<std___cpp2rust_placeholder_1_ >>, ) -> std___cpp2rust_bind_const_std_basic_string_char__ref_P_ptr____const__std___cpp2rust_placeholder_1__{
    let f = (f.as_ptr()
        as *mut MemberFunctionPointer<
            Option<unsafe fn(LvalueRef<Const<P>>) -> LvalueRef<Const<Vec<libc::c_char>>>>,
        >);
    let args = (args.as_ptr() as *const std___cpp2rust_placeholder_1_);
    return {
        let mut __v: std___cpp2rust_bind_const_std_basic_string_char__ref_P_ptr____const__std___cpp2rust_placeholder_1__  = ZeroInitialization::zero_init();
        std___cpp2rust_bind_const_std_basic_string_char__ref_P_ptr____const__std___cpp2rust_placeholder_1__::constructor_1_1(&raw mut __v, <std___cpp2rust_elements_tag >::default() , RvalueRef::bind(f ), LvalueRef::bind(args )) ;
        __v
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_mem_fn_bool__P_ptr__const_P_ref__const_ {
    member_:
        MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<P>>, LvalueRef<Const<P>>) -> bool>>,
}
impl std___cpp2rust_mem_fn_bool__P_ptr__const_P_ref__const_ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut member: MemberFunctionPointer<
            Option<unsafe fn(LvalueRef<Const<P>>, LvalueRef<Const<P>>) -> bool>,
        >,
    ) {
        (&raw mut (*this).member_).write(member);
    }
    pub unsafe fn operator_call_2_struct_P_ref_struct_P_ref(
        this: LvalueRef<Const<Self>>,
        args_0: LvalueRef<P>,
        args_1: LvalueRef<P>,
    ) -> bool {
        let this = (this.as_ptr() as *const std___cpp2rust_mem_fn_bool__P_ptr__const_P_ref__const_);
        let args_0 = (args_0.as_ptr() as *mut P);
        let args_1 = (args_1.as_ptr() as *mut P);
        return ({
            let _args_1: *mut P = args_0;
            let _args_2: *mut P = args_1;
            __invoke_6(
                LvalueRef::bind(&(*this).member_),
                LvalueRef::bind(_args_1),
                LvalueRef::bind(_args_2),
            )
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_mem_fn_std_basic_string_char__P_ptr_ {
    member_: DataMemberPointer,
}
impl std___cpp2rust_mem_fn_std_basic_string_char__P_ptr_ {
    pub unsafe fn constructor_1(this: *mut Self, mut member: DataMemberPointer) {
        (&raw mut (*this).member_).write(member);
    }
    pub unsafe fn operator_call_2_struct_P_ref(
        this: LvalueRef<Const<Self>>,
        args: LvalueRef<P>,
    ) -> LvalueRef<Vec<libc::c_char>> {
        let this = (this.as_ptr() as *const std___cpp2rust_mem_fn_std_basic_string_char__P_ptr_);
        let args = (args.as_ptr() as *mut P);
        return LvalueRef::bind(
            ((__invoke_7(LvalueRef::bind(&(*this).member_), LvalueRef::bind(args))).as_ptr()
                as *mut Vec<libc::c_char>),
        );
    }
}
pub unsafe fn mem_fn_16(
    mut member: MemberFunctionPointer<
        Option<unsafe fn(LvalueRef<Const<P>>, LvalueRef<Const<P>>) -> bool>,
    >,
) -> std___cpp2rust_mem_fn_bool__P_ptr__const_P_ref__const_ {
    return {
        let mut __v: std___cpp2rust_mem_fn_bool__P_ptr__const_P_ref__const_ =
            ZeroInitialization::zero_init();
        std___cpp2rust_mem_fn_bool__P_ptr__const_P_ref__const_::constructor_1(&raw mut __v, member);
        __v
    };
}
pub unsafe fn mem_fn_17(
    mut member: DataMemberPointer,
) -> std___cpp2rust_mem_fn_std_basic_string_char__P_ptr_ {
    return {
        let mut __v: std___cpp2rust_mem_fn_std_basic_string_char__P_ptr_ =
            ZeroInitialization::zero_init();
        std___cpp2rust_mem_fn_std_basic_string_char__P_ptr_::constructor_1(&raw mut __v, member);
        __v
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_P_ {
    __empty: u8,
}
impl std_default_delete_P_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut P) {
        let this = (this.as_ptr() as *const std_default_delete_P_);
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(((::std::mem::size_of::<P>()) > (0_usize)), "sizeof(T) > 0");;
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
pub struct std___unique_ptr_data_P_ptr__std_default_delete_P___true_ {
    pub pointer_: *mut P,
}
impl std___unique_ptr_data_P_ptr__std_default_delete_P___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut P) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut P) {
        let this =
            (this.as_ptr() as *mut std___unique_ptr_data_P_ptr__std_default_delete_P___true_);
        let mut deleter: std_default_delete_P_ = <std_default_delete_P_>::default();
        std_default_delete_P_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
}
impl std_unique_ptr_P__std_default_delete_P__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut P) {
        std___unique_ptr_data_P_ptr__std_default_delete_P___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_P__std_default_delete_P__ {
    data_: std___unique_ptr_data_P_ptr__std_default_delete_P___true_,
}
impl std_unique_ptr_P__std_default_delete_P__ {
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<P> {
        let this = (this.as_ptr() as *const std_unique_ptr_P__std_default_delete_P__);
        return LvalueRef::bind(&mut (*(*this).data_.pointer_));
    }
}
impl Destructible for std_unique_ptr_P__std_default_delete_P__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_unique_ptr_P__std_default_delete_P__);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut P = (*this).data_.pointer_;
                std___unique_ptr_data_P_ptr__std_default_delete_P___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
pub unsafe fn make_unique_18(
    __return: *mut std_unique_ptr_P__std_default_delete_P__,
    args_0: *const [libc::c_char; 4],
    args_1: RvalueRef<i32>,
) {
    let args_1 = (args_1.as_ptr() as *mut i32);
    std_unique_ptr_P__std_default_delete_P__::constructor_3_1(__return, {
        let __p: *mut P = Box::leak(Box::new(<P>::zero_init()));
        {
            temporary!(__tmp_0: Vec<libc::c_char> = ZeroInitialization::zero_init());
            P::constructor_1(
                __p,
                ParameterObject::bind(temporary!(
                    __tmp_0 = {
                        let mut __tmp_1 = { (*args_0).as_ptr() };
                        std::slice::from_raw_parts(
                            (__tmp_1),
                            (0..).take_while(|&i| *(__tmp_1).add(i) != 0).count() + 1,
                        )
                        .to_vec()
                    }
                )),
                (*args_1),
            )
        };
        __p
    });
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct P {
    pub name: Vec<libc::c_char>,
    pub age: i32,
}
impl P {
    pub unsafe fn constructor_1(
        this: *mut Self,
        n: ParameterObject<Vec<libc::c_char>>,
        mut a: i32,
    ) {
        let n = (n.as_ptr() as *mut Vec<libc::c_char>);
        (&raw mut (*this).name).write((*n).clone());
        (&raw mut (*this).age).write(a);
    }
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Vec<libc::c_char>>> {
        let this = (this.as_ptr() as *const P);
        return LvalueRef::bind(&(*this).name);
    }
    pub unsafe fn older(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<P>>) -> bool {
        let this = (this.as_ptr() as *const P);
        let o = (o.as_ptr() as *const P);
        return (((*this).age) > ((*o).age));
    }
    pub unsafe fn grow(this: LvalueRef<Self>, mut n: i32) {
        let this = (this.as_ptr() as *mut P);
        (*this).age += n;
    }
    pub unsafe fn self_(this: LvalueRef<Self>) -> LvalueRef<P> {
        let this = (this.as_ptr() as *mut P);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn refq_6(this: LvalueRef<Self>) -> i32 {
        let this = (this.as_ptr() as *mut P);
        return 1;
    }
    pub unsafe fn refq_7(this: RvalueRef<Self>) -> i32 {
        let this = (this.as_ptr() as *mut P);
        return 2;
    }
    pub unsafe fn st(mut x: i32) -> i32 {
        return x;
    }
    pub unsafe fn operator_add(this: LvalueRef<Self>, mut x: i32) -> i32 {
        let this = (this.as_ptr() as *mut P);
        return (((*this).age) + (x));
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<P>) {
        let _a0 = (_a0.as_ptr() as *mut P);
        (&raw mut (*this).name).write(std::mem::replace((&mut (*_a0).name), vec![0]));
        (&raw mut (*this).age).write((*_a0).age);
    }
    pub unsafe fn as_9_double(this: LvalueRef<Const<Self>>, mut x: f64) -> f64 {
        let this = (this.as_ptr() as *const P);
        return ((x) + ((*this).age as f64));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Machine {
    state_: i32,
    current_: MemberFunctionPointer<Option<unsafe fn(LvalueRef<Machine>, libc::c_char)>>,
    log_: Vec<libc::c_char>,
}
impl Machine {
    unsafe fn idle(this: LvalueRef<Self>, mut c: libc::c_char) {
        let this = (this.as_ptr() as *mut Machine);
        if ((c as i32) == (('s' as libc::c_char) as i32)) {
            (*this).current_ = MemberFunctionPointer::new(Some(
                Machine::running as unsafe fn(LvalueRef<Machine>, libc::c_char),
            ));
            {
                let __s = ::std::slice::from_raw_parts(
                    (c"start ".as_ptr()),
                    libc::strlen((c"start ".as_ptr())),
                )
                .to_vec();
                ((*this).log_).append_chars(&__s);
            };
        }
    }
    unsafe fn running(this: LvalueRef<Self>, mut c: libc::c_char) {
        let this = (this.as_ptr() as *mut Machine);
        (*this).state_.prefix_inc();
        if ((c as i32) == (('e' as libc::c_char) as i32)) {
            (*this).current_ = MemberFunctionPointer::new(Some(
                Machine::idle as unsafe fn(LvalueRef<Machine>, libc::c_char),
            ));
            {
                let __s = ::std::slice::from_raw_parts(
                    (c"end ".as_ptr()),
                    libc::strlen((c"end ".as_ptr())),
                )
                .to_vec();
                ((*this).log_).append_chars(&__s);
            };
        }
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).state_).write(0);
        (&raw mut (*this).current_).write(MemberFunctionPointer::new(Some(
            Machine::idle as unsafe fn(LvalueRef<Machine>, libc::c_char),
        )));
        (&raw mut (*this).log_).write(vec![0]);
    }
    pub unsafe fn feed(this: LvalueRef<Self>, mut s: *const libc::c_char) {
        let this = (this.as_ptr() as *mut Machine);
        'loop_: while ((*s) != 0) {
            ({
                let _arg0: *mut Machine = &mut (*this);
                (*this)
                    .current_
                    .call(LvalueRef::bind(_arg0), (*s.postfix_inc()))
            });
        }
        libc::printf(
            c"%d %s\n".as_ptr() as *const libc::c_char,
            ((*this).state_),
            (((*this).log_).as_ptr()),
        );
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<Machine>) {
        let _a0 = (_a0.as_ptr() as *mut Machine);
        (&raw mut (*this).state_).write((*_a0).state_);
        (&raw mut (*this).current_).write((*_a0).current_);
        (&raw mut (*this).log_).write(std::mem::replace((&mut (*_a0).log_), vec![0]));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Conv {
    __empty: u8,
}
impl Conv {
    pub unsafe fn to_i32(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const Conv);
        return 5;
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(p, (P), |p| {
        temporary!(__tmp_2: Vec<libc::c_char> = ZeroInitialization::zero_init());
        P::constructor_1(
            p,
            ParameterObject::bind(temporary!(
                __tmp_2 = std::slice::from_raw_parts(
                    (c"ann".as_ptr()),
                    (0..)
                        .take_while(|&i| *(c"ann".as_ptr()).add(i) != 0)
                        .count()
                        + 1
                )
                .to_vec()
            )),
            30,
        )
    });
    object!(q, (P), |q| {
        temporary!(__tmp_3: Vec<libc::c_char> = ZeroInitialization::zero_init());
        P::constructor_1(
            q,
            ParameterObject::bind(temporary!(
                __tmp_3 = std::slice::from_raw_parts(
                    (c"bob".as_ptr()),
                    (0..)
                        .take_while(|&i| *(c"bob".as_ptr()).add(i) != 0)
                        .count()
                        + 1
                )
                .to_vec()
            )),
            25,
        )
    });
    let mut g: MemberFunctionPointer<
        Option<unsafe fn(LvalueRef<Const<P>>) -> LvalueRef<Const<Vec<libc::c_char>>>>,
    > = MemberFunctionPointer::new(Some(
        P::get as unsafe fn(LvalueRef<Const<P>>) -> LvalueRef<Const<Vec<libc::c_char>>>,
    ));
    libc::printf(
        c"%s %s\n".as_ptr() as *const libc::c_char,
        ((*((g.call(LvalueRef::bind(&p))).as_ptr() as *const Vec<libc::c_char>)).as_ptr()),
        ((*((g.call(LvalueRef::bind(&q))).as_ptr() as *const Vec<libc::c_char>)).as_ptr()),
    );
    let mut grow: MemberFunctionPointer<Option<unsafe fn(LvalueRef<P>, i32)>> =
        MemberFunctionPointer::new(Some(P::grow as unsafe fn(LvalueRef<P>, i32)));
    grow.call(LvalueRef::bind(&mut p), 4);
    let mut ptr: *mut P = (&mut q as *mut P);
    grow.call(LvalueRef::bind(&mut (*ptr)), 2);
    libc::printf(c"%d %d\n".as_ptr() as *const libc::c_char, (p.age), (q.age));
    {
        temporary!(__tmp_4: std___cpp2rust_mem_fn_bool__P_ptr__const_P_ref__const_ = ZeroInitialization::zero_init());
        libc:: printf ( c"%d\n" .as_ptr() as *const libc::c_char , ( ( std___cpp2rust_mem_fn_bool__P_ptr__const_P_ref__const_ :: operator_call_2_struct_P_ref_struct_P_ref ( LvalueRef::bind(& ( * (temporary!(__tmp_4 = mem_fn_16 ( MemberFunctionPointer::new ( Some(P::older as unsafe fn(LvalueRef<Const<P >>,LvalueRef<Const<P >>,) -> bool ) ) , ) ) ) ) ) , LvalueRef ::bind ( & mut p ) , LvalueRef ::bind ( & mut q ) , ) as i32 ) ) , )
    };
    let mut s: MemberFunctionPointer<Option<unsafe fn(LvalueRef<P>) -> LvalueRef<P>>> =
        MemberFunctionPointer::new(Some(P::self_ as unsafe fn(LvalueRef<P>) -> LvalueRef<P>));
    (*((s.call(LvalueRef::bind(&mut p))).as_ptr() as *mut P)).age = 1;
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, (p.age));
    let mut l: MemberFunctionPointer<Option<unsafe fn(LvalueRef<P>) -> i32>> =
        MemberFunctionPointer::new(Some(P::refq_6 as unsafe fn(LvalueRef<P>) -> i32));
    let mut r: MemberFunctionPointer<Option<unsafe fn(RvalueRef<P>) -> i32>> =
        MemberFunctionPointer::new(Some(P::refq_7 as unsafe fn(RvalueRef<P>) -> i32));
    {
        temporary!(__tmp_6: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_5: P = ZeroInitialization::zero_init());
        libc::printf(
            c"%d %d\n".as_ptr() as *const libc::c_char,
            (l.call(LvalueRef::bind(&mut p))),
            (r.call(RvalueRef::bind(temporary!(
                __tmp_5,
                P::constructor_1(
                    &raw mut __tmp_5,
                    ParameterObject::bind(temporary!(
                        __tmp_6 = std::slice::from_raw_parts(
                            (c"x".as_ptr()),
                            (0..).take_while(|&i| *(c"x".as_ptr()).add(i) != 0).count() + 1
                        )
                        .to_vec()
                    )),
                    1
                )
            )))),
        )
    };
    let mut as_: MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<P>>, f64) -> f64>> =
        MemberFunctionPointer::new(Some(
            P::as_9_double as unsafe fn(LvalueRef<Const<P>>, f64) -> f64,
        ));
    libc::printf(
        c"%.1f\n".as_ptr() as *const libc::c_char,
        (as_.call(LvalueRef::bind(&p), 1.5_f64)),
    );
    let mut plus: MemberFunctionPointer<Option<unsafe fn(LvalueRef<P>, i32) -> i32>> =
        MemberFunctionPointer::new(Some(P::operator_add as unsafe fn(LvalueRef<P>, i32) -> i32));
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (plus.call(LvalueRef::bind(&mut p), 3)),
    );
    {
        temporary!(__tmp_7: Machine = ZeroInitialization::zero_init());
        Machine::feed(
            LvalueRef::bind(
                &mut (*(temporary!(__tmp_7, Machine::constructor_1(&raw mut __tmp_7)))),
            ),
            c"xsabes1".as_ptr(),
        )
    };
    object!(
        ops,
        (
            Map<
                Vec<libc::c_char>,
                (
                    Vec<libc::c_char>,
                    MemberFunctionPointer<Option<unsafe fn(LvalueRef<P>, i32)>>
                ),
            >
        ),
        |ops| {
            temporary!(__tmp_9: [ (Vec<libc::c_char>, MemberFunctionPointer< Option<unsafe fn(LvalueRef<P >,i32 ,)> >) ; 1] = ZeroInitialization::zero_init());
            temporary!(__tmp_8: CxxInitializerList<(Vec<libc::c_char>, MemberFunctionPointer< Option<unsafe fn(LvalueRef<P >,i32 ,)> >)> = ZeroInitialization::zero_init());
            temporary!(__tmp_10: std_less_std_basic_string_char__ = ZeroInitialization::zero_init());
            temporary!(__tmp_11: CxxAllocator<(Vec<libc::c_char>, MemberFunctionPointer< Option<unsafe fn(LvalueRef<P >,i32 ,)> >)> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_8 = CxxInitializerList::new(
                        (temporary!(
                            __tmp_9 = [(
                                (std::slice::from_raw_parts(
                                    (c"grow".as_ptr()),
                                    (0..)
                                        .take_while(|&i| *(c"grow".as_ptr()).add(i) != 0)
                                        .count()
                                        + 1
                                )
                                .to_vec()),
                                (MemberFunctionPointer::new(Some(
                                    P::grow as unsafe fn(LvalueRef<P>, i32)
                                )))
                            ),]
                        )
                            as *const (
                                Vec<libc::c_char>,
                                MemberFunctionPointer<Option<unsafe fn(LvalueRef<P>, i32)>>
                            )),
                        1
                    )
                );
                temporary!(__tmp_10 = <std_less_std_basic_string_char__>::default());
                temporary!(__tmp_11 = CxxAllocator::zero_init());
                map_construct_19(
                    ops,
                    ParameterObject::bind(&mut __tmp_8),
                    LvalueRef::bind(&mut __tmp_10),
                    LvalueRef::bind(&mut __tmp_11),
                )
            })
        }
    );
    {
        temporary!(__tmp_12: Vec<libc::c_char> = ZeroInitialization::zero_init());
        (*(ops).subscript_move(
            (temporary!(
                __tmp_12 = std::slice::from_raw_parts(
                    (c"grow".as_ptr()),
                    (0..)
                        .take_while(|&i| *(c"grow".as_ptr()).add(i) != 0)
                        .count()
                        + 1
                )
                .to_vec()
            )),
            || MemberFunctionPointer::null(),
        ))
        .call(LvalueRef::bind(&mut p), 10)
    };
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, (p.age));
    object!(v, (CxxVector<P>), |v| {
        temporary!(__tmp_13: [ P ; 2] = ZeroInitialization::zero_init());
        Constructor::construct(
            (v),
            ((&mut (CxxInitializerList::new(
                (temporary!(__tmp_13 = [p.clone(), q.clone(),]) as *const P),
                2,
            )))
                .bind_parameter_object(),),
        )
    });
    object!(names, (CxxVector<Vec<libc::c_char>>), |names| {
        Constructor::construct((names), ())
    });
    {
        temporary!(__tmp_14: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        temporary!(__tmp_15: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_14 = (v).begin());
            temporary!(__tmp_15 = (v).end());
            transform_20(
                ParameterObject::bind(&mut __tmp_14),
                ParameterObject::bind(&mut __tmp_15),
                back_inserter_0(LvalueRef::bind(&mut names)),
                mem_fn_17(DataMemberPointer::from_offset(
                    ::std::mem::offset_of!(P, name) as isize,
                )),
            )
        })
    };
    libc::printf(
        c"%s %s\n".as_ptr() as *const libc::c_char,
        ((*(names).element((0_usize))).as_ptr()),
        ((*(names).element((1_usize))).as_ptr()),
    );
    object!(u, (std_unique_ptr_P__std_default_delete_P__), |u| {
        temporary!(__tmp_16: i32 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_16 = 3);
            make_unique_18(
                u,
                &std::mem::transmute(*b"uni\0"),
                RvalueRef::bind(&mut __tmp_16),
            )
        })
    });
    libc::printf(
        c"%s\n".as_ptr() as *const libc::c_char,
        ((*((g.call(LvalueRef::bind(
            &(*((std_unique_ptr_P__std_default_delete_P__::operator_deref(LvalueRef::bind(
                &raw const u,
            )))
            .as_ptr() as *mut P)),
        )))
        .as_ptr() as *const Vec<libc::c_char>))
            .as_ptr()),
    );
    let mut bound : std___cpp2rust_bind_const_std_basic_string_char__ref_P_ptr____const__std___cpp2rust_placeholder_1__ = { temporary!(__tmp_17: MemberFunctionPointer< Option<unsafe fn(LvalueRef<Const<P >>,) -> LvalueRef<Const<Vec<libc::c_char> >>> > = ZeroInitialization::zero_init());( { temporary!(__tmp_17 = MemberFunctionPointer::new ( Some(P::get as unsafe fn(LvalueRef<Const<P >>,) -> LvalueRef<Const<Vec<libc::c_char> >>) ) ); bind_15 ( RvalueRef ::bind ( & mut __tmp_17 ) , LvalueRef ::bind ( & (*std::cell::LazyCell::force_mut(&mut *&raw mut _1_13)) ) , ) } ) } ;
    libc:: printf ( c"%s\n" .as_ptr() as *const libc::c_char , ( (( * ((std___cpp2rust_bind_const_std_basic_string_char__ref_P_ptr____const__std___cpp2rust_placeholder_1__ :: operator_call_2_struct_P_ref ( LvalueRef::bind(&raw mut bound ) , LvalueRef ::bind ( & mut q ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) ).as_ptr() ) , ) ;
    object!(fn_, (std_function_void__P_ptr__int__), |fn_| {
        temporary!(__tmp_18: MemberFunctionPointer< Option<unsafe fn(LvalueRef<P >,i32 ,)> > = ZeroInitialization::zero_init());
        std_function_void__P_ptr__int__::constructor_5_1(
            fn_,
            RvalueRef::bind(temporary!(
                __tmp_18 =
                    MemberFunctionPointer::new(Some(P::grow as unsafe fn(LvalueRef<P>, i32)))
            )),
        )
    });
    std_function_void__P_ptr__int__::operator_call(
        LvalueRef::bind(&raw const fn_),
        (&mut q as *mut P),
        3,
    );
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, (q.age));
    let mut none: MemberFunctionPointer<Option<unsafe fn(LvalueRef<P>, i32)>> =
        MemberFunctionPointer::null();
    object!(
        empty,
        std_function_void__P_ref__int__::constructor_5_1(LvalueRef::bind(&mut none))
    );
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (!(!(none).is_null()) as i32),
        (!(std_function_void__P_ref__int__::to_bool(LvalueRef::bind(&raw const empty))) as i32),
    );
    let mut same: bool =
        ((grow) == (MemberFunctionPointer::new(Some(P::grow as unsafe fn(LvalueRef<P>, i32)))));
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, (same as i32));
    0
}pub unsafe fn transform_20 ( first : ParameterObject<RandomAccessIterator<P> > , last : ParameterObject<RandomAccessIterator<P> > , mut out : std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ , mut op : std___cpp2rust_mem_fn_std_basic_string_char__P_ptr_ , ) -> std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____{
    let first = (first.as_ptr() as *mut RandomAccessIterator<P>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<P>);
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ :: operator_assign_2 ( LvalueRef::bind(&raw mut ( * ((std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ :: operator_deref ( LvalueRef::bind(&raw mut out ) , ) ).as_ptr() as *mut std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ ) ) ) , LvalueRef ::bind ( & ( * ((std___cpp2rust_mem_fn_std_basic_string_char__P_ptr_ :: operator_call_2_struct_P_ref ( LvalueRef::bind(&raw const op ) , LvalueRef ::bind ( & mut ( * ((Indirection::indirection((first ).bind_lvalue_const())).as_ptr() as *mut P ) ) ) , ) ).as_ptr() as *mut Vec<libc::c_char> ) ) ) , ) ;
            std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ :: operator_inc_5 ( LvalueRef::bind(&raw mut out ) , ) ;
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    return out;
}
pub unsafe fn map_construct_19(
    __return: *mut Map<
        Vec<libc::c_char>,
        (
            Vec<libc::c_char>,
            MemberFunctionPointer<Option<unsafe fn(LvalueRef<P>, i32)>>,
        ),
    >,
    list: ParameterObject<
        CxxInitializerList<(
            Vec<libc::c_char>,
            MemberFunctionPointer<Option<unsafe fn(LvalueRef<P>, i32)>>,
        )>,
    >,
    _a1: LvalueRef<Const<std_less_std_basic_string_char__>>,
    _a2: LvalueRef<
        Const<
            CxxAllocator<(
                Vec<libc::c_char>,
                MemberFunctionPointer<Option<unsafe fn(LvalueRef<P>, i32)>>,
            )>,
        >,
    >,
) {
    let list = (list.as_ptr()
        as *mut CxxInitializerList<(
            Vec<libc::c_char>,
            MemberFunctionPointer<Option<unsafe fn(LvalueRef<P>, i32)>>,
        )>);
    let _a1 = (_a1.as_ptr() as *const std_less_std_basic_string_char__);
    let _a2 = (_a2.as_ptr()
        as *const CxxAllocator<(
            Vec<libc::c_char>,
            MemberFunctionPointer<Option<unsafe fn(LvalueRef<P>, i32)>>,
        )>);
    let mut map: Map<
        Vec<libc::c_char>,
        (
            Vec<libc::c_char>,
            MemberFunctionPointer<Option<unsafe fn(LvalueRef<P>, i32)>>,
        ),
    > = Map::new();
    let _dtor_map = DestroyGuard::new(&raw mut map);
    {
        let mut __begin0: *const (
            Vec<libc::c_char>,
            MemberFunctionPointer<Option<unsafe fn(LvalueRef<P>, i32)>>,
        ) = (*list).begin();
        let mut __end0: *const (
            Vec<libc::c_char>,
            MemberFunctionPointer<Option<unsafe fn(LvalueRef<P>, i32)>>,
        ) = (*list).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin0).bind_lvalue(),
            (&mut __end0).bind_lvalue_const(),
        ) {
            let value: *const (
                Vec<libc::c_char>,
                MemberFunctionPointer<Option<unsafe fn(LvalueRef<P>, i32)>>,
            ) = &(*__begin0);
            {
                let mut __v: (
                    BidirectionalIterator<(
                        Vec<libc::c_char>,
                        MemberFunctionPointer<Option<unsafe fn(LvalueRef<P>, i32)>>,
                    )>,
                    bool,
                ) = ZeroInitialization::zero_init();
                map_insert_21(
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
pub unsafe fn map_insert_21(
    __return: *mut (
        BidirectionalIterator<(
            Vec<libc::c_char>,
            MemberFunctionPointer<Option<unsafe fn(LvalueRef<P>, i32)>>,
        )>,
        bool,
    ),
    self_: LvalueRef<
        Map<
            Vec<libc::c_char>,
            (
                Vec<libc::c_char>,
                MemberFunctionPointer<Option<unsafe fn(LvalueRef<P>, i32)>>,
            ),
        >,
    >,
    value: LvalueRef<
        Const<(
            Vec<libc::c_char>,
            MemberFunctionPointer<Option<unsafe fn(LvalueRef<P>, i32)>>,
        )>,
    >,
) {
    let self_ = (self_.as_ptr()
        as *mut Map<
            Vec<libc::c_char>,
            (
                Vec<libc::c_char>,
                MemberFunctionPointer<Option<unsafe fn(LvalueRef<P>, i32)>>,
            ),
        >);
    let value = (value.as_ptr()
        as *const (
            Vec<libc::c_char>,
            MemberFunctionPointer<Option<unsafe fn(LvalueRef<P>, i32)>>,
        ));
    __return.write((*self_).emplace(map_emplace_constructed::<
        (
            Vec<libc::c_char>,
            MemberFunctionPointer<Option<unsafe fn(LvalueRef<P>, i32)>>,
        ),
        CxxAllocator<(
            Vec<libc::c_char>,
            MemberFunctionPointer<Option<unsafe fn(LvalueRef<P>, i32)>>,
        )>,
        _,
        _,
    >((
        <LvalueRef<Const<Vec<libc::c_char>>>>::bind(&(*value).0),
        <LvalueRef<Const<MemberFunctionPointer<Option<unsafe fn(LvalueRef<P>, i32)>>>>>::bind(
            &(*value).1,
        ),
    ))));
    return;
}
impl Constructor<(LvalueRef<Const<Self>>,)> for P {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args).clone());
    }
}
impl Constructor<(RvalueRef<Self>,)> for P {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        P::constructor_4(__return, RvalueRef::bind(args));
    }
}
pub struct OrphanRuleMarker;
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(
            Vec<libc::c_char>,
            MemberFunctionPointer<Option<unsafe fn(LvalueRef<P>, i32)>>,
        )>,
        (
            LvalueRef<Const<Vec<libc::c_char>>>,
            LvalueRef<Const<MemberFunctionPointer<Option<unsafe fn(LvalueRef<P>, i32)>>>>,
        ),
        OrphanRuleMarker,
    >
    for (
        Vec<libc::c_char>,
        MemberFunctionPointer<Option<unsafe fn(LvalueRef<P>, i32)>>,
    )
{
    unsafe fn emplace_construct(
        a: LvalueRef<
            CxxAllocator<(
                Vec<libc::c_char>,
                MemberFunctionPointer<Option<unsafe fn(LvalueRef<P>, i32)>>,
            )>,
        >,
        p: *mut (
            Vec<libc::c_char>,
            MemberFunctionPointer<Option<unsafe fn(LvalueRef<P>, i32)>>,
        ),
        __args: (
            LvalueRef<Const<Vec<libc::c_char>>>,
            LvalueRef<Const<MemberFunctionPointer<Option<unsafe fn(LvalueRef<P>, i32)>>>>,
        ),
    ) {
        let (args_2, args_3) = __args;
        let a = (a.as_ptr()
            as *mut CxxAllocator<(
                Vec<libc::c_char>,
                MemberFunctionPointer<Option<unsafe fn(LvalueRef<P>, i32)>>,
            )>);
        let args_2 = (args_2.as_ptr() as *const Vec<libc::c_char>);
        let args_3 =
            (args_3.as_ptr() as *const MemberFunctionPointer<Option<unsafe fn(LvalueRef<P>, i32)>>);
        &({
            let __p: *mut (
                Vec<libc::c_char>,
                MemberFunctionPointer<Option<unsafe fn(LvalueRef<P>, i32)>>,
            ) = (p as *mut ::libc::c_void).cast();
            (__p).write((((*args_2).clone()), (*args_3)));
            __p
        });
    }
}
impl CopyAssignable for std_function_void__P_ptr__int__ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_function_void__P_ptr__int__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_function_void__P_ptr__int__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_function_void__P_ptr__int__::move_assign is never defined")
    }
}
impl CopyAssignable for std_function_void__P_ref__int__ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_function_void__P_ref__int__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_function_void__P_ref__int__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_function_void__P_ref__int__::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_std___cpp2rust_placeholder_1__ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_std___cpp2rust_placeholder_1__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_std___cpp2rust_placeholder_1__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_std___cpp2rust_placeholder_1__::move_assign is never defined")
    }
}
impl MoveAssignable for std_unique_ptr_P__std_default_delete_P__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_P__std_default_delete_P__::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const _1_13);
}
