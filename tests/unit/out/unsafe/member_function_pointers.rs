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
impl std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ { pub unsafe fn constructor_1(this: *mut Self, container: LvalueRef<CxxVector<Vec<libc::c_char>> >, ) { let container = (container.as_ptr() as *mut CxxVector<Vec<libc::c_char>> ); (&raw mut (*this).container_).write(( container ) ); } pub unsafe fn operator_assign_2 ( this: LvalueRef<Self> , value: LvalueRef<Const<Vec<libc::c_char> >>, ) -> LvalueRef<std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ > { let this = (this.as_ptr() as *mut std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ ); let value = (value.as_ptr() as *const Vec<libc::c_char> ); CxxVector::push_back((( * this ) . container_ ).bind_lvalue(), (value ).bind_lvalue_const()) ;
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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false__ { base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false__ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, MemberFunctionPointer< Option<unsafe fn(LvalueRef<P >,i32 ,)> >) ; type Pointer = *mut (Vec<libc::c_char>, MemberFunctionPointer< Option<unsafe fn(LvalueRef<P >,i32 ,)> >) ; type Reference = LvalueRef<(Vec<libc::c_char>, MemberFunctionPointer< Option<unsafe fn(LvalueRef<P >,i32 ,)> >) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____true__ { base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____true_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____true__ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, MemberFunctionPointer< Option<unsafe fn(LvalueRef<P >,i32 ,)> >) ; type Pointer = *const (Vec<libc::c_char>, MemberFunctionPointer< Option<unsafe fn(LvalueRef<P >,i32 ,)> >) ; type Reference = LvalueRef<Const<(Vec<libc::c_char>, MemberFunctionPointer< Option<unsafe fn(LvalueRef<P >,i32 ,)> >) >>; type IteratorCategory = BidirectionalIteratorTag ; }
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
            std_function_void__P_ptr__int__::make_16_void__P_ptr__int_(RvalueRef::bind(f)),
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
    unsafe fn make_16_void__P_ptr__int_(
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
            std_function_void__P_ref__int__::make_16_void__P_ptrref__int_(LvalueRef::bind(f)),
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
    unsafe fn make_16_void__P_ptrref__int_(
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
    pub __destroy: unsafe fn(*mut std___cpp2rust_callable_base_void__P_ptr__int_),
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
            __destroy: |_| pure_virtual_call(),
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
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_base_void__P_ptr__int_>) {
        let __p = (this.as_ptr() as *mut std___cpp2rust_callable_base_void__P_ptr__int_);
        let __p = (__p as *mut std___cpp2rust_callable_base_void__P_ptr__int_);
        let __f = (*__p).__vptr.get().__destroy;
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
    pub __destroy: unsafe fn(*mut std___cpp2rust_callable_base_void__P_ref__int_),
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
            __destroy: |_| pure_virtual_call(),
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
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_base_void__P_ref__int_>) {
        let __p = (this.as_ptr() as *mut std___cpp2rust_callable_base_void__P_ref__int_);
        let __p = (__p as *mut std___cpp2rust_callable_base_void__P_ref__int_);
        let __f = (*__p).__vptr.get().__destroy;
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
            __destroy: |__this| unsafe {
                let __p = (derived_ptr!(
                    __this,
                    std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_,
                    __base
                )
                    as *mut std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_);
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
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
    unsafe fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_>,
    ) {
        let __p =
            (this.as_ptr() as *mut std___cpp2rust_callable_void__P_ptr__int___void__P_ptr__int_);
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_void__P_ptr__int_);
        let __f = (*__p).__vptr.get().__destroy;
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
            __destroy: |__this| unsafe {
                let __p = (derived_ptr!(
                    __this,
                    std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_,
                    __base
                )
                    as *mut std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_);
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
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
    unsafe fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_>,
    ) {
        let __p =
            (this.as_ptr() as *mut std___cpp2rust_callable_void__P_ptr__int___void__P_ref__int_);
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_void__P_ref__int_);
        let __f = (*__p).__vptr.get().__destroy;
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
pub struct std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int__ {
    __empty: u8,
}
impl std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int__ {
    pub unsafe fn key(
        value: LvalueRef<
            Const<(
                Vec<libc::c_char>,
                MemberFunctionPointer<Option<unsafe fn(LvalueRef<P>, i32)>>,
            )>,
        >,
    ) -> LvalueRef<Const<Vec<libc::c_char>>> {
        let value = (value.as_ptr()
            as *const (
                Vec<libc::c_char>,
                MemberFunctionPointer<Option<unsafe fn(LvalueRef<P>, i32)>>,
            ));
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_mapped {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int_____std_pair_const_std_basic_string_char___void__P_ptr__int___
{
    pub __node_:
        *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int_____std_pair_const_std_basic_string_char___void__P_ptr__int___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int_____std_pair_const_std_basic_string_char___void__P_ptr__int___ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int_____std_pair_const_std_basic_string_char___void__P_ptr__int___ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int_____std_pair_const_std_basic_string_char___void__P_ptr__int___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int_____std_pair_const_std_basic_string_char___void__P_ptr__int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int_____std_pair_const_std_basic_string_char___void__P_ptr__int___ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int_____std_pair_const_std_basic_string_char___void__P_ptr__int___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int_____std_pair_const_std_basic_string_char___void__P_ptr__int___ ); let mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___ = ( * other ) . __node_ ;
;
;
( * other ) . __node_ = std::ptr::null_mut() ;
{ let __p = ( * this ) . __node_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
( * this ) . __node_ = node ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int_____std_pair_const_std_basic_string_char___void__P_ptr__int___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int_____std_pair_const_std_basic_string_char___void__P_ptr__int___ ); { let __p = ( * this ) . __node_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int_____std_pair_const_std_basic_string_char___void__P_ptr__int___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int_____std_pair_const_std_basic_string_char___void__P_ptr__int___ { __node_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int_____std_pair_const_std_basic_string_char___void__P_ptr__int____ { pub position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int_____std_pair_const_std_basic_string_char___void__P_ptr__int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int_____std_pair_const_std_basic_string_char___void__P_ptr__int____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int_____std_pair_const_std_basic_string_char___void__P_ptr__int____ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int_____std_pair_const_std_basic_string_char___void__P_ptr__int____ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int_____std_pair_const_std_basic_string_char___void__P_ptr__int___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int_____std_pair_const_std_basic_string_char___void__P_ptr__int____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int_____std_pair_const_std_basic_string_char___void__P_ptr__int____ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int_____std_pair_const_std_basic_string_char___void__P_ptr__int___ >::default() , } } } }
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
impl std___cpp2rust_bind_const_std_basic_string_char__ref_P_ptr____const__std___cpp2rust_placeholder_1__ { pub unsafe fn constructor_1_1(this: *mut Self, mut _a0: std___cpp2rust_elements_tag , f: RvalueRef<MemberFunctionPointer< Option<unsafe fn(LvalueRef<Const<P >>,) -> LvalueRef<Const<Vec<libc::c_char> >>> > >, bound: LvalueRef<Const<std___cpp2rust_placeholder_1_ >>, ) { let f = (f.as_ptr() as *mut MemberFunctionPointer< Option<unsafe fn(LvalueRef<Const<P >>,) -> LvalueRef<Const<Vec<libc::c_char> >>> > ); let bound = (bound.as_ptr() as *const std___cpp2rust_placeholder_1_ ); (&raw mut (*this).f_).write(( * f ) ); std_tuple_std___cpp2rust_placeholder_1__::constructor_2_1(&raw mut (*this).bound_, LvalueRef::bind(bound )) ;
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
impl std___cpp2rust_bind_const_std_basic_string_char__ref_P_ptr____const__std___cpp2rust_placeholder_1__ { pub unsafe fn operator_call_2_struct_P_ref ( this: LvalueRef<Self> , args: LvalueRef<P >, ) -> LvalueRef<Const<Vec<libc::c_char> >> { let this = (this.as_ptr() as *mut std___cpp2rust_bind_const_std_basic_string_char__ref_P_ptr____const__std___cpp2rust_placeholder_1__ ); let args = (args.as_ptr() as *mut P ); return LvalueRef ::bind ( ((std___cpp2rust_bind_const_std_basic_string_char__ref_P_ptr____const__std___cpp2rust_placeholder_1__::__call_4_0_struct_P_ref ( LvalueRef::bind(this ) , <std___cpp2rust_indices_0_ >::default() , LvalueRef ::bind ( args ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) ;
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
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_link {
    pub parent: *mut std___cpp2rust_tree_link,
    pub left: *mut std___cpp2rust_tree_link,
    pub right: *mut std___cpp2rust_tree_link,
    pub red: bool,
}
impl std___cpp2rust_tree_link {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tree_link {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_link {
                parent: std::ptr::null_mut(),
                left: std::ptr::null_mut(),
                right: std::ptr::null_mut(),
                red: true,
            }
        }
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        args: LvalueRef<
            Const<(
                Vec<libc::c_char>,
                MemberFunctionPointer<Option<unsafe fn(LvalueRef<P>, i32)>>,
            )>,
        >,
    ) {
        let args = (args.as_ptr()
            as *const (
                Vec<libc::c_char>,
                MemberFunctionPointer<Option<unsafe fn(LvalueRef<P>, i32)>>,
            ));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___ {
    pub unsafe fn constructor_2_2(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<Vec<libc::c_char>>,
    ) {
        let key = (key.as_ptr() as *mut Vec<libc::c_char>);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write(std::mem::replace((&mut (*key)), vec![0]));
            (&raw mut (*&raw mut (*this).value).1).write(MemberFunctionPointer::null());
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, CopyAssignable, MoveAssignable)]
pub struct std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___ {
    pub __base: std___cpp2rust_tree_link,
    pub value: (
        Vec<libc::c_char>,
        MemberFunctionPointer<Option<unsafe fn(LvalueRef<P>, i32)>>,
    ),
}
impl Upcast<std___cpp2rust_tree_link>
    for std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___,
    ) -> *mut std___cpp2rust_tree_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link)
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___>
    for std___cpp2rust_tree_link
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tree_link,
    ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___
    {
        (derived_ptr!(__p, std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___ )
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___ {
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___,
        >,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___ );
        (&raw mut (*this).__base).write((*_a0).__base);
        Constructor::construct(
            (&raw mut (*this).value),
            ((&mut (*_a0).value).bind_rvalue(),),
        );
    }
}
pub unsafe fn __cpp2rust_tree_next_18(
    mut link: *mut std___cpp2rust_tree_link,
) -> *mut std___cpp2rust_tree_link {
    if !(((*link).right).is_null()) {
        link = (*link).right;
        'loop_: while !(((*link).left).is_null()) {
            link = (*link).left;
        }
        return link;
    }
    let mut parent: *mut std___cpp2rust_tree_link = (*link).parent;
    'loop_: while ((link) == ((*parent).right)) {
        link = parent;
        parent = (*parent).parent;
    }
    return if (((*link).right) != (parent)) {
        parent
    } else {
        link
    };
}
pub unsafe fn __cpp2rust_tree_previous_19(
    mut link: *mut std___cpp2rust_tree_link,
) -> *mut std___cpp2rust_tree_link {
    if ((*link).red) && ((((*link).parent).is_null()) || (((*(*link).parent).parent) == (link))) {
        return (*link).right;
    }
    if !(((*link).left).is_null()) {
        link = (*link).left;
        'loop_: while !(((*link).right).is_null()) {
            link = (*link).right;
        }
        return link;
    }
    let mut parent: *mut std___cpp2rust_tree_link = (*link).parent;
    'loop_: while ((link) == ((*parent).left)) {
        link = parent;
        parent = (*parent).parent;
    }
    return parent;
}
pub unsafe fn __cpp2rust_tree_replace_20(
    mut header: *mut std___cpp2rust_tree_link,
    mut from: *mut std___cpp2rust_tree_link,
    mut to: *mut std___cpp2rust_tree_link,
) {
    let mut parent: *mut std___cpp2rust_tree_link = (*from).parent;
    if ((parent) == (header)) {
        (*header).parent = to;
    } else if ((from) == ((*parent).left)) {
        (*parent).left = to;
    } else {
        (*parent).right = to;
    }
    if !((to).is_null()) {
        (*to).parent = parent;
    }
}
pub unsafe fn __cpp2rust_tree_rotate_left_21(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).right;
    (*link).right = (*up).left;
    if !(((*up).left).is_null()) {
        (*(*up).left).parent = link;
    }
    __cpp2rust_tree_replace_20(header, link, up);
    (*up).left = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_rotate_right_22(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).left;
    (*link).left = (*up).right;
    if !(((*up).right).is_null()) {
        (*(*up).right).parent = link;
    }
    __cpp2rust_tree_replace_20(header, link, up);
    (*up).right = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_insert_23(
    mut header: *mut std___cpp2rust_tree_link,
    mut parent: *mut std___cpp2rust_tree_link,
    mut left: bool,
    mut link: *mut std___cpp2rust_tree_link,
) {
    (*link).parent = parent;
    (*link).left = std::ptr::null_mut();
    (*link).right = std::ptr::null_mut();
    (*link).red = true;
    if ((parent) == (header)) {
        (*header).parent = link;
        (*header).left = link;
        (*header).right = link;
    } else if left {
        (*parent).left = link;
        if ((parent) == ((*header).left)) {
            (*header).left = link;
        }
    } else {
        (*parent).right = link;
        if ((parent) == ((*header).right)) {
            (*header).right = link;
        }
    }
    'loop_: while ((link) != ((*header).parent)) && ((*(*link).parent).red) {
        parent = (*link).parent;
        let mut grandparent: *mut std___cpp2rust_tree_link = (*parent).parent;
        let mut parent_left: bool = ((parent) == ((*grandparent).left));
        let mut uncle: *mut std___cpp2rust_tree_link = if parent_left {
            (*grandparent).right
        } else {
            (*grandparent).left
        };
        if (!((uncle).is_null())) && ((*uncle).red) {
            (*parent).red = false;
            (*uncle).red = false;
            (*grandparent).red = true;
            link = grandparent;
            continue 'loop_;
        }
        if parent_left {
            if ((link) == ((*parent).right)) {
                __cpp2rust_tree_rotate_left_21(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_right_22(header, grandparent);
        } else {
            if ((link) == ((*parent).left)) {
                __cpp2rust_tree_rotate_right_22(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_left_21(header, grandparent);
        }
    }
    (*(*header).parent).red = false;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_
{
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl
    std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_
{
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<(
        Vec<libc::c_char>,
        MemberFunctionPointer<Option<unsafe fn(LvalueRef<P>, i32)>>,
    )> {
        let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_ );
        return LvalueRef ::bind ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___ ) ) . value ) ;
    }
    pub unsafe fn operator_arrow(
        this: LvalueRef<Const<Self>>,
    ) -> *mut (
        Vec<libc::c_char>,
        MemberFunctionPointer<Option<unsafe fn(LvalueRef<P>, i32)>>,
    ) {
        let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_ );
        return ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___ ) ) . value as *mut (Vec<libc::c_char>, MemberFunctionPointer< Option<unsafe fn(LvalueRef<P >,i32 ,)> >) ) ;
    }    pub unsafe fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_ >{
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_ );
        (*this).__link_ = __cpp2rust_tree_next_18((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }    pub unsafe fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_{
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_ );
        let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_ = ( * this ) ;
        (*this).__link_ = __cpp2rust_tree_next_18((*this).__link_);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, MemberFunctionPointer< Option<unsafe fn(LvalueRef<P >,i32 ,)> >) ; type Pointer = *mut (Vec<libc::c_char>, MemberFunctionPointer< Option<unsafe fn(LvalueRef<P >,i32 ,)> >) ; type Reference = LvalueRef<(Vec<libc::c_char>, MemberFunctionPointer< Option<unsafe fn(LvalueRef<P >,i32 ,)> >) >; type IteratorCategory = BidirectionalIteratorTag ; }
impl Default for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_ { fn default() -> Self { unsafe { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_ { __link_ : std::ptr::null_mut() , } } } }
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_ >>,
    ) {
        let other = (other.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_ );
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____true_
{
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____true_ {}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____true_ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, MemberFunctionPointer< Option<unsafe fn(LvalueRef<P >,i32 ,)> >) ; type Pointer = *const (Vec<libc::c_char>, MemberFunctionPointer< Option<unsafe fn(LvalueRef<P >,i32 ,)> >) ; type Reference = LvalueRef<Const<(Vec<libc::c_char>, MemberFunctionPointer< Option<unsafe fn(LvalueRef<P >,i32 ,)> >) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_std_basic_string_char__,
}
impl std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____true_ { pub unsafe fn constructor_5(this: *mut Self, values: ParameterObject<CxxInitializerList<(Vec<libc::c_char>, MemberFunctionPointer< Option<unsafe fn(LvalueRef<P >,i32 ,)> >)> >, ) { let values = (values.as_ptr() as *mut CxxInitializerList<(Vec<libc::c_char>, MemberFunctionPointer< Option<unsafe fn(LvalueRef<P >,i32 ,)> >)> ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_std_basic_string_char__ >::default() ); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____true_::__reset ( LvalueRef::bind(this ) , ) ;
( { let _first: *const (Vec<libc::c_char>, MemberFunctionPointer< Option<unsafe fn(LvalueRef<P >,i32 ,)> >)  = (( * values ) ).begin() ; let _last: *const (Vec<libc::c_char>, MemberFunctionPointer< Option<unsafe fn(LvalueRef<P >,i32 ,)> >)  = (( * values ) ).end() ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____true_::insert_37_const_struct_std_pair_const_class_std_basic_string_char___void__P_ptr__int___ptr_0 ( LvalueRef::bind(this ) , _first , _last , ) } ) ;
} pub unsafe fn constructor_7(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_8(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn end_16 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn lower_bound_53 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_::constructor_2(&raw mut __v, std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____true_::__lower_bound_71_class_std_basic_string_char_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<Vec<libc::c_char> >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int__::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___ ) ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_19 ( parent , ) ;
} return if std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_23 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____true_ ); { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_ = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____true_::lower_bound_53 ( LvalueRef::bind(this ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ;
;
;
{ let __p = node ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
__return .write ( ((position ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____true_::__attach ( LvalueRef::bind(this ) , parent , node , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____true_ ); { return { temporary!(__tmp_0: (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_, bool) = ZeroInitialization::zero_init());((*temporary!(__tmp_0, std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_0 , node , ) ) ) ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
{ let __p = (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___ ) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
link = left ;
} } unsafe fn __copy ( mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!({ let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___ >::zero_init())); std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___::constructor_1_1(__p, LvalueRef::bind(& ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___ ) ) . value )) ;
__p } , __base) as *mut std___cpp2rust_tree_link ) ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____true_::__copy ( ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____true_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____true_::__copy ( _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} pub unsafe fn insert_37_const_struct_std_pair_const_class_std_basic_string_char___void__P_ptr__int___ptr_0 ( this: LvalueRef<Self> , mut first : *const (Vec<libc::c_char>, MemberFunctionPointer< Option<unsafe fn(LvalueRef<P >,i32 ,)> >) , mut last : *const (Vec<libc::c_char>, MemberFunctionPointer< Option<unsafe fn(LvalueRef<P >,i32 ,)> >) , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____true_ ); 'loop_: while ( ( first ) != ( last ) ) { { temporary!(__tmp_1: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_ = ZeroInitialization::zero_init());( { let _hint: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_1 = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____true_::end_16 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____true_::__insert_hint ( LvalueRef::bind(this ) , _hint , { let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___ >::zero_init())); std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___::constructor_1_1(__p, LvalueRef::bind(& ( * first ) )) ;
__p } , ) } ) } ;
first .prefix_inc() ;
} } unsafe fn __lower_bound_71_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl CopyAssignable for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____true_::clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____true_::clear ( LvalueRef::bind(this ) , ) ;
let mut header : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
( * this ) . header_ = ( * other ) . header_ ;
( * this ) . size_ = ( * other ) . size_ ;
( * other ) . header_ = header ;
( * other ) . size_ = 0_usize ;
( * this ) . compare_ = ( * other ) . compare_ ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_std_basic_string_char___void__P_ptr__int___value_compare {
    compare_: std_less_std_basic_string_char__,
}
impl std_map_std_basic_string_char___void__P_ptr__int___value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_std_basic_string_char___void__P_ptr__int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int____ { pub __base : std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____true_ , }
impl Upcast<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____true_> for std_map_std_basic_string_char___void__P_ptr__int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int____ { unsafe fn upcast(__p: *mut std_map_std_basic_string_char___void__P_ptr__int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int____ ) -> *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____true_ ) } }
impl Downcast<std_map_std_basic_string_char___void__P_ptr__int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int____> for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____true_ ) -> *mut std_map_std_basic_string_char___void__P_ptr__int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int____  { (derived_ptr!(__p, std_map_std_basic_string_char___void__P_ptr__int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int____, __base) as *mut std_map_std_basic_string_char___void__P_ptr__int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int____ ) } }
impl std_map_std_basic_string_char___void__P_ptr__int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int____ { pub unsafe fn operator_index_4 ( this: LvalueRef<Self> , key: RvalueRef<Vec<libc::c_char> >, ) -> LvalueRef<MemberFunctionPointer< Option<unsafe fn(LvalueRef<P >,i32 ,)> > > { let this = (this.as_ptr() as *mut std_map_std_basic_string_char___void__P_ptr__int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int____ ); let key = (key.as_ptr() as *mut Vec<libc::c_char> ); return LvalueRef ::bind ( { temporary!(__tmp_2: (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_, bool) = ZeroInitialization::zero_init());& mut (( * std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_ :: operator_arrow ( LvalueRef::bind(& ((*temporary!(__tmp_2, std_map_std_basic_string_char___void__P_ptr__int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int____::try_emplace_9 ( LvalueRef::bind(this ) , &raw mut __tmp_2 , RvalueRef ::bind ( key ) , ) ) ) ).0 ) , ) ) ).1 } ) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_map_std_basic_string_char___void__P_ptr__int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int____ >>, ) { let _a0 = (_a0.as_ptr() as *const std_map_std_basic_string_char___void__P_ptr__int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int____ ); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____true_::constructor_7(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_map_std_basic_string_char___void__P_ptr__int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int____ >, ) { let _a0 = (_a0.as_ptr() as *mut std_map_std_basic_string_char___void__P_ptr__int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int____ ); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____true_::constructor_8(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_9(this: *mut Self, __a0: ParameterObject<CxxInitializerList<(Vec<libc::c_char>, MemberFunctionPointer< Option<unsafe fn(LvalueRef<P >,i32 ,)> >)> >, ) { let __a0 = (__a0.as_ptr() as *mut CxxInitializerList<(Vec<libc::c_char>, MemberFunctionPointer< Option<unsafe fn(LvalueRef<P >,i32 ,)> >)> ); { temporary!(__tmp_3: CxxInitializerList<(Vec<libc::c_char>, MemberFunctionPointer< Option<unsafe fn(LvalueRef<P >,i32 ,)> >)> = ZeroInitialization::zero_init());std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____true_::constructor_5(&raw mut (*this).__base, ParameterObject::bind(temporary!(__tmp_3 = ( * __a0 ) .clone() )) ) } ;
} pub unsafe fn try_emplace_9 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_, bool) , key: RvalueRef<Vec<libc::c_char> >, ) { let this = (this.as_ptr() as *mut std_map_std_basic_string_char___void__P_ptr__int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int____ ); let key = (key.as_ptr() as *mut Vec<libc::c_char> ); std_map_std_basic_string_char___void__P_ptr__int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int____::__try_emplace_12_class_std_basic_string_char_ ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , ) ;
return ;
;
} unsafe fn __try_emplace_12_class_std_basic_string_char_ ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_, bool) , key: RvalueRef<Vec<libc::c_char> >, ) { let this = (this.as_ptr() as *mut std_map_std_basic_string_char___void__P_ptr__int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int____ ); let key = (key.as_ptr() as *mut Vec<libc::c_char> ); let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ((std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____true_::lower_bound_53 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___void__P_ptr__int____std___cpp2rust_key_of_map_std_basic_string_char___void__P_ptr__int____std_less_std_basic_string_char____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , { let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___ >::zero_init())); std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___void__P_ptr__int___::constructor_2_2(__p, <std___cpp2rust_mapped >::default() , RvalueRef::bind(key )) ;
__p } , ) ), (true )) ) ;
return ;
;
} }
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
pub unsafe fn make_unique_24(
    __return: *mut std_unique_ptr_P__std_default_delete_P__,
    args_0: *const [libc::c_char; 4],
    args_1: RvalueRef<i32>,
) {
    let args_1 = (args_1.as_ptr() as *mut i32);
    std_unique_ptr_P__std_default_delete_P__::constructor_3_1(__return, {
        let __p: *mut P = Box::leak(Box::new(<P>::zero_init()));
        {
            temporary!(__tmp_4: Vec<libc::c_char> = ZeroInitialization::zero_init());
            P::constructor_1(
                __p,
                ParameterObject::bind(temporary!(
                    __tmp_4 = {
                        let mut __tmp_5 = { (*args_0).as_ptr() };
                        std::slice::from_raw_parts(
                            (__tmp_5),
                            (0..).take_while(|&i| *(__tmp_5).add(i) != 0).count() + 1,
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
        temporary!(__tmp_6: Vec<libc::c_char> = ZeroInitialization::zero_init());
        P::constructor_1(
            p,
            ParameterObject::bind(temporary!(
                __tmp_6 = std::slice::from_raw_parts(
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
        temporary!(__tmp_7: Vec<libc::c_char> = ZeroInitialization::zero_init());
        P::constructor_1(
            q,
            ParameterObject::bind(temporary!(
                __tmp_7 = std::slice::from_raw_parts(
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
        temporary!(__tmp_8: std___cpp2rust_mem_fn_bool__P_ptr__const_P_ref__const_ = ZeroInitialization::zero_init());
        libc:: printf ( c"%d\n" .as_ptr() as *const libc::c_char , ( ( std___cpp2rust_mem_fn_bool__P_ptr__const_P_ref__const_ :: operator_call_2_struct_P_ref_struct_P_ref ( LvalueRef::bind(& ( * (temporary!(__tmp_8 = mem_fn_16 ( MemberFunctionPointer::new ( Some(P::older as unsafe fn(LvalueRef<Const<P >>,LvalueRef<Const<P >>,) -> bool ) ) , ) ) ) ) ) , LvalueRef ::bind ( & mut p ) , LvalueRef ::bind ( & mut q ) , ) as i32 ) ) , )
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
        temporary!(__tmp_10: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_9: P = ZeroInitialization::zero_init());
        libc::printf(
            c"%d %d\n".as_ptr() as *const libc::c_char,
            (l.call(LvalueRef::bind(&mut p))),
            (r.call(RvalueRef::bind(temporary!(
                __tmp_9,
                P::constructor_1(
                    &raw mut __tmp_9,
                    ParameterObject::bind(temporary!(
                        __tmp_10 = std::slice::from_raw_parts(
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
        temporary!(__tmp_11: Machine = ZeroInitialization::zero_init());
        Machine::feed(
            LvalueRef::bind(
                &mut (*(temporary!(__tmp_11, Machine::constructor_1(&raw mut __tmp_11)))),
            ),
            c"xsabes1".as_ptr(),
        )
    };
    object!(ops, (std_map_std_basic_string_char___void__P_ptr__int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int____ ), |ops| { temporary!(__tmp_13: [ (Vec<libc::c_char>, MemberFunctionPointer< Option<unsafe fn(LvalueRef<P >,i32 ,)> >) ; 1] = ZeroInitialization::zero_init());temporary!(__tmp_12: CxxInitializerList<(Vec<libc::c_char>, MemberFunctionPointer< Option<unsafe fn(LvalueRef<P >,i32 ,)> >)> = ZeroInitialization::zero_init());std_map_std_basic_string_char___void__P_ptr__int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int____::constructor_9(ops, ParameterObject::bind(temporary!(__tmp_12 = CxxInitializerList::new(((temporary!(__tmp_13 = [ ((std::slice::from_raw_parts((c"grow" .as_ptr() ), (0..).take_while(|&i| *(c"grow" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ), (MemberFunctionPointer::new ( Some(P::grow as unsafe fn(LvalueRef<P >,i32 ,)) ) )) , ] )  as *const (Vec<libc::c_char>, MemberFunctionPointer< Option<unsafe fn(LvalueRef<P >,i32 ,)> >) )), 1) )) )  });
    {
        temporary!(__tmp_14: Vec<libc::c_char> = ZeroInitialization::zero_init());
        ( * ((( { temporary!(__tmp_14 = std::slice::from_raw_parts((c"grow" .as_ptr() ), (0..).take_while(|&i| *(c"grow" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ); std_map_std_basic_string_char___void__P_ptr__int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___void__P_ptr__int____ :: operator_index_4 ( LvalueRef::bind(&raw mut ops ) , RvalueRef ::bind ( & mut __tmp_14 ) , ) } ) ).as_ptr() as *mut MemberFunctionPointer< Option<unsafe fn(LvalueRef<P >,i32 ,)> > ) ) .call ( LvalueRef ::bind ( & mut p ) , 10 , )
    };
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, (p.age));
    object!(v, (CxxVector<P>), |v| {
        temporary!(__tmp_15: [ P ; 2] = ZeroInitialization::zero_init());
        Constructor::construct(
            (v),
            ((&mut (CxxInitializerList::new(
                (temporary!(__tmp_15 = [p.clone(), q.clone(),]) as *const P),
                2,
            )))
                .bind_parameter_object(),),
        )
    });
    object!(names, (CxxVector<Vec<libc::c_char>>), |names| {
        Constructor::construct((names), ())
    });
    {
        temporary!(__tmp_16: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        temporary!(__tmp_17: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_16 = (v).begin());
            temporary!(__tmp_17 = (v).end());
            transform_25(
                ParameterObject::bind(&mut __tmp_16),
                ParameterObject::bind(&mut __tmp_17),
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
        temporary!(__tmp_18: i32 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_18 = 3);
            make_unique_24(
                u,
                &std::mem::transmute(*b"uni\0"),
                RvalueRef::bind(&mut __tmp_18),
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
    let mut bound : std___cpp2rust_bind_const_std_basic_string_char__ref_P_ptr____const__std___cpp2rust_placeholder_1__ = { temporary!(__tmp_19: MemberFunctionPointer< Option<unsafe fn(LvalueRef<Const<P >>,) -> LvalueRef<Const<Vec<libc::c_char> >>> > = ZeroInitialization::zero_init());( { temporary!(__tmp_19 = MemberFunctionPointer::new ( Some(P::get as unsafe fn(LvalueRef<Const<P >>,) -> LvalueRef<Const<Vec<libc::c_char> >>) ) ); bind_15 ( RvalueRef ::bind ( & mut __tmp_19 ) , LvalueRef ::bind ( & (*std::cell::LazyCell::force_mut(&mut *&raw mut _1_13)) ) , ) } ) } ;
    libc:: printf ( c"%s\n" .as_ptr() as *const libc::c_char , ( (( * ((std___cpp2rust_bind_const_std_basic_string_char__ref_P_ptr____const__std___cpp2rust_placeholder_1__ :: operator_call_2_struct_P_ref ( LvalueRef::bind(&raw mut bound ) , LvalueRef ::bind ( & mut q ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) ).as_ptr() ) , ) ;
    object!(fn_, (std_function_void__P_ptr__int__), |fn_| {
        temporary!(__tmp_20: MemberFunctionPointer< Option<unsafe fn(LvalueRef<P >,i32 ,)> > = ZeroInitialization::zero_init());
        std_function_void__P_ptr__int__::constructor_5_1(
            fn_,
            RvalueRef::bind(temporary!(
                __tmp_20 =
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
}pub unsafe fn transform_25 ( first : ParameterObject<RandomAccessIterator<P> > , last : ParameterObject<RandomAccessIterator<P> > , mut out : std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ , mut op : std___cpp2rust_mem_fn_std_basic_string_char__P_ptr_ , ) -> std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____{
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
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_ { unsafe fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = (t.as_ptr() as *mut Self ); let u = (u.as_ptr() as *mut Self ); swap((t ).bind_lvalue(), (u ).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_ { type IndirectionResult = LvalueRef<(Vec<libc::c_char>, MemberFunctionPointer< Option<unsafe fn(LvalueRef<P >,i32 ,)> >) >; unsafe fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(Vec<libc::c_char>, MemberFunctionPointer< Option<unsafe fn(LvalueRef<P >,i32 ,)> >) > { let a = (a.as_ptr() as *const Self ); LvalueRef ::bind ( & mut ( * ((Self :: operator_deref ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *mut (Vec<libc::c_char>, MemberFunctionPointer< Option<unsafe fn(LvalueRef<P >,i32 ,)> >) ) ) ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_ { type PrefixIncrementResult = LvalueRef<Self >; unsafe fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = (a.as_ptr() as *mut Self ); LvalueRef ::bind ( & mut ( * ((Self :: operator_inc_6 ( LvalueRef::bind(&raw mut ( * a ) ) , ) ).as_ptr() as *mut Self ) ) ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_ { type PostfixIncrementResult = Self ; unsafe fn postfix_increment ( __return: *mut Self , a: LvalueRef<Self >, ) { let a = (a.as_ptr() as *mut Self ); __return .write ( Self :: operator_post_inc_7 ( LvalueRef::bind(&raw mut ( * a ) ) , 0 , ) ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = (args.as_ptr() as *const Self ); __return .write ( ( * args ) ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)> for P {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args).clone());
    }
}
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___void__P_ptr__int____false_ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = (args.as_ptr() as *mut Self ); __return .write ( ( * args ) ) ;
} }
impl Constructor<(RvalueRef<Self>,)> for P {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        P::constructor_4(__return, RvalueRef::bind(args));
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
