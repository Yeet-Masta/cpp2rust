#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn __cpp2rust_invoke_memfun_deref_0(
    f: LvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<S>>, i32, i32) -> i32>>>,
    object: LvalueRef<*mut S>,
    args_2: LvalueRef<i32>,
    args_3: RvalueRef<i32>,
) -> i32 {
    let f = (f.as_ptr()
        as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<S>>, i32, i32) -> i32>>);
    let object = (object.as_ptr() as *mut *mut S);
    let args_2 = (args_2.as_ptr() as *mut i32);
    let args_3 = (args_3.as_ptr() as *mut i32);
    return (*f).call(LvalueRef::bind(&(*(*object))), (*args_2), (*args_3));
}
pub unsafe fn __invoke_1(
    f: LvalueRef<FnPtr<fn(i32, i32, i32) -> i32>>,
    args_1: LvalueRef<i32>,
    args_2: LvalueRef<i32>,
    args_3: RvalueRef<i32>,
) -> i32 {
    let f = (f.as_ptr() as *mut FnPtr<fn(i32, i32, i32) -> i32>);
    let args_1 = (args_1.as_ptr() as *mut i32);
    let args_2 = (args_2.as_ptr() as *mut i32);
    let args_3 = (args_3.as_ptr() as *mut i32);
    {
        return ({
            let _a: i32 = (*args_1);
            let _b: i32 = (*args_2);
            (*f).call(_a, _b, (*args_3))
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_2(
    f: LvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<S>>, i32, i32) -> i32>>>,
    args_1: LvalueRef<*mut S>,
    args_2: LvalueRef<i32>,
    args_3: RvalueRef<i32>,
) -> i32 {
    let f = (f.as_ptr()
        as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<S>>, i32, i32) -> i32>>);
    let args_1 = (args_1.as_ptr() as *mut *mut S);
    let args_2 = (args_2.as_ptr() as *mut i32);
    let args_3 = (args_3.as_ptr() as *mut i32);
    {
        {
            {
                return __cpp2rust_invoke_memfun_deref_0(
                    LvalueRef::bind(f),
                    LvalueRef::bind(args_1),
                    LvalueRef::bind(args_2),
                    RvalueRef::bind(args_3),
                );
            }
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_3(
    f: LvalueRef<
        FnPtr<fn(LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>, i32) -> i32>,
    >,
    args_1: LvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    args_2: RvalueRef<i32>,
) -> i32 {
    let f = (f.as_ptr()
        as *mut FnPtr<
            fn(LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>, i32) -> i32,
        >);
    let args_1 = (args_1.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__);
    let args_2 = (args_2.as_ptr() as *mut i32);
    {
        return (*f).call(LvalueRef::bind(args_1), (*args_2));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_4(
    f: RvalueRef<FnPtr<fn(i32, i32, i32) -> i32>>,
    args_1: RvalueRef<i32>,
    args_2: RvalueRef<i32>,
    args_3: RvalueRef<i32>,
) -> i32 {
    let f = (f.as_ptr() as *mut FnPtr<fn(i32, i32, i32) -> i32>);
    let args_1 = (args_1.as_ptr() as *mut i32);
    let args_2 = (args_2.as_ptr() as *mut i32);
    let args_3 = (args_3.as_ptr() as *mut i32);
    {
        return ({
            let _a: i32 = (*args_1);
            let _b: i32 = (*args_2);
            let _c: i32 = (*args_3);
            (*f).call(_a, _b, _c)
        });
    }
    panic!("ub: non-void function does not return a value")
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_integer_sequence_unsigned_long__0__1_ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_integer_sequence_unsigned_long__0_ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_allocator_arg_t {
    __empty: u8,
}
impl std___cpp2rust_tuple_elements_0__int__int_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
        rest: RvalueRef<i32>,
    ) {
        let first = (first.as_ptr() as *mut i32);
        let rest = (rest.as_ptr() as *mut i32);
        std___cpp2rust_tuple_elements_1__int_::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            RvalueRef::bind(rest),
        );
        (&raw mut (*this).element).write((*first));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_0__int__int_ {
    pub __base: std___cpp2rust_tuple_elements_1__int_,
    pub element: i32,
}
impl Upcast<std___cpp2rust_tuple_elements_1__int_> for std___cpp2rust_tuple_elements_0__int__int_ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__int__int_,
    ) -> *mut std___cpp2rust_tuple_elements_1__int_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_1__int_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int__int_>
    for std___cpp2rust_tuple_elements_1__int_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_1__int_,
    ) -> *mut std___cpp2rust_tuple_elements_0__int__int_ {
        (derived_ptr!(__p, std___cpp2rust_tuple_elements_0__int__int_, __base)
            as *mut std___cpp2rust_tuple_elements_0__int__int_)
    }
}
impl Upcast<std___cpp2rust_tuple_elements_2_> for std___cpp2rust_tuple_elements_0__int__int_ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__int__int_,
    ) -> *mut std___cpp2rust_tuple_elements_2_ {
        (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_tuple_elements_2_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int__int_> for std___cpp2rust_tuple_elements_2_ {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_2_,
    ) -> *mut std___cpp2rust_tuple_elements_0__int__int_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_0__int__int_,
            __base.__base
        ) as *mut std___cpp2rust_tuple_elements_0__int__int_)
    }
}
impl std___cpp2rust_tuple_elements_0__int__int_ {}
impl std___cpp2rust_tuple_elements_1__int_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
    ) {
        let first = (first.as_ptr() as *mut i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tuple_elements_2_>::default());
        (&raw mut (*this).element).write((*first));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_1__int_ {
    pub __base: std___cpp2rust_tuple_elements_2_,
    pub element: i32,
}
impl Upcast<std___cpp2rust_tuple_elements_2_> for std___cpp2rust_tuple_elements_1__int_ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_1__int_,
    ) -> *mut std___cpp2rust_tuple_elements_2_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_2_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__int_> for std___cpp2rust_tuple_elements_2_ {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_2_,
    ) -> *mut std___cpp2rust_tuple_elements_1__int_ {
        (derived_ptr!(__p, std___cpp2rust_tuple_elements_1__int_, __base)
            as *mut std___cpp2rust_tuple_elements_1__int_)
    }
}
impl std___cpp2rust_tuple_elements_1__int_ {}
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
impl std___cpp2rust_tuple_elements_0__S_ptr__int_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<*mut S>,
        rest: RvalueRef<i32>,
    ) {
        let first = (first.as_ptr() as *mut *mut S);
        let rest = (rest.as_ptr() as *mut i32);
        std___cpp2rust_tuple_elements_1__int_::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            RvalueRef::bind(rest),
        );
        (&raw mut (*this).element).write((*first));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_0__S_ptr__int_ {
    pub __base: std___cpp2rust_tuple_elements_1__int_,
    pub element: *mut S,
}
impl Upcast<std___cpp2rust_tuple_elements_1__int_>
    for std___cpp2rust_tuple_elements_0__S_ptr__int_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__S_ptr__int_,
    ) -> *mut std___cpp2rust_tuple_elements_1__int_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_1__int_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__S_ptr__int_>
    for std___cpp2rust_tuple_elements_1__int_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_1__int_,
    ) -> *mut std___cpp2rust_tuple_elements_0__S_ptr__int_ {
        (derived_ptr!(__p, std___cpp2rust_tuple_elements_0__S_ptr__int_, __base)
            as *mut std___cpp2rust_tuple_elements_0__S_ptr__int_)
    }
}
impl Upcast<std___cpp2rust_tuple_elements_2_> for std___cpp2rust_tuple_elements_0__S_ptr__int_ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__S_ptr__int_,
    ) -> *mut std___cpp2rust_tuple_elements_2_ {
        (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_tuple_elements_2_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__S_ptr__int_> for std___cpp2rust_tuple_elements_2_ {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_2_,
    ) -> *mut std___cpp2rust_tuple_elements_0__S_ptr__int_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_0__S_ptr__int_,
            __base.__base
        ) as *mut std___cpp2rust_tuple_elements_0__S_ptr__int_)
    }
}
impl std___cpp2rust_tuple_elements_0__S_ptr__int_ {}
impl std___cpp2rust_tuple_elements_0__std_unique_ptr_int__std_default_delete_int___ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let first = (first.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__);
        (&raw mut (*this).__base).write(<std___cpp2rust_tuple_elements_1_>::default());
        std_unique_ptr_int__std_default_delete_int__::constructor_6(
            &raw mut (*this).element,
            RvalueRef::bind(first),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_tuple_elements_0__std_unique_ptr_int__std_default_delete_int___ {
    pub __base: std___cpp2rust_tuple_elements_1_,
    pub element: std_unique_ptr_int__std_default_delete_int__,
}
impl Upcast<std___cpp2rust_tuple_elements_1_>
    for std___cpp2rust_tuple_elements_0__std_unique_ptr_int__std_default_delete_int___
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__std_unique_ptr_int__std_default_delete_int___,
    ) -> *mut std___cpp2rust_tuple_elements_1_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_1_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__std_unique_ptr_int__std_default_delete_int___>
    for std___cpp2rust_tuple_elements_1_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_1_,
    ) -> *mut std___cpp2rust_tuple_elements_0__std_unique_ptr_int__std_default_delete_int___ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_0__std_unique_ptr_int__std_default_delete_int___,
            __base
        )
            as *mut std___cpp2rust_tuple_elements_0__std_unique_ptr_int__std_default_delete_int___)
    }
}
impl std___cpp2rust_tuple_elements_0__std_unique_ptr_int__std_default_delete_int___ {
    pub unsafe fn constructor_7(
        this: *mut Self,
        _a0: RvalueRef<
            std___cpp2rust_tuple_elements_0__std_unique_ptr_int__std_default_delete_int___,
        >,
    ) {
        let _a0 = (_a0.as_ptr()
            as *mut std___cpp2rust_tuple_elements_0__std_unique_ptr_int__std_default_delete_int___);
        (&raw mut (*this).__base).write((*_a0).__base);
        std_unique_ptr_int__std_default_delete_int__::constructor_6(
            &raw mut (*this).element,
            RvalueRef::bind(&mut (*_a0).element),
        );
    }
}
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
pub unsafe fn __cpp2rust_element_5(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int__int_>,
) -> LvalueRef<i32> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__int__int_);
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_6(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__int_>,
) -> LvalueRef<i32> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_1__int_);
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_7(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__S_ptr__int_>,
) -> LvalueRef<*mut S> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__S_ptr__int_);
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_8(
    elements: LvalueRef<
        std___cpp2rust_tuple_elements_0__std_unique_ptr_int__std_default_delete_int___,
    >,
) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__> {
    let elements = (elements.as_ptr()
        as *mut std___cpp2rust_tuple_elements_0__std_unique_ptr_int__std_default_delete_int___);
    return LvalueRef::bind(&mut (*elements).element);
}
impl std_tuple_int__int_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        values_0: RvalueRef<i32>,
        values_1: RvalueRef<i32>,
    ) {
        let values_0 = (values_0.as_ptr() as *mut i32);
        let values_1 = (values_1.as_ptr() as *mut i32);
        std___cpp2rust_tuple_elements_0__int__int_::constructor_2_1(
            &raw mut (*this).__elements,
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind(values_0),
            RvalueRef::bind(values_1),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_int__int_ {
    pub __elements: std___cpp2rust_tuple_elements_0__int__int_,
}
impl std_tuple_S_ptr__int_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        values_0: RvalueRef<*mut S>,
        values_1: RvalueRef<i32>,
    ) {
        let values_0 = (values_0.as_ptr() as *mut *mut S);
        let values_1 = (values_1.as_ptr() as *mut i32);
        std___cpp2rust_tuple_elements_0__S_ptr__int_::constructor_2_1(
            &raw mut (*this).__elements,
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind(values_0),
            RvalueRef::bind(values_1),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_S_ptr__int_ {
    pub __elements: std___cpp2rust_tuple_elements_0__S_ptr__int_,
}
impl std_tuple_std_unique_ptr_int__std_default_delete_int___ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        values: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let values = (values.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__);
        std___cpp2rust_tuple_elements_0__std_unique_ptr_int__std_default_delete_int___::constructor_2_1(&raw mut (*this).__elements, <std___cpp2rust_elements_tag >::default() , RvalueRef::bind(values )) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible)]
pub struct std_tuple_std_unique_ptr_int__std_default_delete_int___ {
    pub __elements: std___cpp2rust_tuple_elements_0__std_unique_ptr_int__std_default_delete_int___,
}
impl std_tuple_std_unique_ptr_int__std_default_delete_int___ {
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std_tuple_std_unique_ptr_int__std_default_delete_int___>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std_tuple_std_unique_ptr_int__std_default_delete_int___);
        std___cpp2rust_tuple_elements_0__std_unique_ptr_int__std_default_delete_int___::constructor_7(&raw mut (*this).__elements, RvalueRef::bind(& mut ( * _a0 ) . __elements )) ;
    }
    unsafe fn __assign_moved_29_class_std_unique_ptr_int__0(
        this: LvalueRef<Self>,
        other: LvalueRef<std_tuple_std_unique_ptr_int__std_default_delete_int___>,
        mut _a1: std___cpp2rust_indices_0_,
    ) {
        let this = (this.as_ptr() as *mut std_tuple_std_unique_ptr_int__std_default_delete_int___);
        let other =
            (other.as_ptr() as *mut std_tuple_std_unique_ptr_int__std_default_delete_int___);
        ({
            let _other: *mut std_unique_ptr_int__std_default_delete_int__ =
                ((__cpp2rust_element_8(LvalueRef::bind(&mut (*other).__elements))).as_ptr()
                    as *mut std_unique_ptr_int__std_default_delete_int__);
            assign!(
                (*((__cpp2rust_element_8(LvalueRef::bind(&mut (*this).__elements),)).as_ptr()
                    as *mut std_unique_ptr_int__std_default_delete_int__)) = RvalueRef(*_other)
            )
        });
    }
}
impl MoveAssignable for std_tuple_std_unique_ptr_int__std_default_delete_int___ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_tuple_std_unique_ptr_int__std_default_delete_int___>,
    ) -> LvalueRef<std_tuple_std_unique_ptr_int__std_default_delete_int___> {
        let this = (this.as_ptr() as *mut std_tuple_std_unique_ptr_int__std_default_delete_int___);
        let other =
            (other.as_ptr() as *mut std_tuple_std_unique_ptr_int__std_default_delete_int___);
        std_tuple_std_unique_ptr_int__std_default_delete_int___::__assign_moved_29_class_std_unique_ptr_int__0 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , <std___cpp2rust_indices_0_ >::default() , ) ;
        return LvalueRef::bind(&mut (*this));
    }
}
pub unsafe fn get_9(t: LvalueRef<std_tuple_int__int_>) -> LvalueRef<i32> {
    let t = (t.as_ptr() as *mut std_tuple_int__int_);
    return LvalueRef::bind(
        ((__cpp2rust_element_5(LvalueRef::bind(&mut (*t).__elements))).as_ptr() as *mut i32),
    );
}
pub unsafe fn get_10(t: LvalueRef<std_tuple_int__int_>) -> LvalueRef<i32> {
    let t = (t.as_ptr() as *mut std_tuple_int__int_);
    return LvalueRef::bind(
        ((__cpp2rust_element_6(LvalueRef::bind(&mut (*t).__elements.__base))).as_ptr() as *mut i32),
    );
}
pub unsafe fn get_11(t: LvalueRef<std_tuple_S_ptr__int_>) -> LvalueRef<*mut S> {
    let t = (t.as_ptr() as *mut std_tuple_S_ptr__int_);
    return LvalueRef::bind(
        ((__cpp2rust_element_7(LvalueRef::bind(&mut (*t).__elements))).as_ptr() as *mut *mut S),
    );
}
pub unsafe fn get_12(t: LvalueRef<std_tuple_S_ptr__int_>) -> LvalueRef<i32> {
    let t = (t.as_ptr() as *mut std_tuple_S_ptr__int_);
    return LvalueRef::bind(
        ((__cpp2rust_element_6(LvalueRef::bind(&mut (*t).__elements.__base))).as_ptr() as *mut i32),
    );
}
pub unsafe fn get_13(
    t: LvalueRef<std_tuple_std_unique_ptr_int__std_default_delete_int___>,
) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__> {
    let t = (t.as_ptr() as *mut std_tuple_std_unique_ptr_int__std_default_delete_int___);
    return LvalueRef::bind(
        ((__cpp2rust_element_8(LvalueRef::bind(&mut (*t).__elements))).as_ptr()
            as *mut std_unique_ptr_int__std_default_delete_int__),
    );
}
pub unsafe fn get_14(t: RvalueRef<std_tuple_int__int_>) -> RvalueRef<i32> {
    let t = (t.as_ptr() as *mut std_tuple_int__int_);
    return RvalueRef::bind(
        ((__cpp2rust_element_5(LvalueRef::bind(&mut (*t).__elements))).as_ptr() as *mut i32),
    );
}
pub unsafe fn get_15(t: RvalueRef<std_tuple_int__int_>) -> RvalueRef<i32> {
    let t = (t.as_ptr() as *mut std_tuple_int__int_);
    return RvalueRef::bind(
        ((__cpp2rust_element_6(LvalueRef::bind(&mut (*t).__elements.__base))).as_ptr() as *mut i32),
    );
}
impl std___cpp2rust_partial_true___lambda_at_bind_front_cpp_15_7___int__int_ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        f: RvalueRef<FnPtr<fn(i32, i32, i32) -> i32>>,
        bound_2: RvalueRef<i32>,
        bound_3: RvalueRef<i32>,
    ) {
        let f = (f.as_ptr() as *mut FnPtr<fn(i32, i32, i32) -> i32>);
        let bound_2 = (bound_2.as_ptr() as *mut i32);
        let bound_3 = (bound_3.as_ptr() as *mut i32);
        (&raw mut (*this).__f).write((*f).move_from());
        std_tuple_int__int_::constructor_3_1(
            &raw mut (*this).__bound,
            RvalueRef::bind(bound_2),
            RvalueRef::bind(bound_3),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_partial_true___lambda_at_bind_front_cpp_15_7___int__int____invocable_std___cpp2rust_partial_true___lambda_at_bind_front_cpp_15_7___int__int__ref__int_
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_partial_true___lambda_at_bind_front_cpp_15_7___int__int____invocable_const_std___cpp2rust_partial_true___lambda_at_bind_front_cpp_15_7___int__int__ref__int_
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_partial_true___lambda_at_bind_front_cpp_15_7___int__int____invocable_std___cpp2rust_partial_true___lambda_at_bind_front_cpp_15_7___int__int___int_
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, VaArg, CppRecord, Destructible, TriviallyDestructible, CopyAssignable, MoveAssignable,
)]
pub struct std___cpp2rust_partial_true___lambda_at_bind_front_cpp_15_7___int__int_ {
    __f: FnPtr<fn(i32, i32, i32) -> i32>,
    __bound: std_tuple_int__int_,
}
impl std___cpp2rust_partial_true___lambda_at_bind_front_cpp_15_7___int__int_ {
    unsafe fn __call_1_class_std___cpp2rust_partial_true__class__lambda_at_bind_front_cpp_15_7___int__int__ref_0_1_int(
        self_: LvalueRef<std___cpp2rust_partial_true___lambda_at_bind_front_cpp_15_7___int__int_>,
        mut _a1: std_integer_sequence_unsigned_long__0__1_,
        args: RvalueRef<i32>,
    ) -> i32 {
        let self_ = (self_.as_ptr()
            as *mut std___cpp2rust_partial_true___lambda_at_bind_front_cpp_15_7___int__int_);
        let args = (args.as_ptr() as *mut i32);
        {
            return ({
                let _f: *mut FnPtr<fn(i32, i32, i32) -> i32> = &mut (*self_).__f;
                let _args_1: *mut i32 =
                    ((get_9(LvalueRef::bind(&mut (*self_).__bound))).as_ptr() as *mut i32);
                let _args_2: *mut i32 =
                    ((get_10(LvalueRef::bind(&mut (*self_).__bound))).as_ptr() as *mut i32);
                invoke_16(
                    LvalueRef::bind(_f),
                    LvalueRef::bind(_args_1),
                    LvalueRef::bind(_args_2),
                    RvalueRef::bind(args),
                )
            });
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __call_1_class_std___cpp2rust_partial_true__class__lambda_at_bind_front_cpp_15_7___int__int__0_1_int(
        self_: RvalueRef<std___cpp2rust_partial_true___lambda_at_bind_front_cpp_15_7___int__int_>,
        mut _a1: std_integer_sequence_unsigned_long__0__1_,
        args: RvalueRef<i32>,
    ) -> i32 {
        let self_ = (self_.as_ptr()
            as *mut std___cpp2rust_partial_true___lambda_at_bind_front_cpp_15_7___int__int_);
        let args = (args.as_ptr() as *mut i32);
        {
            return ({
                let _f: *mut FnPtr<fn(i32, i32, i32) -> i32> = &mut (*self_).__f;
                let _args_1: *mut i32 =
                    ((get_14(RvalueRef::bind(&mut (*self_).__bound))).as_ptr() as *mut i32);
                let _args_2: *mut i32 =
                    ((get_15(RvalueRef::bind(&mut (*self_).__bound))).as_ptr() as *mut i32);
                invoke_17(
                    RvalueRef::bind(_f),
                    RvalueRef::bind(_args_1),
                    RvalueRef::bind(_args_2),
                    RvalueRef::bind(args),
                )
            });
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_3_int(this: LvalueRef<Self>, args: RvalueRef<i32>) -> i32 {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_partial_true___lambda_at_bind_front_cpp_15_7___int__int_);
        let args = (args.as_ptr() as *mut i32);
        return std___cpp2rust_partial_true___lambda_at_bind_front_cpp_15_7___int__int_::__call_1_class_std___cpp2rust_partial_true__class__lambda_at_bind_front_cpp_15_7___int__int__ref_0_1_int ( LvalueRef ::bind ( & mut ( * this ) ) , <std_integer_sequence_unsigned_long__0__1_ >::default() , RvalueRef ::bind ( args ) , ) ;
    }
    pub unsafe fn operator_call_5_int(this: RvalueRef<Self>, args: RvalueRef<i32>) -> i32 {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_partial_true___lambda_at_bind_front_cpp_15_7___int__int_);
        let args = (args.as_ptr() as *mut i32);
        return std___cpp2rust_partial_true___lambda_at_bind_front_cpp_15_7___int__int_::__call_1_class_std___cpp2rust_partial_true__class__lambda_at_bind_front_cpp_15_7___int__int__0_1_int ( RvalueRef ::bind ( & mut ( * this ) ) , <std_integer_sequence_unsigned_long__0__1_ >::default() , RvalueRef ::bind ( args ) , ) ;
    }
}
impl std___cpp2rust_partial_true__int__S_ptr__int__int__const__S_ptr__int_ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        f: RvalueRef<
            MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<S>>, i32, i32) -> i32>>,
        >,
        bound_2: RvalueRef<*mut S>,
        bound_3: RvalueRef<i32>,
    ) {
        let f = (f.as_ptr()
            as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<S>>, i32, i32) -> i32>>);
        let bound_2 = (bound_2.as_ptr() as *mut *mut S);
        let bound_3 = (bound_3.as_ptr() as *mut i32);
        (&raw mut (*this).__f).write((*f));
        std_tuple_S_ptr__int_::constructor_3_1(
            &raw mut (*this).__bound,
            RvalueRef::bind(bound_2),
            RvalueRef::bind(bound_3),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_partial_true__int__S_ptr__int__int__const__S_ptr__int____invocable_std___cpp2rust_partial_true__int__S_ptr__int__int__const__S_ptr__int__ref__int_
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_partial_true__int__S_ptr__int__int__const__S_ptr__int____invocable_const_std___cpp2rust_partial_true__int__S_ptr__int__int__const__S_ptr__int__ref__int_
{
    __empty: u8,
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
pub struct std___cpp2rust_partial_true__int__S_ptr__int__int__const__S_ptr__int_ {
    __f: MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<S>>, i32, i32) -> i32>>,
    __bound: std_tuple_S_ptr__int_,
}
impl std___cpp2rust_partial_true__int__S_ptr__int__int__const__S_ptr__int_ {
    unsafe fn __call_1_class_std___cpp2rust_partial_true__int__S_ptr__int__int__const__struct_S_ptr__int__ref_0_1_int(
        self_: LvalueRef<std___cpp2rust_partial_true__int__S_ptr__int__int__const__S_ptr__int_>,
        mut _a1: std_integer_sequence_unsigned_long__0__1_,
        args: RvalueRef<i32>,
    ) -> i32 {
        let self_ = (self_.as_ptr()
            as *mut std___cpp2rust_partial_true__int__S_ptr__int__int__const__S_ptr__int_);
        let args = (args.as_ptr() as *mut i32);
        {
            return ({
                let _f: *mut MemberFunctionPointer<
                    Option<unsafe fn(LvalueRef<Const<S>>, i32, i32) -> i32>,
                > = &mut (*self_).__f;
                let _args_1: *mut *mut S =
                    ((get_11(LvalueRef::bind(&mut (*self_).__bound))).as_ptr() as *mut *mut S);
                let _args_2: *mut i32 =
                    ((get_12(LvalueRef::bind(&mut (*self_).__bound))).as_ptr() as *mut i32);
                invoke_18(
                    LvalueRef::bind(_f),
                    LvalueRef::bind(_args_1),
                    LvalueRef::bind(_args_2),
                    RvalueRef::bind(args),
                )
            });
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_3_int(this: LvalueRef<Self>, args: RvalueRef<i32>) -> i32 {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_partial_true__int__S_ptr__int__int__const__S_ptr__int_);
        let args = (args.as_ptr() as *mut i32);
        return std___cpp2rust_partial_true__int__S_ptr__int__int__const__S_ptr__int_::__call_1_class_std___cpp2rust_partial_true__int__S_ptr__int__int__const__struct_S_ptr__int__ref_0_1_int ( LvalueRef ::bind ( & mut ( * this ) ) , <std_integer_sequence_unsigned_long__0__1_ >::default() , RvalueRef ::bind ( args ) , ) ;
    }
}
impl std___cpp2rust_partial_true___lambda_at_bind_front_cpp_21_7___std_unique_ptr_int__std_default_delete_int___ { pub unsafe fn constructor_1_1(this: *mut Self, mut _a0: std___cpp2rust_elements_tag , f: RvalueRef<FnPtr<fn(LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__ >>,i32 ,) -> i32 > >, bound: RvalueRef<std_unique_ptr_int__std_default_delete_int__ >, ) { let f = (f.as_ptr() as *mut FnPtr<fn(LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__ >>,i32 ,) -> i32 > ); let bound = (bound.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__ ); (&raw mut (*this).__f).write(( * f ) .move_from() ); std_tuple_std_unique_ptr_int__std_default_delete_int___::constructor_3_1(&raw mut (*this).__bound, RvalueRef::bind(bound )) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_partial_true___lambda_at_bind_front_cpp_21_7___std_unique_ptr_int_____invocable_std___cpp2rust_partial_true___lambda_at_bind_front_cpp_21_7___std_unique_ptr_int__std_default_delete_int____ref__int_
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_partial_true___lambda_at_bind_front_cpp_21_7___std_unique_ptr_int_____invocable_const_std___cpp2rust_partial_true___lambda_at_bind_front_cpp_21_7___std_unique_ptr_int__std_default_delete_int____ref__int_
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_partial_true___lambda_at_bind_front_cpp_21_7___std_unique_ptr_int__std_default_delete_int___
{
    __f: FnPtr<fn(LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>, i32) -> i32>,
    __bound: std_tuple_std_unique_ptr_int__std_default_delete_int___,
}
impl std___cpp2rust_partial_true___lambda_at_bind_front_cpp_21_7___std_unique_ptr_int__std_default_delete_int___ { pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___cpp2rust_partial_true___lambda_at_bind_front_cpp_21_7___std_unique_ptr_int__std_default_delete_int___ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_partial_true___lambda_at_bind_front_cpp_21_7___std_unique_ptr_int__std_default_delete_int___ ); (&raw mut (*this).__f).write(( * _a0 ) . __f .move_from() ); std_tuple_std_unique_ptr_int__std_default_delete_int___::constructor_5(&raw mut (*this).__bound, RvalueRef::bind(& mut ( * _a0 ) . __bound )) ;
} unsafe fn __call_1_class_std___cpp2rust_partial_true__class__lambda_at_bind_front_cpp_21_7___class_std_unique_ptr_int____ref_0_int ( self_: LvalueRef<std___cpp2rust_partial_true___lambda_at_bind_front_cpp_21_7___std_unique_ptr_int__std_default_delete_int___ >, mut _a1 : std_integer_sequence_unsigned_long__0_ , args: RvalueRef<i32 >, ) -> i32 { let self_ = (self_.as_ptr() as *mut std___cpp2rust_partial_true___lambda_at_bind_front_cpp_21_7___std_unique_ptr_int__std_default_delete_int___ ); let args = (args.as_ptr() as *mut i32 ); { return ( { let _f: *mut FnPtr<fn(LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__ >>,i32 ,) -> i32 >  = & mut ( * self_ ) . __f ; let _args_1: *mut std_unique_ptr_int__std_default_delete_int__  = ((get_13 ( LvalueRef ::bind ( & mut ( * self_ ) . __bound ) , ) ).as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__ ) ; invoke_19 ( LvalueRef ::bind ( _f ) , LvalueRef ::bind ( _args_1 ) , RvalueRef ::bind ( args ) , ) } ) ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn operator_call_3_int ( this: LvalueRef<Self> , args: RvalueRef<i32 >, ) -> i32 { let this = (this.as_ptr() as *mut std___cpp2rust_partial_true___lambda_at_bind_front_cpp_21_7___std_unique_ptr_int__std_default_delete_int___ ); let args = (args.as_ptr() as *mut i32 ); return std___cpp2rust_partial_true___lambda_at_bind_front_cpp_21_7___std_unique_ptr_int__std_default_delete_int___::__call_1_class_std___cpp2rust_partial_true__class__lambda_at_bind_front_cpp_21_7___class_std_unique_ptr_int____ref_0_int ( LvalueRef ::bind ( & mut ( * this ) ) , <std_integer_sequence_unsigned_long__0_ >::default() , RvalueRef ::bind ( args ) , ) ;
} }
pub unsafe fn bind_front_20(
    f: RvalueRef<FnPtr<fn(i32, i32, i32) -> i32>>,
    args_1: RvalueRef<i32>,
    args_2: RvalueRef<i32>,
) -> std___cpp2rust_partial_true___lambda_at_bind_front_cpp_15_7___int__int_ {
    let f = (f.as_ptr() as *mut FnPtr<fn(i32, i32, i32) -> i32>);
    let args_1 = (args_1.as_ptr() as *mut i32);
    let args_2 = (args_2.as_ptr() as *mut i32);
    return {
        let mut __v: std___cpp2rust_partial_true___lambda_at_bind_front_cpp_15_7___int__int_ =
            ZeroInitialization::zero_init();
        std___cpp2rust_partial_true___lambda_at_bind_front_cpp_15_7___int__int_::constructor_1_1(
            &raw mut __v,
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind(f),
            RvalueRef::bind(args_1),
            RvalueRef::bind(args_2),
        );
        __v
    };
}
pub unsafe fn bind_front_21(
    f: RvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<S>>, i32, i32) -> i32>>>,
    args_1: RvalueRef<*mut S>,
    args_2: RvalueRef<i32>,
) -> std___cpp2rust_partial_true__int__S_ptr__int__int__const__S_ptr__int_ {
    let f = (f.as_ptr()
        as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<S>>, i32, i32) -> i32>>);
    let args_1 = (args_1.as_ptr() as *mut *mut S);
    let args_2 = (args_2.as_ptr() as *mut i32);
    return {
        let mut __v: std___cpp2rust_partial_true__int__S_ptr__int__int__const__S_ptr__int_ =
            ZeroInitialization::zero_init();
        std___cpp2rust_partial_true__int__S_ptr__int__int__const__S_ptr__int_::constructor_1_1(
            &raw mut __v,
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind(f),
            RvalueRef::bind(args_1),
            RvalueRef::bind(args_2),
        );
        __v
    };
}
pub unsafe fn bind_front_22(
    __return: *mut std___cpp2rust_partial_true___lambda_at_bind_front_cpp_21_7___std_unique_ptr_int__std_default_delete_int___,
    f: RvalueRef<
        FnPtr<fn(LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>, i32) -> i32>,
    >,
    args: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
) {
    let f = (f.as_ptr()
        as *mut FnPtr<
            fn(LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>, i32) -> i32,
        >);
    let args = (args.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__);
    std___cpp2rust_partial_true___lambda_at_bind_front_cpp_21_7___std_unique_ptr_int__std_default_delete_int___::constructor_1_1(__return, <std___cpp2rust_elements_tag >::default() , RvalueRef::bind(f ), RvalueRef::bind(args )) ;
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_int_ {
    __empty: u8,
}
impl std_default_delete_int_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut i32) {
        let this = (this.as_ptr() as *const std_default_delete_int_);
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            ((::std::mem::size_of::<i32>()) > (0_usize)),
            "sizeof(T) > 0"
        );;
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
            (_a1.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_);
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
            (this.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_);
        let mut deleter: std_default_delete_int_ = <std_default_delete_int_>::default();
        std_default_delete_int_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
    pub unsafe fn __reset(this: LvalueRef<Self>, mut p: *mut i32) {
        let this =
            (this.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_);
        let mut old: *mut i32 = (*this).pointer_;
        (*this).pointer_ = p;
        if !((old).is_null()) {
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__destroy(
                LvalueRef::bind(this),
                old,
            );
        }
    }
    pub unsafe fn __assign_8_int_ptr_struct_std_default_delete_int__1(
        this: LvalueRef<Self>,
        mut p: *mut i32,
        _a1: LvalueRef<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>,
    ) {
        let this =
            (this.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_);
        let _a1 =
            (_a1.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_);
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__reset(
            LvalueRef::bind(this),
            p,
        );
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
        let other = (other.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__);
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
        let this = (this.as_ptr() as *const std_unique_ptr_int__std_default_delete_int__);
        return LvalueRef::bind(&mut (*(*this).data_.pointer_));
    }
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> *mut i32 {
        let this = (this.as_ptr() as *const std_unique_ptr_int__std_default_delete_int__);
        return (*this).data_.pointer_;
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut i32 {
        let this = (this.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__);
        let mut p: *mut i32 = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible for std_unique_ptr_int__std_default_delete_int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut i32 = (*this).data_.pointer_;
                std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl MoveAssignable for std_unique_ptr_int__std_default_delete_int__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__> {
        let this = (this.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__);
        let other = (other.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__);
        ({
            let _p: *mut i32 = std_unique_ptr_int__std_default_delete_int__::release(
                LvalueRef::bind(&raw mut (*other)),
            );
            let _arg1: *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_ =
                &mut (*other).data_;
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__assign_8_int_ptr_struct_std_default_delete_int__1 ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , _p , LvalueRef ::bind ( _arg1 ) , )
        });
        return LvalueRef::bind(&mut (*this));
    }
}
pub unsafe fn operator_cmp_23(
    a: LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
    b: LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
) -> libcc2rs::StrongOrdering {
    let a = (a.as_ptr() as *const std_unique_ptr_int__std_default_delete_int__);
    let b = (b.as_ptr() as *const std_unique_ptr_int__std_default_delete_int__);
    return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
        &(std_unique_ptr_int__std_default_delete_int__::get(LvalueRef::bind(&raw const (*a)))),
        &(std_unique_ptr_int__std_default_delete_int__::get(LvalueRef::bind(&raw const (*b)))),
    ));
}
pub unsafe fn make_unique_24(
    __return: *mut std_unique_ptr_int__std_default_delete_int__,
    args: RvalueRef<i32>,
) {
    let args = (args.as_ptr() as *mut i32);
    std_unique_ptr_int__std_default_delete_int__::constructor_3_1(
        __return,
        (Box::leak(Box::new((*args))) as *mut i32),
    );
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct S {
    pub v: i32,
}
impl S {
    pub unsafe fn add(this: LvalueRef<Const<Self>>, mut a: i32, mut b: i32) -> i32 {
        let this = (this.as_ptr() as *const S);
        return (((*this).v) + ((a) * (b)));
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut c: std___cpp2rust_partial_true___lambda_at_bind_front_cpp_15_7___int__int_ = {
        temporary!(__tmp_0: FnPtr<fn(i32 ,i32 ,i32 ,) -> i32 > = ZeroInitialization::zero_init());
        temporary!(__tmp_1: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_2: i32 = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_0 = FnPtr::<fn(i32, i32, i32) -> i32>::new(
                    |mut a: i32, mut b: i32, mut c: i32| -> i32 {
                        unsafe {
                            return ((((a) * (100)) + ((b) * (10))) + (c));
                        }
                    }
                )
            );
            temporary!(__tmp_1 = 2);
            temporary!(__tmp_2 = 3);
            bind_front_20(
                RvalueRef::bind(&mut __tmp_0),
                RvalueRef::bind(&mut __tmp_1),
                RvalueRef::bind(&mut __tmp_2),
            )
        })
    };
    {
        temporary!(__tmp_4: i32 = ZeroInitialization::zero_init());
        {
            {
                let mut __tmp_3 = {
                    ({
                        temporary!(__tmp_4 = 1);
                        std___cpp2rust_partial_true___lambda_at_bind_front_cpp_15_7___int__int_ :: operator_call_3_int ( LvalueRef::bind(&raw mut c ) , RvalueRef ::bind ( & mut __tmp_4 ) , )
                    })
                };
                (*libcc2rs::cout_unsafe()).put((__tmp_3));
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        }
    };
    let mut s: S = S { v: 5 };
    let mut m: std___cpp2rust_partial_true__int__S_ptr__int__int__const__S_ptr__int_ = {
        temporary!(__tmp_5: MemberFunctionPointer< Option<unsafe fn(LvalueRef<Const<S >>,i32 ,i32 ,) -> i32 > > = ZeroInitialization::zero_init());
        temporary!(__tmp_6: *mut S = ZeroInitialization::zero_init());
        temporary!(__tmp_7: i32 = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_5 = MemberFunctionPointer::new(Some(
                    S::add as unsafe fn(LvalueRef<Const<S>>, i32, i32) -> i32
                ))
            );
            temporary!(__tmp_6 = (&mut s as *mut S));
            temporary!(__tmp_7 = 2);
            bind_front_21(
                RvalueRef::bind(&mut __tmp_5),
                RvalueRef::bind(&mut __tmp_6),
                RvalueRef::bind(&mut __tmp_7),
            )
        })
    };
    {
        temporary!(__tmp_9: i32 = ZeroInitialization::zero_init());
        {
            {
                let mut __tmp_8 = {
                    ({
                        temporary!(__tmp_9 = 3);
                        std___cpp2rust_partial_true__int__S_ptr__int__int__const__S_ptr__int_ :: operator_call_3_int ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_9 ) , )
                    })
                };
                (*libcc2rs::cout_unsafe()).put((__tmp_8));
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        }
    };
    object!(u, (std___cpp2rust_partial_true___lambda_at_bind_front_cpp_21_7___std_unique_ptr_int__std_default_delete_int___ ), |u| { temporary!(__tmp_10: FnPtr<fn(LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__ >>,i32 ,) -> i32 > = ZeroInitialization::zero_init());temporary!(__tmp_12: i32 = ZeroInitialization::zero_init());temporary!(__tmp_11: std_unique_ptr_int__std_default_delete_int__ = ZeroInitialization::zero_init());( { temporary!(__tmp_10 = FnPtr::<fn(LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__ >>,i32 ,) -> i32 >::new ( | p: LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__ >>, mut x : i32 , | -> i32 { unsafe { let p = (p.as_ptr() as *const std_unique_ptr_int__std_default_delete_int__ ); return ( ( ( * ((std_unique_ptr_int__std_default_delete_int__ :: operator_deref ( LvalueRef::bind(&raw const ( * p ) ) , ) ).as_ptr() as *mut i32 ) ) ) + ( x ) ) ;
} } ) ); temporary!(__tmp_11, ( { temporary!(__tmp_12 = 4 ); make_unique_24 ( &raw mut __tmp_11 , RvalueRef ::bind ( & mut __tmp_12 ) , ) } ) ); bind_front_22 ( u , RvalueRef ::bind ( & mut __tmp_10 ) , RvalueRef ::bind ( & mut __tmp_11 ) , ) } )  });
    {
        temporary!(__tmp_14: i32 = ZeroInitialization::zero_init());
        {
            {
                let mut __tmp_13 = {
                    ({
                        temporary!(__tmp_14 = 3);
                        std___cpp2rust_partial_true___lambda_at_bind_front_cpp_21_7___std_unique_ptr_int__std_default_delete_int___ :: operator_call_3_int ( LvalueRef::bind(&raw mut u ) , RvalueRef ::bind ( & mut __tmp_14 ) , )
                    })
                };
                (*libcc2rs::cout_unsafe()).put((__tmp_13));
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        }
    };
    let mut copy: std___cpp2rust_partial_true___lambda_at_bind_front_cpp_15_7___int__int_ =
        c.clone();
    {
        temporary!(__tmp_17: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_18: i32 = ZeroInitialization::zero_init());
        {
            match (({
                let mut __tmp_16 = {
                    ({
                        temporary!(__tmp_17 = 9);
                        std___cpp2rust_partial_true___lambda_at_bind_front_cpp_15_7___int__int_ :: operator_call_3_int ( LvalueRef::bind(&raw mut copy ) , RvalueRef ::bind ( & mut __tmp_17 ) , )
                    })
                };
                {
                    (*libcc2rs::cout_unsafe()).put((__tmp_16));
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream),)
            {
                (__tmp_15,) => {
                    (( * __tmp_15 ) ).put((( { temporary!(__tmp_18 = 8 ); std___cpp2rust_partial_true___lambda_at_bind_front_cpp_15_7___int__int_ :: operator_call_5_int ( RvalueRef::bind(&raw mut copy ) , RvalueRef ::bind ( & mut __tmp_18 ) , ) } ) ));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        }
    };
    0
}
pub unsafe fn invoke_16(
    f: LvalueRef<FnPtr<fn(i32, i32, i32) -> i32>>,
    args_1: LvalueRef<i32>,
    args_2: LvalueRef<i32>,
    args_3: RvalueRef<i32>,
) -> i32 {
    let f = (f.as_ptr() as *mut FnPtr<fn(i32, i32, i32) -> i32>);
    let args_1 = (args_1.as_ptr() as *mut i32);
    let args_2 = (args_2.as_ptr() as *mut i32);
    let args_3 = (args_3.as_ptr() as *mut i32);
    return ({
        let _args_1: *mut i32 = args_1;
        let _args_2: *mut i32 = args_2;
        __invoke_1(
            LvalueRef::bind(f),
            LvalueRef::bind(_args_1),
            LvalueRef::bind(_args_2),
            RvalueRef::bind(args_3),
        )
    });
}
pub unsafe fn invoke_17(
    f: RvalueRef<FnPtr<fn(i32, i32, i32) -> i32>>,
    args_1: RvalueRef<i32>,
    args_2: RvalueRef<i32>,
    args_3: RvalueRef<i32>,
) -> i32 {
    let f = (f.as_ptr() as *mut FnPtr<fn(i32, i32, i32) -> i32>);
    let args_1 = (args_1.as_ptr() as *mut i32);
    let args_2 = (args_2.as_ptr() as *mut i32);
    let args_3 = (args_3.as_ptr() as *mut i32);
    return ({
        let _args_1: *mut i32 = args_1;
        let _args_2: *mut i32 = args_2;
        let _args_3: *mut i32 = args_3;
        __invoke_4(
            RvalueRef::bind(f),
            RvalueRef::bind(_args_1),
            RvalueRef::bind(_args_2),
            RvalueRef::bind(_args_3),
        )
    });
}
pub unsafe fn invoke_18(
    f: LvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<S>>, i32, i32) -> i32>>>,
    args_1: LvalueRef<*mut S>,
    args_2: LvalueRef<i32>,
    args_3: RvalueRef<i32>,
) -> i32 {
    let f = (f.as_ptr()
        as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<S>>, i32, i32) -> i32>>);
    let args_1 = (args_1.as_ptr() as *mut *mut S);
    let args_2 = (args_2.as_ptr() as *mut i32);
    let args_3 = (args_3.as_ptr() as *mut i32);
    return __invoke_2(
        LvalueRef::bind(f),
        LvalueRef::bind(args_1),
        LvalueRef::bind(args_2),
        RvalueRef::bind(args_3),
    );
}
pub unsafe fn invoke_19(
    f: LvalueRef<
        FnPtr<fn(LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>, i32) -> i32>,
    >,
    args_1: LvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    args_2: RvalueRef<i32>,
) -> i32 {
    let f = (f.as_ptr()
        as *mut FnPtr<
            fn(LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>, i32) -> i32,
        >);
    let args_1 = (args_1.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__);
    let args_2 = (args_2.as_ptr() as *mut i32);
    return __invoke_3(
        LvalueRef::bind(f),
        LvalueRef::bind(args_1),
        RvalueRef::bind(args_2),
    );
}
impl CopyAssignable for std_tuple_S_ptr__int_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_S_ptr__int_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_S_ptr__int_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_S_ptr__int_::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_int__int_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__int_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_int__int_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__int_::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
