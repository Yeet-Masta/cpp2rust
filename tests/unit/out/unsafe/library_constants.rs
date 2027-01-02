#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn __invoke_0(f: LvalueRef<MoveOnly>) -> i32 {
    let f = f.as_ptr() as *mut MoveOnly;
    {
        return MoveOnly::operator_call(LvalueRef::bind(&raw mut (*f)));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_1(
    f: LvalueRef<std_multiplies_int_>,
    args_1: RvalueRef<i32>,
    args_2: RvalueRef<i32>,
) -> i32 {
    let f = f.as_ptr() as *mut std_multiplies_int_;
    let args_1 = args_1.as_ptr() as *mut i32;
    let args_2 = args_2.as_ptr() as *mut i32;
    {
        return {
            let _a: *const i32 = args_1;
            let _b: *const i32 = args_2;
            std_multiplies_int_::operator_call(
                LvalueRef::bind(&raw const (*f)),
                LvalueRef::bind(_a),
                LvalueRef::bind(_b),
            )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_2(
    f: LvalueRef<std_minus_int_>,
    args_1: LvalueRef<i32>,
    args_2: RvalueRef<i32>,
) -> i32 {
    let f = f.as_ptr() as *mut std_minus_int_;
    let args_1 = args_1.as_ptr() as *mut i32;
    let args_2 = args_2.as_ptr() as *mut i32;
    {
        return std_minus_int_::operator_call(
            LvalueRef::bind(&raw const (*f)),
            LvalueRef::bind(args_1),
            LvalueRef::bind(args_2),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_3(f: LvalueRef<Const<Both>>, args: RvalueRef<i32>) -> i32 {
    let f = f.as_ptr() as *const Both;
    let args = args.as_ptr() as *mut i32;
    {
        return Both::operator_call_1(LvalueRef::bind(&raw const (*f)), *args);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_4(f: LvalueRef<Both>, args: LvalueRef<i32>) -> i32 {
    let f = f.as_ptr() as *mut Both;
    let args = args.as_ptr() as *mut i32;
    {
        return Both::operator_call_2(LvalueRef::bind(&raw mut (*f)), *args);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_5(f: LvalueRef<ConstOnly>, args: RvalueRef<i32>) -> i32 {
    let f = f.as_ptr() as *mut ConstOnly;
    let args = args.as_ptr() as *mut i32;
    {
        return ConstOnly::operator_call(LvalueRef::bind(&raw const (*f)), *args);
    }
    panic!("ub: non-void function does not return a value")
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_minus_int_ {
    __empty: EmptyObject,
}
impl std_minus_int_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> i32 {
        let this = this.as_ptr() as *const std_minus_int_;
        let a = a.as_ptr() as *const i32;
        let b = b.as_ptr() as *const i32;
        return (*a) - (*b);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_multiplies_int_ {
    __empty: EmptyObject,
}
impl std_multiplies_int_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> i32 {
        let this = this.as_ptr() as *const std_multiplies_int_;
        let a = a.as_ptr() as *const i32;
        let b = b.as_ptr() as *const i32;
        return (*a) * (*b);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_allocator_arg_t {
    __empty: EmptyObject,
}
impl std___cpp2rust_tuple_elements_0__int__std___cpp2rust_placeholder_2__ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
        rest: LvalueRef<Const<std___cpp2rust_placeholder_2_>>,
    ) {
        let first = first.as_ptr() as *mut i32;
        let rest = rest.as_ptr() as *const std___cpp2rust_placeholder_2_;
        std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_2__::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            LvalueRef::bind(rest),
        );
        (&raw mut (*this).element).write(*first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_0__int__std___cpp2rust_placeholder_2__ {
    pub __base: std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_2__,
    pub element: i32,
}
impl std___cpp2rust_tuple_elements_0__int__std___cpp2rust_placeholder_2__ {}
impl std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_2__ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: LvalueRef<Const<std___cpp2rust_placeholder_2_>>,
    ) {
        let first = first.as_ptr() as *const std___cpp2rust_placeholder_2_;
        _ = <std___cpp2rust_tuple_elements_2_>::default();
        (&raw mut (*this).element).write(*first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_2__ {
    pub __base: EmptyBase<std___cpp2rust_tuple_elements_2_>,
    pub element: std___cpp2rust_placeholder_2_,
}
impl std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_2__ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_2_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_tuple_elements_2_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        _ = <Self as Default>::default();
    }
}
impl Default for std___cpp2rust_tuple_elements_2_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tuple_elements_2_ {
                __empty: EmptyObject::new(),
            }
        }
    }
}
impl std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1___std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2___ { pub unsafe fn constructor_2_1(this: *mut Self, mut tag: std___cpp2rust_elements_tag , first: LvalueRef<Const<std___cpp2rust_placeholder_1_ >>, rest: RvalueRef<std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2__ >, ) { let first =  first.as_ptr() as *const std___cpp2rust_placeholder_1_  ; let rest =  rest.as_ptr() as *mut std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2__  ; std___cpp2rust_tuple_elements_1__std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2___::constructor_2_1(&raw mut (*this).__base, tag , RvalueRef::bind(rest )) ;
(&raw mut (*this).element).write(  * first   ); } }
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
pub struct std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1___std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2___ { pub __base : std___cpp2rust_tuple_elements_1__std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2___ , pub element : std___cpp2rust_placeholder_1_ , }
impl std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1___std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2___ { }
impl std___cpp2rust_tuple_elements_1__std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2___ { pub unsafe fn constructor_2_1(this: *mut Self, mut _a0: std___cpp2rust_elements_tag , first: RvalueRef<std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2__ >, ) { let first =  first.as_ptr() as *mut std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2__  ; _ = <std___cpp2rust_tuple_elements_2_ >::default() ; (&raw mut (*this).element).write(  * first   ); } }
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
pub struct std___cpp2rust_tuple_elements_1__std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2___ { pub __base : EmptyBase< std___cpp2rust_tuple_elements_2_ > , pub element : std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2__ , }
impl std___cpp2rust_tuple_elements_1__std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2___ { }
impl std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1__ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
    ) {
        let first = first.as_ptr() as *const std___cpp2rust_placeholder_1_;
        _ = <std___cpp2rust_tuple_elements_1_>::default();
        (&raw mut (*this).element).write(*first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1__ {
    pub __base: EmptyBase<std___cpp2rust_tuple_elements_1_>,
    pub element: std___cpp2rust_placeholder_1_,
}
impl std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1__ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_1_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_tuple_elements_1_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        _ = <Self as Default>::default();
    }
}
impl Default for std___cpp2rust_tuple_elements_1_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tuple_elements_1_ {
                __empty: EmptyObject::new(),
            }
        }
    }
}
impl std___cpp2rust_tuple_elements_0__int_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
    ) {
        let first = first.as_ptr() as *mut i32;
        _ = <std___cpp2rust_tuple_elements_1_>::default();
        (&raw mut (*this).element).write(*first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_0__int_ {
    pub __base: EmptyBase<std___cpp2rust_tuple_elements_1_>,
    pub element: i32,
}
impl std___cpp2rust_tuple_elements_0__int_ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_elements_tag {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_indices__ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_indices_0__1_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_indices_0_ {
    __empty: EmptyObject,
}
pub unsafe fn __cpp2rust_element_6(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1___std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2___ >,
) -> LvalueRef<std___cpp2rust_placeholder_1_> {
    let elements =  elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1___std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2___  ;
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_7(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2___ >,
) -> LvalueRef<
    std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2__,
> {
    let elements =  elements.as_ptr() as *mut std___cpp2rust_tuple_elements_1__std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2___  ;
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_8(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int__std___cpp2rust_placeholder_2__>,
) -> LvalueRef<i32> {
    let elements = elements.as_ptr()
        as *mut std___cpp2rust_tuple_elements_0__int__std___cpp2rust_placeholder_2__;
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_9(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_2__>,
) -> LvalueRef<std___cpp2rust_placeholder_2_> {
    let elements =
        elements.as_ptr() as *mut std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_2__;
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_10(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1__>,
) -> LvalueRef<std___cpp2rust_placeholder_1_> {
    let elements =
        elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1__;
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_11(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int_>,
) -> LvalueRef<i32> {
    let elements = elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__int_;
    return LvalueRef::bind(&mut (*elements).element);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_convert_tag {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple__ {
    __empty: EmptyObject,
}
impl std_tuple__ {
    pub unsafe fn swap(this: LvalueRef<Self>, _a0: LvalueRef<std_tuple__>) {
        let this = this.as_ptr() as *mut std_tuple__;
        let _a0 = _a0.as_ptr() as *mut std_tuple__;
    }
}
impl std_tuple_int__std___cpp2rust_placeholder_2__ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        values_0: RvalueRef<i32>,
        values_1: LvalueRef<Const<std___cpp2rust_placeholder_2_>>,
    ) {
        let values_0 = values_0.as_ptr() as *mut i32;
        let values_1 = values_1.as_ptr() as *const std___cpp2rust_placeholder_2_;
        std___cpp2rust_tuple_elements_0__int__std___cpp2rust_placeholder_2__::constructor_2_1(
            &raw mut (*this).__elements,
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind(values_0),
            LvalueRef::bind(values_1),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple_int__std___cpp2rust_placeholder_2___unusable {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_int__std___cpp2rust_placeholder_2__ {
    pub __elements: std___cpp2rust_tuple_elements_0__int__std___cpp2rust_placeholder_2__,
}
impl std_tuple_int_ {
    pub unsafe fn constructor_3_1(this: *mut Self, values: RvalueRef<i32>) {
        let values = values.as_ptr() as *mut i32;
        std___cpp2rust_tuple_elements_0__int_::constructor_2_1(
            &raw mut (*this).__elements,
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind(values),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple_int__unusable {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_int_ {
    pub __elements: std___cpp2rust_tuple_elements_0__int_,
}
impl std_tuple_std___cpp2rust_placeholder_1___std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2___ { pub unsafe fn constructor_3_1(this: *mut Self, values_0: LvalueRef<Const<std___cpp2rust_placeholder_1_ >>, values_1: RvalueRef<std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2__ >, ) { let values_0 =  values_0.as_ptr() as *const std___cpp2rust_placeholder_1_  ; let values_1 =  values_1.as_ptr() as *mut std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2__  ; std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1___std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2___::constructor_2_1(&raw mut (*this).__elements, <std___cpp2rust_elements_tag >::default() , LvalueRef::bind(values_0 ), RvalueRef::bind(values_1 )) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple_std___cpp2rust_placeholder_1___std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2____unusable
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_std___cpp2rust_placeholder_1___std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2___ { pub __elements : std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1___std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2___ , }
impl std_tuple_std___cpp2rust_placeholder_1__ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        values: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
    ) {
        let values = values.as_ptr() as *const std___cpp2rust_placeholder_1_;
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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple_std___cpp2rust_placeholder_1___unusable {
    __empty: EmptyObject,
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
    t: LvalueRef<std_tuple_std___cpp2rust_placeholder_1___std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2___ >,
) -> LvalueRef<std___cpp2rust_placeholder_1_> {
    let t =  t.as_ptr() as *mut std_tuple_std___cpp2rust_placeholder_1___std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2___  ;
    return LvalueRef::bind(
        (__cpp2rust_element_6(LvalueRef::bind(&mut (*t).__elements))).as_ptr()
            as *mut std___cpp2rust_placeholder_1_,
    );
}
pub unsafe fn get_13(
    t: LvalueRef<std_tuple_std___cpp2rust_placeholder_1___std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2___ >,
) -> LvalueRef<
    std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2__,
> {
    let t =  t.as_ptr() as *mut std_tuple_std___cpp2rust_placeholder_1___std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2___  ;
    return LvalueRef ::bind (  (__cpp2rust_element_7 ( LvalueRef ::bind ( & mut ( * t ) . __elements . __base ) , ) ).as_ptr() as *mut std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2__   ) ;
}
pub unsafe fn get_14(
    t: LvalueRef<std_tuple_int__std___cpp2rust_placeholder_2__>,
) -> LvalueRef<i32> {
    let t = t.as_ptr() as *mut std_tuple_int__std___cpp2rust_placeholder_2__;
    return LvalueRef::bind(
        (__cpp2rust_element_8(LvalueRef::bind(&mut (*t).__elements))).as_ptr() as *mut i32,
    );
}
pub unsafe fn get_15(
    t: LvalueRef<std_tuple_int__std___cpp2rust_placeholder_2__>,
) -> LvalueRef<std___cpp2rust_placeholder_2_> {
    let t = t.as_ptr() as *mut std_tuple_int__std___cpp2rust_placeholder_2__;
    return LvalueRef::bind(
        (__cpp2rust_element_9(LvalueRef::bind(&mut (*t).__elements.__base))).as_ptr()
            as *mut std___cpp2rust_placeholder_2_,
    );
}
pub unsafe fn get_16(
    t: LvalueRef<std_tuple_std___cpp2rust_placeholder_1__>,
) -> LvalueRef<std___cpp2rust_placeholder_1_> {
    let t = t.as_ptr() as *mut std_tuple_std___cpp2rust_placeholder_1__;
    return LvalueRef::bind(
        (__cpp2rust_element_10(LvalueRef::bind(&mut (*t).__elements))).as_ptr()
            as *mut std___cpp2rust_placeholder_1_,
    );
}
pub unsafe fn get_17(t: LvalueRef<std_tuple_int_>) -> LvalueRef<i32> {
    let t = t.as_ptr() as *mut std_tuple_int_;
    return LvalueRef::bind(
        (__cpp2rust_element_11(LvalueRef::bind(&mut (*t).__elements))).as_ptr() as *mut i32,
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_placeholder_1_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_placeholder_2_ {
    __empty: EmptyObject,
}
pub static mut _1_18: std::cell::LazyCell<std___cpp2rust_placeholder_1_> =
    std::cell::LazyCell::new(|| unsafe { <std___cpp2rust_placeholder_1_>::default() });
pub static mut _2_19: std::cell::LazyCell<std___cpp2rust_placeholder_2_> =
    std::cell::LazyCell::new(|| unsafe { <std___cpp2rust_placeholder_2_>::default() });
impl std___cpp2rust_bind_std___cpp2rust_deduced__MoveOnly_ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        f: RvalueRef<MoveOnly>,
    ) {
        let f = f.as_ptr() as *mut MoveOnly;
        MoveOnly::constructor_2(&raw mut (*this).f_, RvalueRef::bind(f));
        (&raw mut (*this).bound_).write(<std_tuple__>::default());
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
pub struct std___cpp2rust_bind_std___cpp2rust_deduced__MoveOnly_ {
    pub __base: EmptyBase<std___cpp2rust_bind_result_std___cpp2rust_deduced__MoveOnly__void_>,
    f_: MoveOnly,
    bound_: std_tuple__,
}
impl std___cpp2rust_bind_std___cpp2rust_deduced__MoveOnly_ {
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_bind_std___cpp2rust_deduced__MoveOnly_>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std___cpp2rust_bind_std___cpp2rust_deduced__MoveOnly_;
        MoveOnly::constructor_2(&raw mut (*this).f_, RvalueRef::bind(&mut (*_a0).f_));
        (&raw mut (*this).bound_).write((*_a0).bound_);
    }
    pub unsafe fn operator_call_2(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut std___cpp2rust_bind_std___cpp2rust_deduced__MoveOnly_;
        return std___cpp2rust_bind_std___cpp2rust_deduced__MoveOnly_::__call_6_class_std___cpp2rust_bind_struct_std___cpp2rust_deduced__struct_MoveOnly_ ( LvalueRef ::bind ( & mut ( * this ) ) , <std___cpp2rust_indices__ >::default() , ) ;
    }
    unsafe fn __call_6_class_std___cpp2rust_bind_struct_std___cpp2rust_deduced__struct_MoveOnly_(
        self_: LvalueRef<std___cpp2rust_bind_std___cpp2rust_deduced__MoveOnly_>,
        mut _a1: std___cpp2rust_indices__,
    ) -> i32 {
        let self_ = self_.as_ptr() as *mut std___cpp2rust_bind_std___cpp2rust_deduced__MoveOnly_;
        let bound: *mut std_tuple__ = &mut (*self_).bound_;
        {
            return __invoke_0(LvalueRef::bind(&mut (*self_).f_));
        }
        panic!("ub: non-void function does not return a value")
    }
}
impl
    std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2__
{
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        f: RvalueRef<std_minus_int_>,
        bound_2: RvalueRef<i32>,
        bound_3: LvalueRef<Const<std___cpp2rust_placeholder_2_>>,
    ) {
        let f = f.as_ptr() as *mut std_minus_int_;
        let bound_2 = bound_2.as_ptr() as *mut i32;
        let bound_3 = bound_3.as_ptr() as *const std___cpp2rust_placeholder_2_;
        (&raw mut (*this).f_).write(*f);
        std_tuple_int__std___cpp2rust_placeholder_2__::constructor_3_1(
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
pub struct std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2__
{
    pub __base: EmptyBase<std___cpp2rust_bind_result_std___cpp2rust_deduced__std_minus_int___void_>,
    f_: std_minus_int_,
    bound_: std_tuple_int__std___cpp2rust_placeholder_2__,
}
impl
    std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2__
{
    pub unsafe fn operator_call_2_int_int(
        this: LvalueRef<Self>,
        args_0: RvalueRef<i32>,
        args_1: RvalueRef<i32>,
    ) -> i32 {
        let this =  this.as_ptr() as *mut std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2__  ;
        let args_0 = args_0.as_ptr() as *mut i32;
        let args_1 = args_1.as_ptr() as *mut i32;
        return {
            let _args_2: *mut i32 = args_0;
            let _args_3: *mut i32 = args_1;
            std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2__::__call_6_class_std___cpp2rust_bind_struct_std___cpp2rust_deduced__struct_std_minus_int___int__struct_std___cpp2rust_placeholder_2____0_1_int_int ( LvalueRef ::bind ( & mut ( * this ) ) , <std___cpp2rust_indices_0__1_ >::default() , RvalueRef ::bind ( _args_2 ) , RvalueRef ::bind ( _args_3 ) , )
        };
    }
    unsafe fn __call_6_class_std___cpp2rust_bind_struct_std___cpp2rust_deduced__struct_std_minus_int___int__struct_std___cpp2rust_placeholder_2____0_1_int_int(
        self_: LvalueRef<std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2__ >,
        mut _a1: std___cpp2rust_indices_0__1_,
        args_2: RvalueRef<i32>,
        args_3: RvalueRef<i32>,
    ) -> i32 {
        let self_ =  self_.as_ptr() as *mut std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2__  ;
        let args_2 = args_2.as_ptr() as *mut i32;
        let args_3 = args_3.as_ptr() as *mut i32;
        let bound: *mut std_tuple_int__std___cpp2rust_placeholder_2__ = &mut (*self_).bound_;
        {
            return {
                let _args_1: *mut i32 = ({
                    let _arg1: *mut i32 = args_2;
                    let _arg2: *mut i32 = args_3;
                    std___cpp2rust_bound_int__void_::get_1_int_int_int(
                        LvalueRef::bind((get_14(LvalueRef::bind(bound))).as_ptr() as *mut i32),
                        RvalueRef::bind(_arg1),
                        RvalueRef::bind(_arg2),
                    )
                })
                .as_ptr() as *mut i32;
                let _args_2: *mut i32  =  (  { let _args_1: *mut i32  = args_2 ; let _args_2: *mut i32  = args_3 ; std___cpp2rust_bound_std___cpp2rust_placeholder_2___void_::get_1_struct_std___cpp2rust_placeholder_2__int_int ( LvalueRef ::bind (  (get_15 ( LvalueRef ::bind ( bound ) , ) ).as_ptr() as *mut std___cpp2rust_placeholder_2_   ) , RvalueRef ::bind ( _args_1 ) , RvalueRef ::bind ( _args_2 ) , ) }   ).as_ptr() as *mut i32   ;
                __invoke_2(
                    LvalueRef::bind(&mut (*self_).f_),
                    LvalueRef::bind(_args_1),
                    RvalueRef::bind(_args_2),
                )
            };
        }
        panic!("ub: non-void function does not return a value")
    }
}
impl std___cpp2rust_bind_std___cpp2rust_deduced__std_multiplies_int___std___cpp2rust_placeholder_1___std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2___ { pub unsafe fn constructor_1_1(this: *mut Self, mut _a0: std___cpp2rust_elements_tag , f: RvalueRef<std_multiplies_int_ >, bound_2: LvalueRef<Const<std___cpp2rust_placeholder_1_ >>, bound_3: RvalueRef<std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2__ >, ) { let f =  f.as_ptr() as *mut std_multiplies_int_  ; let bound_2 =  bound_2.as_ptr() as *const std___cpp2rust_placeholder_1_  ; let bound_3 =  bound_3.as_ptr() as *mut std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2__  ; (&raw mut (*this).f_).write(  * f   ); std_tuple_std___cpp2rust_placeholder_1___std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2___::constructor_3_1(&raw mut (*this).bound_, LvalueRef::bind(bound_2 ), RvalueRef::bind(bound_3 )) ;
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
pub struct std___cpp2rust_bind_std___cpp2rust_deduced__std_multiplies_int___std___cpp2rust_placeholder_1___std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2___ { pub __base : EmptyBase< std___cpp2rust_bind_result_std___cpp2rust_deduced__std_multiplies_int___void_ > , f_ : std_multiplies_int_ , bound_ : std_tuple_std___cpp2rust_placeholder_1___std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2___ , }
impl std___cpp2rust_bind_std___cpp2rust_deduced__std_multiplies_int___std___cpp2rust_placeholder_1___std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2___ { pub unsafe fn operator_call_2_int_int ( this: LvalueRef<Self> , args_0: RvalueRef<i32 >, args_1: RvalueRef<i32 >, ) -> i32 { let this =  this.as_ptr() as *mut std___cpp2rust_bind_std___cpp2rust_deduced__std_multiplies_int___std___cpp2rust_placeholder_1___std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2___  ; let args_0 =  args_0.as_ptr() as *mut i32  ; let args_1 =  args_1.as_ptr() as *mut i32  ; return   { let _args_2: *mut i32  = args_0 ; let _args_3: *mut i32  = args_1 ; std___cpp2rust_bind_std___cpp2rust_deduced__std_multiplies_int___std___cpp2rust_placeholder_1___std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2___::__call_6_class_std___cpp2rust_bind_struct_std___cpp2rust_deduced__struct_std_multiplies_int___struct_std___cpp2rust_placeholder_1___class_std___cpp2rust_bind_struct_std___cpp2rust_deduced__struct_std_minus_int___int__struct_std___cpp2rust_placeholder_2______0_1_int_int ( LvalueRef ::bind ( & mut ( * this ) ) , <std___cpp2rust_indices_0__1_ >::default() , RvalueRef ::bind ( _args_2 ) , RvalueRef ::bind ( _args_3 ) , ) }   ;
} unsafe fn __call_6_class_std___cpp2rust_bind_struct_std___cpp2rust_deduced__struct_std_multiplies_int___struct_std___cpp2rust_placeholder_1___class_std___cpp2rust_bind_struct_std___cpp2rust_deduced__struct_std_minus_int___int__struct_std___cpp2rust_placeholder_2______0_1_int_int ( self_: LvalueRef<std___cpp2rust_bind_std___cpp2rust_deduced__std_multiplies_int___std___cpp2rust_placeholder_1___std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2___ >, mut _a1 : std___cpp2rust_indices_0__1_ , args_2: RvalueRef<i32 >, args_3: RvalueRef<i32 >, ) -> i32 { let self_ =  self_.as_ptr() as *mut std___cpp2rust_bind_std___cpp2rust_deduced__std_multiplies_int___std___cpp2rust_placeholder_1___std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2___  ; let args_2 =  args_2.as_ptr() as *mut i32  ; let args_3 =  args_3.as_ptr() as *mut i32  ; let bound : *mut std_tuple_std___cpp2rust_placeholder_1___std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2___ = & mut ( * self_ ) . bound_ ;
;
;
{ return { temporary!(__tmp_0: i32 = ZeroInitialization::zero_init());  { let _args_1: *mut i32  =  (  { let _args_1: *mut i32  = args_2 ; let _args_2: *mut i32  = args_3 ; std___cpp2rust_bound_std___cpp2rust_placeholder_1___void_::get_1_struct_std___cpp2rust_placeholder_1__int_int ( LvalueRef ::bind (  (get_12 ( LvalueRef ::bind ( bound ) , ) ).as_ptr() as *mut std___cpp2rust_placeholder_1_   ) , RvalueRef ::bind ( _args_1 ) , RvalueRef ::bind ( _args_2 ) , ) }   ).as_ptr() as *mut i32   ; temporary!(__tmp_0 =   { let _args_1: *mut i32  = args_2 ; let _args_2: *mut i32  = args_3 ; std___cpp2rust_bound_std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2____void_::get_1_class_std___cpp2rust_bind_struct_std___cpp2rust_deduced__struct_std_minus_int___int__struct_std___cpp2rust_placeholder_2____int_int ( LvalueRef ::bind (  (get_13 ( LvalueRef ::bind ( bound ) , ) ).as_ptr() as *mut std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2__   ) , RvalueRef ::bind ( _args_1 ) , RvalueRef ::bind ( _args_2 ) , ) }   ); __invoke_1 ( LvalueRef ::bind ( & mut ( * self_ ) . f_ ) , RvalueRef ::bind ( _args_1 ) , RvalueRef ::bind ( & mut __tmp_0 ) , ) }   } ;
} panic!("ub: non-void function does not return a value") } }
impl std___cpp2rust_bind_std___cpp2rust_deduced__Both__std___cpp2rust_placeholder_1__ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        f: RvalueRef<Both>,
        bound: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
    ) {
        let f = f.as_ptr() as *mut Both;
        let bound = bound.as_ptr() as *const std___cpp2rust_placeholder_1_;
        (&raw mut (*this).f_).write(*f);
        std_tuple_std___cpp2rust_placeholder_1__::constructor_2_1(
            &raw mut (*this).bound_,
            LvalueRef::bind(bound),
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
pub struct std___cpp2rust_bind_std___cpp2rust_deduced__Both__std___cpp2rust_placeholder_1__ {
    pub __base: EmptyBase<std___cpp2rust_bind_result_std___cpp2rust_deduced__Both__void_>,
    f_: Both,
    bound_: std_tuple_std___cpp2rust_placeholder_1__,
}
impl std___cpp2rust_bind_std___cpp2rust_deduced__Both__std___cpp2rust_placeholder_1__ {
    pub unsafe fn operator_call_3_int_const_class_std___cpp2rust_bind_struct_std___cpp2rust_deduced__struct_Both__struct_std___cpp2rust_placeholder_1___(
        this: LvalueRef<Const<Self>>,
        args: RvalueRef<i32>,
    ) -> i32 {
        let this =  this.as_ptr() as *const std___cpp2rust_bind_std___cpp2rust_deduced__Both__std___cpp2rust_placeholder_1__  ;
        let args = args.as_ptr() as *mut i32;
        return std___cpp2rust_bind_std___cpp2rust_deduced__Both__std___cpp2rust_placeholder_1__::__call_6_const_class_std___cpp2rust_bind_struct_std___cpp2rust_deduced__struct_Both__struct_std___cpp2rust_placeholder_1____0_int ( LvalueRef ::bind ( & ( * this ) ) , <std___cpp2rust_indices_0_ >::default() , RvalueRef ::bind ( args ) , ) ;
    }
    unsafe fn __call_6_const_class_std___cpp2rust_bind_struct_std___cpp2rust_deduced__struct_Both__struct_std___cpp2rust_placeholder_1____0_int(
        self_: LvalueRef<
            Const<std___cpp2rust_bind_std___cpp2rust_deduced__Both__std___cpp2rust_placeholder_1__>,
        >,
        mut _a1: std___cpp2rust_indices_0_,
        args: RvalueRef<i32>,
    ) -> i32 {
        let self_ =  self_.as_ptr() as *const std___cpp2rust_bind_std___cpp2rust_deduced__Both__std___cpp2rust_placeholder_1__  ;
        let args = args.as_ptr() as *mut i32;
        let bound: *mut std_tuple_std___cpp2rust_placeholder_1__ =
            &mut (*(&raw const (*self_).bound_ as *mut std_tuple_std___cpp2rust_placeholder_1__));
        {
            return __invoke_3 ( LvalueRef ::bind ( & ( * self_ ) . f_ ) , RvalueRef ::bind (  (std___cpp2rust_bound_std___cpp2rust_placeholder_1___void_::get_1_const_struct_std___cpp2rust_placeholder_1__int ( LvalueRef ::bind (  (get_16 ( LvalueRef ::bind ( bound ) , ) ).as_ptr() as *mut std___cpp2rust_placeholder_1_   ) , RvalueRef ::bind ( args ) , ) ).as_ptr() as *mut i32   ) , ) ;
        }
        panic!("ub: non-void function does not return a value")
    }
}
impl std___cpp2rust_bind_std___cpp2rust_deduced__Both__int_ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        f: RvalueRef<Both>,
        bound: RvalueRef<i32>,
    ) {
        let f = f.as_ptr() as *mut Both;
        let bound = bound.as_ptr() as *mut i32;
        (&raw mut (*this).f_).write(*f);
        std_tuple_int_::constructor_3_1(&raw mut (*this).bound_, RvalueRef::bind(bound));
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
pub struct std___cpp2rust_bind_std___cpp2rust_deduced__Both__int_ {
    pub __base: EmptyBase<std___cpp2rust_bind_result_std___cpp2rust_deduced__Both__void_>,
    f_: Both,
    bound_: std_tuple_int_,
}
impl std___cpp2rust_bind_std___cpp2rust_deduced__Both__int_ {
    pub unsafe fn operator_call_2(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut std___cpp2rust_bind_std___cpp2rust_deduced__Both__int_;
        return std___cpp2rust_bind_std___cpp2rust_deduced__Both__int_::__call_6_class_std___cpp2rust_bind_struct_std___cpp2rust_deduced__struct_Both__int__0 ( LvalueRef ::bind ( & mut ( * this ) ) , <std___cpp2rust_indices_0_ >::default() , ) ;
    }
    unsafe fn __call_6_class_std___cpp2rust_bind_struct_std___cpp2rust_deduced__struct_Both__int__0(
        self_: LvalueRef<std___cpp2rust_bind_std___cpp2rust_deduced__Both__int_>,
        mut _a1: std___cpp2rust_indices_0_,
    ) -> i32 {
        let self_ = self_.as_ptr() as *mut std___cpp2rust_bind_std___cpp2rust_deduced__Both__int_;
        let bound: *mut std_tuple_int_ = &mut (*self_).bound_;
        {
            return __invoke_4(
                LvalueRef::bind(&mut (*self_).f_),
                LvalueRef::bind(
                    (std___cpp2rust_bound_int__void_::get_1_int(LvalueRef::bind(
                        (get_17(LvalueRef::bind(bound))).as_ptr() as *mut i32,
                    )))
                    .as_ptr() as *mut i32,
                ),
            );
        }
        panic!("ub: non-void function does not return a value")
    }
}
impl std___cpp2rust_bind_std___cpp2rust_deduced__ConstOnly__std___cpp2rust_placeholder_1__ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        f: RvalueRef<ConstOnly>,
        bound: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
    ) {
        let f = f.as_ptr() as *mut ConstOnly;
        let bound = bound.as_ptr() as *const std___cpp2rust_placeholder_1_;
        (&raw mut (*this).f_).write(*f);
        std_tuple_std___cpp2rust_placeholder_1__::constructor_2_1(
            &raw mut (*this).bound_,
            LvalueRef::bind(bound),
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
pub struct std___cpp2rust_bind_std___cpp2rust_deduced__ConstOnly__std___cpp2rust_placeholder_1__ {
    pub __base: EmptyBase<std___cpp2rust_bind_result_std___cpp2rust_deduced__ConstOnly__void_>,
    f_: ConstOnly,
    bound_: std_tuple_std___cpp2rust_placeholder_1__,
}
impl std___cpp2rust_bind_std___cpp2rust_deduced__ConstOnly__std___cpp2rust_placeholder_1__ {
    pub unsafe fn operator_call_2_int(this: LvalueRef<Self>, args: RvalueRef<i32>) -> i32 {
        let this =  this.as_ptr() as *mut std___cpp2rust_bind_std___cpp2rust_deduced__ConstOnly__std___cpp2rust_placeholder_1__  ;
        let args = args.as_ptr() as *mut i32;
        return std___cpp2rust_bind_std___cpp2rust_deduced__ConstOnly__std___cpp2rust_placeholder_1__::__call_6_class_std___cpp2rust_bind_struct_std___cpp2rust_deduced__struct_ConstOnly__struct_std___cpp2rust_placeholder_1____0_int ( LvalueRef ::bind ( & mut ( * this ) ) , <std___cpp2rust_indices_0_ >::default() , RvalueRef ::bind ( args ) , ) ;
    }
    unsafe fn __call_6_class_std___cpp2rust_bind_struct_std___cpp2rust_deduced__struct_ConstOnly__struct_std___cpp2rust_placeholder_1____0_int(
        self_: LvalueRef<
            std___cpp2rust_bind_std___cpp2rust_deduced__ConstOnly__std___cpp2rust_placeholder_1__,
        >,
        mut _a1: std___cpp2rust_indices_0_,
        args: RvalueRef<i32>,
    ) -> i32 {
        let self_ =  self_.as_ptr() as *mut std___cpp2rust_bind_std___cpp2rust_deduced__ConstOnly__std___cpp2rust_placeholder_1__  ;
        let args = args.as_ptr() as *mut i32;
        let bound: *mut std_tuple_std___cpp2rust_placeholder_1__ = &mut (*self_).bound_;
        {
            return __invoke_5 ( LvalueRef ::bind ( & mut ( * self_ ) . f_ ) , RvalueRef ::bind (  (std___cpp2rust_bound_std___cpp2rust_placeholder_1___void_::get_1_struct_std___cpp2rust_placeholder_1__int ( LvalueRef ::bind (  (get_16 ( LvalueRef ::bind ( bound ) , ) ).as_ptr() as *mut std___cpp2rust_placeholder_1_   ) , RvalueRef ::bind ( args ) , ) ).as_ptr() as *mut i32   ) , ) ;
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub unsafe fn __cpp2rust_nth_argument_20(
    arg: RvalueRef<i32>,
    args: RvalueRef<i32>,
) -> RvalueRef<i32> {
    let arg = arg.as_ptr() as *mut i32;
    let args = args.as_ptr() as *mut i32;
    {
        return RvalueRef::bind(arg);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_nth_argument_21(
    arg: RvalueRef<i32>,
    args: RvalueRef<i32>,
) -> RvalueRef<i32> {
    let arg = arg.as_ptr() as *mut i32;
    let args = args.as_ptr() as *mut i32;
    {
        return RvalueRef::bind(
            (__cpp2rust_nth_argument_22(RvalueRef::bind(args))).as_ptr() as *mut i32
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_nth_argument_22(arg: RvalueRef<i32>) -> RvalueRef<i32> {
    let arg = arg.as_ptr() as *mut i32;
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
pub struct std___cpp2rust_bound_int__result_int__int__int_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_int__result_const_int__int__int_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_int__result_volatile_int__int__int_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_int__result_const_volatile_int__int__int_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_int__result_int_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_int__result_const_int_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_int__result_volatile_int_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_int__result_const_volatile_int_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_int__void_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_bound_int__void_ {
    pub unsafe fn get_1_int_int_int(
        bound: LvalueRef<i32>,
        _a1: RvalueRef<i32>,
        _a2: RvalueRef<i32>,
    ) -> LvalueRef<i32> {
        let bound = bound.as_ptr() as *mut i32;
        let _a1 = _a1.as_ptr() as *mut i32;
        let _a2 = _a2.as_ptr() as *mut i32;
        return LvalueRef::bind(bound);
    }
    pub unsafe fn get_1_int(bound: LvalueRef<i32>) -> LvalueRef<i32> {
        let bound = bound.as_ptr() as *mut i32;
        return LvalueRef::bind(bound);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_2___result_std___cpp2rust_placeholder_2___int__int_
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_2___result_const_std___cpp2rust_placeholder_2___int__int_
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_2___result_volatile_std___cpp2rust_placeholder_2___int__int_
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_2___result_const_volatile_std___cpp2rust_placeholder_2___int__int_
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_2___void_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_bound_std___cpp2rust_placeholder_2___void_ {
    pub unsafe fn get_1_struct_std___cpp2rust_placeholder_2__int_int(
        _a0: LvalueRef<std___cpp2rust_placeholder_2_>,
        args_1: RvalueRef<i32>,
        args_2: RvalueRef<i32>,
    ) -> RvalueRef<i32> {
        let _a0 = _a0.as_ptr() as *mut std___cpp2rust_placeholder_2_;
        let args_1 = args_1.as_ptr() as *mut i32;
        let args_2 = args_2.as_ptr() as *mut i32;
        return RvalueRef::bind(
            ({
                let _arg: *mut i32 = args_1;
                let _args: *mut i32 = args_2;
                __cpp2rust_nth_argument_21(RvalueRef::bind(_arg), RvalueRef::bind(_args))
            })
            .as_ptr() as *mut i32,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_1___result_std___cpp2rust_placeholder_1___int__int_
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_1___result_const_std___cpp2rust_placeholder_1___int__int_
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_1___result_volatile_std___cpp2rust_placeholder_1___int__int_
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_1___result_const_volatile_std___cpp2rust_placeholder_1___int__int_
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_1___result_const_std___cpp2rust_placeholder_1___int_
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_1___result_const_volatile_std___cpp2rust_placeholder_1___int_
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_1___result_std___cpp2rust_placeholder_1___int_
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_1___result_volatile_std___cpp2rust_placeholder_1___int_
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_1___void_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_bound_std___cpp2rust_placeholder_1___void_ {
    pub unsafe fn get_1_struct_std___cpp2rust_placeholder_1__int_int(
        _a0: LvalueRef<std___cpp2rust_placeholder_1_>,
        args_1: RvalueRef<i32>,
        args_2: RvalueRef<i32>,
    ) -> RvalueRef<i32> {
        let _a0 = _a0.as_ptr() as *mut std___cpp2rust_placeholder_1_;
        let args_1 = args_1.as_ptr() as *mut i32;
        let args_2 = args_2.as_ptr() as *mut i32;
        return RvalueRef::bind(
            ({
                let _arg: *mut i32 = args_1;
                let _args: *mut i32 = args_2;
                __cpp2rust_nth_argument_20(RvalueRef::bind(_arg), RvalueRef::bind(_args))
            })
            .as_ptr() as *mut i32,
        );
    }
    pub unsafe fn get_1_const_struct_std___cpp2rust_placeholder_1__int(
        _a0: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
        args: RvalueRef<i32>,
    ) -> RvalueRef<i32> {
        let _a0 = _a0.as_ptr() as *const std___cpp2rust_placeholder_1_;
        let args = args.as_ptr() as *mut i32;
        return RvalueRef::bind(
            (__cpp2rust_nth_argument_22(RvalueRef::bind(args))).as_ptr() as *mut i32
        );
    }
    pub unsafe fn get_1_struct_std___cpp2rust_placeholder_1__int(
        _a0: LvalueRef<std___cpp2rust_placeholder_1_>,
        args: RvalueRef<i32>,
    ) -> RvalueRef<i32> {
        let _a0 = _a0.as_ptr() as *mut std___cpp2rust_placeholder_1_;
        let args = args.as_ptr() as *mut i32;
        return RvalueRef::bind(
            (__cpp2rust_nth_argument_22(RvalueRef::bind(args))).as_ptr() as *mut i32
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2____result_std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2____int__int_
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2____result_const_std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2____int__int_
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2____result_volatile_std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2____int__int_
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2____result_const_volatile_std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2____int__int_
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2____void_
{
    __empty: EmptyObject,
}
impl std___cpp2rust_bound_std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2____void_ { pub unsafe fn get_1_class_std___cpp2rust_bind_struct_std___cpp2rust_deduced__struct_std_minus_int___int__struct_std___cpp2rust_placeholder_2____int_int ( bound: LvalueRef<std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2__ >, args_1: RvalueRef<i32 >, args_2: RvalueRef<i32 >, ) -> i32 { let bound =  bound.as_ptr() as *mut std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2__  ; let args_1 =  args_1.as_ptr() as *mut i32  ; let args_2 =  args_2.as_ptr() as *mut i32  ; return   { let _args_0: *mut i32  = args_1 ; let _args_1: *mut i32  = args_2 ; std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2__ :: operator_call_2_int_int ( LvalueRef::bind(&raw mut ( * bound ) ) , RvalueRef ::bind ( _args_0 ) , RvalueRef ::bind ( _args_1 ) , ) }   ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_deduced {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bind_result_std___cpp2rust_deduced__MoveOnly__void_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bind_result_std___cpp2rust_deduced__std_minus_int___void_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bind_result_std___cpp2rust_deduced__std_multiplies_int___void_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bind_result_std___cpp2rust_deduced__Both__void_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bind_result_std___cpp2rust_deduced__ConstOnly__void_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_bind_std___cpp2rust_deduced__MoveOnly_ {}
impl
    std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2__
{
}
impl std___cpp2rust_bind_std___cpp2rust_deduced__std_multiplies_int___std___cpp2rust_placeholder_1___std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2___ { }
impl std___cpp2rust_bind_std___cpp2rust_deduced__Both__std___cpp2rust_placeholder_1__ {}
impl std___cpp2rust_bind_std___cpp2rust_deduced__Both__int_ {}
impl std___cpp2rust_bind_std___cpp2rust_deduced__ConstOnly__std___cpp2rust_placeholder_1__ {}
pub unsafe fn bind_23(
    __return: *mut std___cpp2rust_bind_std___cpp2rust_deduced__MoveOnly_,
    f: RvalueRef<MoveOnly>,
) {
    let f = f.as_ptr() as *mut MoveOnly;
    std___cpp2rust_bind_std___cpp2rust_deduced__MoveOnly_::constructor_1_1(
        __return,
        <std___cpp2rust_elements_tag>::default(),
        RvalueRef::bind(f),
    );
    return;
}
pub unsafe fn bind_24(
    f: RvalueRef<std_minus_int_>,
    args_1: RvalueRef<i32>,
    args_2: LvalueRef<Const<std___cpp2rust_placeholder_2_>>,
) -> std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2__
{
    let f = f.as_ptr() as *mut std_minus_int_;
    let args_1 = args_1.as_ptr() as *mut i32;
    let args_2 = args_2.as_ptr() as *const std___cpp2rust_placeholder_2_;
    return {
        let mut __v: std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2__  = ZeroInitialization::zero_init();
        std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2__::constructor_1_1(&raw mut __v, <std___cpp2rust_elements_tag >::default() , RvalueRef::bind(f ), RvalueRef::bind(args_1 ), LvalueRef::bind(args_2 )) ;
        __v
    };
}pub unsafe fn bind_25 ( f: RvalueRef<std_multiplies_int_ >, args_1: LvalueRef<Const<std___cpp2rust_placeholder_1_ >>, args_2: RvalueRef<std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2__ >, ) -> std___cpp2rust_bind_std___cpp2rust_deduced__std_multiplies_int___std___cpp2rust_placeholder_1___std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2___{
    let f = f.as_ptr() as *mut std_multiplies_int_;
    let args_1 = args_1.as_ptr() as *const std___cpp2rust_placeholder_1_;
    let args_2 =  args_2.as_ptr() as *mut std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2__  ;
    return {
        let mut __v: std___cpp2rust_bind_std___cpp2rust_deduced__std_multiplies_int___std___cpp2rust_placeholder_1___std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2___  = ZeroInitialization::zero_init();
        std___cpp2rust_bind_std___cpp2rust_deduced__std_multiplies_int___std___cpp2rust_placeholder_1___std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2___::constructor_1_1(&raw mut __v, <std___cpp2rust_elements_tag >::default() , RvalueRef::bind(f ), LvalueRef::bind(args_1 ), RvalueRef::bind(args_2 )) ;
        __v
    };
}
pub unsafe fn bind_26(
    f: RvalueRef<Both>,
    args: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
) -> std___cpp2rust_bind_std___cpp2rust_deduced__Both__std___cpp2rust_placeholder_1__ {
    let f = f.as_ptr() as *mut Both;
    let args = args.as_ptr() as *const std___cpp2rust_placeholder_1_;
    return {
        let mut __v: std___cpp2rust_bind_std___cpp2rust_deduced__Both__std___cpp2rust_placeholder_1__  = ZeroInitialization::zero_init();
        std___cpp2rust_bind_std___cpp2rust_deduced__Both__std___cpp2rust_placeholder_1__::constructor_1_1(&raw mut __v, <std___cpp2rust_elements_tag >::default() , RvalueRef::bind(f ), LvalueRef::bind(args )) ;
        __v
    };
}
pub unsafe fn bind_27(
    f: RvalueRef<Both>,
    args: RvalueRef<i32>,
) -> std___cpp2rust_bind_std___cpp2rust_deduced__Both__int_ {
    let f = f.as_ptr() as *mut Both;
    let args = args.as_ptr() as *mut i32;
    return {
        let mut __v: std___cpp2rust_bind_std___cpp2rust_deduced__Both__int_ =
            ZeroInitialization::zero_init();
        std___cpp2rust_bind_std___cpp2rust_deduced__Both__int_::constructor_1_1(
            &raw mut __v,
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind(f),
            RvalueRef::bind(args),
        );
        __v
    };
}
pub unsafe fn bind_28(
    f: RvalueRef<ConstOnly>,
    args: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
) -> std___cpp2rust_bind_std___cpp2rust_deduced__ConstOnly__std___cpp2rust_placeholder_1__ {
    let f = f.as_ptr() as *mut ConstOnly;
    let args = args.as_ptr() as *const std___cpp2rust_placeholder_1_;
    return {
        let mut __v: std___cpp2rust_bind_std___cpp2rust_deduced__ConstOnly__std___cpp2rust_placeholder_1__  = ZeroInitialization::zero_init();
        std___cpp2rust_bind_std___cpp2rust_deduced__ConstOnly__std___cpp2rust_placeholder_1__::constructor_1_1(&raw mut __v, <std___cpp2rust_elements_tag >::default() , RvalueRef::bind(f ), LvalueRef::bind(args )) ;
        __v
    };
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
pub struct MoveOnly {
    pub i: i32,
}
impl MoveOnly {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, r: RvalueRef<MoveOnly>) {
        let r = r.as_ptr() as *mut MoveOnly;
        (&raw mut (*this).i).write(1);
        (*r).i = -1_i32;
    }
    pub unsafe fn operator_call(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut MoveOnly;
        return (*this).i;
    }
}
impl Default for MoveOnly {
    fn default() -> Self {
        unsafe { MoveOnly { i: 0 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct ConstOnly {
    __empty: EmptyObject,
}
impl ConstOnly {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut x: i32) -> i32 {
        let this = this.as_ptr() as *const ConstOnly;
        return (x) + (1);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Both {
    __empty: EmptyObject,
}
impl Both {
    pub unsafe fn operator_call_1(this: LvalueRef<Const<Self>>, mut x: i32) -> i32 {
        let this = this.as_ptr() as *const Both;
        return x;
    }
    pub unsafe fn operator_call_2(this: LvalueRef<Self>, mut x: i32) -> i32 {
        let this = this.as_ptr() as *mut Both;
        return -x;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Assign {
    pub v: i32,
}
impl Assign {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Assign>) {
        let _a0 = _a0.as_ptr() as *mut Assign;
        (&raw mut (*this).v).write((*_a0).v);
    }
}
impl Default for Assign {
    fn default() -> Self {
        unsafe { Assign { v: 3 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Derived {
    pub __base: Assign,
    pub w: i32,
}
impl Derived {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Derived>) {
        let _a0 = _a0.as_ptr() as *mut Derived;
        Assign::constructor_3(&raw mut (*this).__base, RvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).w).write((*_a0).w);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Derived {
    fn default() -> Self {
        unsafe {
            Derived {
                __base: <Assign>::default(),
                w: 4,
            }
        }
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(
        b,
        std___cpp2rust_bind_std___cpp2rust_deduced__MoveOnly_,
        |b| {
            temporary!(__tmp_1: MoveOnly = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_1 = <MoveOnly>::default());
                bind_23(b, RvalueRef::bind(&mut __tmp_1))
            }
        }
    );
    object!(
        c,
        std___cpp2rust_bind_std___cpp2rust_deduced__MoveOnly_::constructor_4(RvalueRef::bind(
            &mut b
        ))
    );
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        std___cpp2rust_bind_std___cpp2rust_deduced__MoveOnly_::operator_call_2(LvalueRef::bind(
            &raw mut b,
        )),
        std___cpp2rust_bind_std___cpp2rust_deduced__MoveOnly_::operator_call_2(LvalueRef::bind(
            &raw mut c,
        )),
    );
    let mut n : std___cpp2rust_bind_std___cpp2rust_deduced__std_multiplies_int___std___cpp2rust_placeholder_1___std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2___ = { temporary!(__tmp_2: std_multiplies_int_ = ZeroInitialization::zero_init());temporary!(__tmp_4: std_minus_int_ = ZeroInitialization::zero_init());temporary!(__tmp_5: i32 = ZeroInitialization::zero_init());temporary!(__tmp_3: std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2__ = ZeroInitialization::zero_init());  { temporary!(__tmp_2 = <std_multiplies_int_ >::default() ); temporary!(__tmp_3 =   { temporary!(__tmp_4 = <std_minus_int_ >::default() ); temporary!(__tmp_5 = 6 ); bind_24 ( RvalueRef ::bind ( & mut __tmp_4 ) , RvalueRef ::bind ( & mut __tmp_5 ) , LvalueRef ::bind ( & (*std::cell::LazyCell::force_mut(&mut *&raw mut _2_19)) ) , ) }   ); bind_25 ( RvalueRef ::bind ( & mut __tmp_2 ) , LvalueRef ::bind ( & (*std::cell::LazyCell::force_mut(&mut *&raw mut _1_18)) ) , RvalueRef ::bind ( & mut __tmp_3 ) , ) }   } ;
    {
        temporary!(__tmp_6: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_7: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_8: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_9: i32 = ZeroInitialization::zero_init());
        libc::printf(
            c"%d %d\n".as_ptr() as *const libc::c_char,
            {
                temporary!(__tmp_6 = 5);
                temporary!(__tmp_7 = 7);
                std___cpp2rust_bind_std___cpp2rust_deduced__std_multiplies_int___std___cpp2rust_placeholder_1___std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2___ :: operator_call_2_int_int ( LvalueRef::bind(&raw mut n ) , RvalueRef ::bind ( & mut __tmp_6 ) , RvalueRef ::bind ( & mut __tmp_7 ) , )
            },
            {
                temporary!(__tmp_8 = 7);
                temporary!(__tmp_9 = 5);
                std___cpp2rust_bind_std___cpp2rust_deduced__std_multiplies_int___std___cpp2rust_placeholder_1___std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2___ :: operator_call_2_int_int ( LvalueRef::bind(&raw mut n ) , RvalueRef ::bind ( & mut __tmp_8 ) , RvalueRef ::bind ( & mut __tmp_9 ) , )
            },
        )
    };
    let cb: std___cpp2rust_bind_std___cpp2rust_deduced__Both__std___cpp2rust_placeholder_1__ = {
        temporary!(__tmp_10: Both = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_10 = <Both>::default());
            bind_26(
                RvalueRef::bind(&mut __tmp_10),
                LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut _1_18))),
            )
        }
    };
    let mut mb: std___cpp2rust_bind_std___cpp2rust_deduced__Both__int_ = {
        temporary!(__tmp_11: Both = ZeroInitialization::zero_init());
        temporary!(__tmp_12: i32 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_11 = <Both>::default());
            temporary!(__tmp_12 = 9);
            bind_27(
                RvalueRef::bind(&mut __tmp_11),
                RvalueRef::bind(&mut __tmp_12),
            )
        }
    };
    {
        temporary!(__tmp_13: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_15: ConstOnly = ZeroInitialization::zero_init());
        temporary!(__tmp_14: std___cpp2rust_bind_std___cpp2rust_deduced__ConstOnly__std___cpp2rust_placeholder_1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_16: i32 = ZeroInitialization::zero_init());
        libc::printf(
            c"%d %d %d\n".as_ptr() as *const libc::c_char,
            {
                temporary!(__tmp_13 = 4);
                std___cpp2rust_bind_std___cpp2rust_deduced__Both__std___cpp2rust_placeholder_1__ :: operator_call_3_int_const_class_std___cpp2rust_bind_struct_std___cpp2rust_deduced__struct_Both__struct_std___cpp2rust_placeholder_1___ ( LvalueRef::bind(&raw const cb ) , RvalueRef ::bind ( & mut __tmp_13 ) , )
            },
            std___cpp2rust_bind_std___cpp2rust_deduced__Both__int_::operator_call_2(
                LvalueRef::bind(&raw mut mb),
            ),
            {
                let __object = &mut (*(temporary!(
                    __tmp_14 = {
                        temporary!(__tmp_15 = <ConstOnly>::default());
                        bind_28(
                            RvalueRef::bind(&mut __tmp_15),
                            LvalueRef::bind(
                                &(*std::cell::LazyCell::force_mut(&mut *&raw mut _1_18)),
                            ),
                        )
                    }
                )));
                temporary!(__tmp_16 = 1);
                std___cpp2rust_bind_std___cpp2rust_deduced__ConstOnly__std___cpp2rust_placeholder_1__ :: operator_call_2_int ( LvalueRef::bind(__object) , RvalueRef ::bind ( & mut __tmp_16 ) , )
            },
        )
    };
    let mut p: *const bool =
        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut value_29)) as *const bool;
    let mut q: *const i32 =
        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut value_30)) as *const i32;
    let r: *const usize =
        &*(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut value_31))).cast::<usize>();
    libc::printf(
        c"%d %d %zu\n".as_ptr() as *const libc::c_char,
        (*p) as i32,
        *q,
        *r,
    );
    let neg: *const i64 = &(*std::cell::LazyCell::force_mut(&mut *&raw mut value_32));
    let mut letter: *const libc::c_char =
        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut value_33))
            as *const libc::c_char;
    let same: *const bool = &(*std::cell::LazyCell::force_mut(&mut *&raw mut value_34));
    temporary!(__tmp_17: f64 = ZeroInitialization::zero_init());
    let eps: *const f64 = temporary!(__tmp_17 = <f64>::MAX);
    let digits: *const i32 = &(*std::cell::LazyCell::force_mut(&mut *&raw mut digits_35));
    libc::printf(
        c"%ld %c %d %d %d\n".as_ptr() as *const libc::c_char,
        *neg,
        (*letter) as i32,
        (*same) as i32,
        ((*eps) > (1_f64)) as i32,
        *digits,
    );
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        ((p) == (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut value_29))
            as *const bool)) as i32,
    );
    let mut ch: libc::c_char = 'c' as libc::c_char;
    let _: (*mut ::libc::c_void, *mut ::libc::c_void) = (
        (&mut ch as *mut libc::c_char) as *mut ::libc::c_void,
        std::ptr::null_mut(),
    );
    let _: (*mut ::libc::c_void, *mut ::libc::c_void) = (
        (&mut ch as *mut libc::c_char) as *mut ::libc::c_void,
        std::ptr::null_mut(),
    );
    let mut a: Assign = <Assign>::default();
    let mut d: Assign = <Assign>::default();
    a.v = 5;
    assign!(d = a);
    let mut e: Derived = <Derived>::default();
    let mut f: Derived = <Derived>::default();
    e.__base.v = 8;
    assign!(f = e);
    object!(g, Derived::constructor_3(RvalueRef::bind(&mut f)));
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        d.v,
        g.__base.v,
        g.w,
    );
    0
}
pub static mut digits_35: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 31 });

pub static mut value_29: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { true });

pub static mut value_30: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 12 });

pub static mut value_31: std::cell::LazyCell<u64> = std::cell::LazyCell::new(|| unsafe { 7_u64 });

pub static mut value_32: std::cell::LazyCell<i64> = std::cell::LazyCell::new(|| unsafe { -3_i64 });

pub static mut value_33: std::cell::LazyCell<libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { 120 as libc::c_char });

pub static mut value_34: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { false });

impl CopyAssignable for std_tuple_int_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_int_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int_::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_int__std___cpp2rust_placeholder_2__ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__std___cpp2rust_placeholder_2__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_int__std___cpp2rust_placeholder_2__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__std___cpp2rust_placeholder_2__::move_assign is never defined")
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
impl CopyAssignable for std_tuple_std___cpp2rust_placeholder_1___std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2___ { unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("std_tuple_std___cpp2rust_placeholder_1___std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2___::copy_assign is never defined") } }
impl MoveAssignable for std_tuple_std___cpp2rust_placeholder_1___std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2___ { unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_tuple_std___cpp2rust_placeholder_1___std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2___::move_assign is never defined") } }
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const _1_18);
    std::cell::LazyCell::force(&*&raw const _2_19);
}
