extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn __invoke_0(f: LvalueRef<MoveOnly>) -> i32 {
    let f = f.as_pointer();
    {
        return { MoveOnly::operator_call(LvalueRef::bind((f).clone())) };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_1(
    f: LvalueRef<std_multiplies_int_>,
    args_1: RvalueRef<i32>,
    args_2: RvalueRef<i32>,
) -> i32 {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return {
            std_multiplies_int_::operator_call(
                LvalueRef::bind((f).clone()),
                LvalueRef::bind((args_1).clone()),
                LvalueRef::bind((args_2).clone()),
            )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_2(
    f: LvalueRef<std_minus_int_>,
    args_1: LvalueRef<i32>,
    args_2: RvalueRef<i32>,
) -> i32 {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return {
            std_minus_int_::operator_call(
                LvalueRef::bind((f).clone()),
                LvalueRef::bind((args_1).clone()),
                LvalueRef::bind((args_2).clone()),
            )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_3(f: LvalueRef<Const<Both>>, args: RvalueRef<i32>) -> i32 {
    let f = f.const_cast();
    let args = args.as_pointer();
    {
        return { Both::operator_call_1(LvalueRef::bind((f).clone()), args.read()) };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_4(f: LvalueRef<Both>, args: LvalueRef<i32>) -> i32 {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        return { Both::operator_call_2(LvalueRef::bind((f).clone()), args.read()) };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_5(f: LvalueRef<ConstOnly>, args: RvalueRef<i32>) -> i32 {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        return { ConstOnly::operator_call(LvalueRef::bind((f).clone()), args.read()) };
    }
    panic!("ub: non-void function does not return a value")
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_minus_int_ {}
impl std_minus_int_ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> i32 {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return { a.read() } - { b.read() };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_multiplies_int_ {}
impl std_multiplies_int_ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> i32 {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return { a.read() } * { b.read() };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_allocator_arg_t {}
impl std___cpp2rust_tuple_elements_0__int__std___cpp2rust_placeholder_2__ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
        rest: LvalueRef<Const<std___cpp2rust_placeholder_2_>>,
    ) {
        let first = first.as_pointer();
        let rest = rest.const_cast();
        std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_2__::constructor_2_1(
            field_ptr!(this, __base),
            tag,
            LvalueRef::bind((rest).clone()),
        );
        field!(this, element).write(first.read());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std___cpp2rust_tuple_elements_0__int__std___cpp2rust_placeholder_2__ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_2__,
    #[offset(0)]
    pub element: i32,
}
impl std___cpp2rust_tuple_elements_0__int__std___cpp2rust_placeholder_2__ {}
impl std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_2__ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        first: LvalueRef<Const<std___cpp2rust_placeholder_2_>>,
    ) {
        let first = first.const_cast();
        field!(this, __base).write(<std___cpp2rust_tuple_elements_2_>::default());
        field!(this, element).write(*first.upgrade().deref());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_2__ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_2_,
    #[offset(0)]
    #[byte_size(1)]
    pub element: std___cpp2rust_placeholder_2_,
}
impl std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_2__ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std___cpp2rust_tuple_elements_2_ {}
impl std___cpp2rust_tuple_elements_2_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tuple_elements_2_ {
    fn default() -> Self {
        { std___cpp2rust_tuple_elements_2_ {} }
    }
}
impl std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1___std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2___ { pub  fn constructor_2_1(this: Ptr<Self>, mut tag: std___cpp2rust_elements_tag , first: LvalueRef<Const<std___cpp2rust_placeholder_1_ >>, rest: RvalueRef<std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2__ >, ) { let first = first.const_cast(); let rest = rest.as_pointer(); std___cpp2rust_tuple_elements_1__std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2___::constructor_2_1(field_ptr!(this, __base), tag , RvalueRef::bind((rest ).clone() )) ;
field!(this, element).write( *first.upgrade().deref()  ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, CopyAssignable, MoveAssignable,
)]
#[byte_size(8)]
pub struct std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1___std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2___ { #[offset(0)] #[byte_size(8)] pub __base : std___cpp2rust_tuple_elements_1__std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2___ , #[offset(0)] #[byte_size(1)] pub element : std___cpp2rust_placeholder_1_ , }
impl std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1___std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2___ { }
impl std___cpp2rust_tuple_elements_1__std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2___ { pub  fn constructor_2_1(this: Ptr<Self>, mut _a0: std___cpp2rust_elements_tag , first: RvalueRef<std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2__ >, ) { let first = first.as_pointer(); field!(this, __base).write(<std___cpp2rust_tuple_elements_2_ >::default() ); field!(this, element).write(( *first.upgrade().deref()  ).clone() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, CopyAssignable, MoveAssignable,
)]
#[byte_size(8)]
pub struct std___cpp2rust_tuple_elements_1__std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2___ { #[offset(0)] #[byte_size(1)] pub __base : std___cpp2rust_tuple_elements_2_ , #[offset(0)] #[byte_size(8)] pub element : std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2__ , }
impl std___cpp2rust_tuple_elements_1__std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2___ { }
impl std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1__ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        first: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
    ) {
        let first = first.const_cast();
        field!(this, __base).write(<std___cpp2rust_tuple_elements_1_>::default());
        field!(this, element).write(*first.upgrade().deref());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1__ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_1_,
    #[offset(0)]
    #[byte_size(1)]
    pub element: std___cpp2rust_placeholder_1_,
}
impl std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1__ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std___cpp2rust_tuple_elements_1_ {}
impl std___cpp2rust_tuple_elements_1_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tuple_elements_1_ {
    fn default() -> Self {
        { std___cpp2rust_tuple_elements_1_ {} }
    }
}
impl std___cpp2rust_tuple_elements_0__int_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
    ) {
        let first = first.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tuple_elements_1_>::default());
        field!(this, element).write(first.read());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std___cpp2rust_tuple_elements_0__int_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_1_,
    #[offset(0)]
    pub element: i32,
}
impl std___cpp2rust_tuple_elements_0__int_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_elements_tag {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_indices__ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_indices_0__1_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_indices_0_ {}
pub fn __cpp2rust_element_6(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1___std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2___ >,
) -> LvalueRef<std___cpp2rust_placeholder_1_> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_7(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2___ >,
) -> LvalueRef<
    std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2__,
> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_8(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int__std___cpp2rust_placeholder_2__>,
) -> LvalueRef<i32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_9(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_2__>,
) -> LvalueRef<std___cpp2rust_placeholder_2_> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_10(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1__>,
) -> LvalueRef<std___cpp2rust_placeholder_1_> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_11(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int_>,
) -> LvalueRef<i32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_convert_tag {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_tuple__ {}
impl std_tuple__ {
    pub fn swap(this: LvalueRef<Self>, _a0: LvalueRef<std_tuple__>) {
        let this = this.as_pointer();
        let _a0 = _a0.as_pointer();
    }
}
impl std_tuple_int__std___cpp2rust_placeholder_2__ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        values_0: RvalueRef<i32>,
        values_1: LvalueRef<Const<std___cpp2rust_placeholder_2_>>,
    ) {
        let values_0 = values_0.as_pointer();
        let values_1 = values_1.const_cast();
        std___cpp2rust_tuple_elements_0__int__std___cpp2rust_placeholder_2__::constructor_2_1(
            field_ptr!(this, __elements),
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind((values_0).clone()),
            LvalueRef::bind((values_1).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_tuple_int__std___cpp2rust_placeholder_2___unusable {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, TriviallyDestructible)]
#[byte_size(4)]
pub struct std_tuple_int__std___cpp2rust_placeholder_2__ {
    #[offset(0)]
    #[byte_size(4)]
    pub __elements: std___cpp2rust_tuple_elements_0__int__std___cpp2rust_placeholder_2__,
}
impl std_tuple_int_ {
    pub fn constructor_3_1(this: Ptr<Self>, values: RvalueRef<i32>) {
        let values = values.as_pointer();
        std___cpp2rust_tuple_elements_0__int_::constructor_2_1(
            field_ptr!(this, __elements),
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind((values).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_tuple_int__unusable {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, TriviallyDestructible)]
#[byte_size(4)]
pub struct std_tuple_int_ {
    #[offset(0)]
    #[byte_size(4)]
    pub __elements: std___cpp2rust_tuple_elements_0__int_,
}
impl std_tuple_std___cpp2rust_placeholder_1___std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2___ { pub  fn constructor_3_1(this: Ptr<Self>, values_0: LvalueRef<Const<std___cpp2rust_placeholder_1_ >>, values_1: RvalueRef<std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2__ >, ) { let values_0 = values_0.const_cast(); let values_1 = values_1.as_pointer(); std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1___std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2___::constructor_2_1(field_ptr!(this, __elements), <std___cpp2rust_elements_tag >::default() , LvalueRef::bind((values_0 ).clone() ), RvalueRef::bind((values_1 ).clone() )) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_tuple_std___cpp2rust_placeholder_1___std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2____unusable
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct std_tuple_std___cpp2rust_placeholder_1___std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2___ { #[offset(0)] #[byte_size(8)] pub __elements : std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1___std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2___ , }
impl std_tuple_std___cpp2rust_placeholder_1__ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        values: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
    ) {
        let values = values.const_cast();
        std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1__::constructor_2_1(
            field_ptr!(this, __elements),
            <std___cpp2rust_elements_tag>::default(),
            LvalueRef::bind((values).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_tuple_std___cpp2rust_placeholder_1___unusable {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, TriviallyDestructible)]
#[byte_size(1)]
pub struct std_tuple_std___cpp2rust_placeholder_1__ {
    #[offset(0)]
    #[byte_size(1)]
    pub __elements: std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1__,
}
pub fn get_12(
    t: LvalueRef<std_tuple_std___cpp2rust_placeholder_1___std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2___ >,
) -> LvalueRef<std___cpp2rust_placeholder_1_> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_6(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn get_13(
    t: LvalueRef<std_tuple_std___cpp2rust_placeholder_1___std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2___ >,
) -> LvalueRef<
    std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2__,
> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_7(LvalueRef::bind(field_ptr!(
                field_ptr!(t, __elements),
                __base
            )))
        })
        .as_pointer(),
    );
}
pub fn get_14(t: LvalueRef<std_tuple_int__std___cpp2rust_placeholder_2__>) -> LvalueRef<i32> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_8(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn get_15(
    t: LvalueRef<std_tuple_int__std___cpp2rust_placeholder_2__>,
) -> LvalueRef<std___cpp2rust_placeholder_2_> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_9(LvalueRef::bind(field_ptr!(
                field_ptr!(t, __elements),
                __base
            )))
        })
        .as_pointer(),
    );
}
pub fn get_16(
    t: LvalueRef<std_tuple_std___cpp2rust_placeholder_1__>,
) -> LvalueRef<std___cpp2rust_placeholder_1_> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_10(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn get_17(t: LvalueRef<std_tuple_int_>) -> LvalueRef<i32> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_11(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_placeholder_1_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_placeholder_2_ {}
thread_local!(
    pub static _1_18: Value<std___cpp2rust_placeholder_1_> =
        Rc::new(RefCell::new(<std___cpp2rust_placeholder_1_>::default()));
);
thread_local!(
    pub static _2_19: Value<std___cpp2rust_placeholder_2_> =
        Rc::new(RefCell::new(<std___cpp2rust_placeholder_2_>::default()));
);
impl std___cpp2rust_bind_std___cpp2rust_deduced__MoveOnly_ {
    pub fn constructor_1_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        f: RvalueRef<MoveOnly>,
    ) {
        let f = f.as_pointer();
        field!(this, __base)
            .write(<std___cpp2rust_bind_result_std___cpp2rust_deduced__MoveOnly__void_>::default());
        MoveOnly::constructor_2(field_ptr!(this, f_), RvalueRef::bind((f).clone()));
        field!(this, bound_).write(<std_tuple__>::default());
    }
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct std___cpp2rust_bind_std___cpp2rust_deduced__MoveOnly_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_bind_result_std___cpp2rust_deduced__MoveOnly__void_,
    #[offset(0)]
    #[byte_size(4)]
    f_: MoveOnly,
    #[offset(4)]
    #[byte_size(1)]
    bound_: std_tuple__,
}
impl std___cpp2rust_bind_std___cpp2rust_deduced__MoveOnly_ {
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_bind_std___cpp2rust_deduced__MoveOnly_>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write({ (*_a0.upgrade().deref()).__base });
        MoveOnly::constructor_2(field_ptr!(this, f_), RvalueRef::bind(field_ptr!(_a0, f_)));
        field!(this, bound_).write({ (*_a0.upgrade().deref()).bound_ });
    }
    pub fn operator_call_2(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return {
            std___cpp2rust_bind_std___cpp2rust_deduced__MoveOnly_::__call_6_class_std___cpp2rust_bind_struct_std___cpp2rust_deduced__struct_MoveOnly_ ( LvalueRef ::bind ( (this ).clone() ) , <std___cpp2rust_indices__ >::default() , )
        };
    }
    fn __call_6_class_std___cpp2rust_bind_struct_std___cpp2rust_deduced__struct_MoveOnly_(
        self_: LvalueRef<std___cpp2rust_bind_std___cpp2rust_deduced__MoveOnly_>,
        mut _a1: std___cpp2rust_indices__,
    ) -> i32 {
        let self_ = self_.as_pointer();
        let bound: Ptr<std_tuple__> = field_ptr!(self_, bound_);
        {
            return { __invoke_0(LvalueRef::bind(field_ptr!(self_, f_))) };
        }
        panic!("ub: non-void function does not return a value")
    }
}
impl
    std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2__
{
    pub fn constructor_1_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        f: RvalueRef<std_minus_int_>,
        bound_2: RvalueRef<i32>,
        bound_3: LvalueRef<Const<std___cpp2rust_placeholder_2_>>,
    ) {
        let f = f.as_pointer();
        let bound_2 = bound_2.as_pointer();
        let bound_3 = bound_3.const_cast();
        field!(this, __base).write(
            <std___cpp2rust_bind_result_std___cpp2rust_deduced__std_minus_int___void_>::default(),
        );
        field!(this, f_).write(*f.upgrade().deref());
        std_tuple_int__std___cpp2rust_placeholder_2__::constructor_3_1(
            field_ptr!(this, bound_),
            RvalueRef::bind((bound_2).clone()),
            LvalueRef::bind((bound_3).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, CopyAssignable, MoveAssignable,
)]
#[byte_size(8)]
pub struct std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2__
{
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_bind_result_std___cpp2rust_deduced__std_minus_int___void_,
    #[offset(0)]
    #[byte_size(1)]
    f_: std_minus_int_,
    #[offset(4)]
    #[byte_size(4)]
    bound_: std_tuple_int__std___cpp2rust_placeholder_2__,
}
impl
    std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2__
{
    pub fn operator_call_2_int_int(
        this: LvalueRef<Self>,
        args_0: RvalueRef<i32>,
        args_1: RvalueRef<i32>,
    ) -> i32 {
        let this = this.as_pointer();
        let args_0 = args_0.as_pointer();
        let args_1 = args_1.as_pointer();
        return {
            std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2__::__call_6_class_std___cpp2rust_bind_struct_std___cpp2rust_deduced__struct_std_minus_int___int__struct_std___cpp2rust_placeholder_2____0_1_int_int ( LvalueRef ::bind ( (this ).clone() ) , <std___cpp2rust_indices_0__1_ >::default() , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , )
        };
    }
    fn __call_6_class_std___cpp2rust_bind_struct_std___cpp2rust_deduced__struct_std_minus_int___int__struct_std___cpp2rust_placeholder_2____0_1_int_int(
        self_: LvalueRef<std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2__ >,
        mut _a1: std___cpp2rust_indices_0__1_,
        args_2: RvalueRef<i32>,
        args_3: RvalueRef<i32>,
    ) -> i32 {
        let self_ = self_.as_pointer();
        let args_2 = args_2.as_pointer();
        let args_3 = args_3.as_pointer();
        let bound: Ptr<std_tuple_int__std___cpp2rust_placeholder_2__> = field_ptr!(self_, bound_);
        {
            return {
                __invoke_2 ( LvalueRef ::bind ( field_ptr!(self_ , f_) ) , LvalueRef ::bind ( (  { std___cpp2rust_bound_int__void_::get_1_int_int_int ( LvalueRef ::bind ( (  { get_14 ( LvalueRef ::bind ( (bound ).clone() ) , ) }   ).as_pointer() ) , RvalueRef ::bind ( (args_2 ).clone() ) , RvalueRef ::bind ( (args_3 ).clone() ) , ) }   ).as_pointer() ) , RvalueRef ::bind ( (  { std___cpp2rust_bound_std___cpp2rust_placeholder_2___void_::get_1_struct_std___cpp2rust_placeholder_2__int_int ( LvalueRef ::bind ( (  { get_15 ( LvalueRef ::bind ( (bound ).clone() ) , ) }   ).as_pointer() ) , RvalueRef ::bind ( (args_2 ).clone() ) , RvalueRef ::bind ( (args_3 ).clone() ) , ) }   ).as_pointer() ) , )
            };
        }
        panic!("ub: non-void function does not return a value")
    }
}
impl std___cpp2rust_bind_std___cpp2rust_deduced__std_multiplies_int___std___cpp2rust_placeholder_1___std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2___ { pub  fn constructor_1_1(this: Ptr<Self>, mut _a0: std___cpp2rust_elements_tag , f: RvalueRef<std_multiplies_int_ >, bound_2: LvalueRef<Const<std___cpp2rust_placeholder_1_ >>, bound_3: RvalueRef<std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2__ >, ) { let f = f.as_pointer(); let bound_2 = bound_2.const_cast(); let bound_3 = bound_3.as_pointer(); field!(this, __base).write(<std___cpp2rust_bind_result_std___cpp2rust_deduced__std_multiplies_int___void_ >::default() ); field!(this, f_).write( *f.upgrade().deref()  ); std_tuple_std___cpp2rust_placeholder_1___std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2___::constructor_3_1(field_ptr!(this, bound_), LvalueRef::bind((bound_2 ).clone() ), RvalueRef::bind((bound_3 ).clone() )) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, CopyAssignable, MoveAssignable,
)]
#[byte_size(12)]
pub struct std___cpp2rust_bind_std___cpp2rust_deduced__std_multiplies_int___std___cpp2rust_placeholder_1___std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2___ { #[offset(0)] #[byte_size(1)] pub __base : std___cpp2rust_bind_result_std___cpp2rust_deduced__std_multiplies_int___void_ , #[offset(0)] #[byte_size(1)] f_ : std_multiplies_int_ , #[offset(4)] #[byte_size(8)] bound_ : std_tuple_std___cpp2rust_placeholder_1___std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2___ , }
impl std___cpp2rust_bind_std___cpp2rust_deduced__std_multiplies_int___std___cpp2rust_placeholder_1___std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2___ { pub fn operator_call_2_int_int ( this: LvalueRef<Self> , args_0: RvalueRef<i32 >, args_1: RvalueRef<i32 >, ) -> i32 { let this = this.as_pointer(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); return   { std___cpp2rust_bind_std___cpp2rust_deduced__std_multiplies_int___std___cpp2rust_placeholder_1___std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2___::__call_6_class_std___cpp2rust_bind_struct_std___cpp2rust_deduced__struct_std_multiplies_int___struct_std___cpp2rust_placeholder_1___class_std___cpp2rust_bind_struct_std___cpp2rust_deduced__struct_std_minus_int___int__struct_std___cpp2rust_placeholder_2______0_1_int_int ( LvalueRef ::bind ( (this ).clone() ) , <std___cpp2rust_indices_0__1_ >::default() , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , ) }   ;
} fn __call_6_class_std___cpp2rust_bind_struct_std___cpp2rust_deduced__struct_std_multiplies_int___struct_std___cpp2rust_placeholder_1___class_std___cpp2rust_bind_struct_std___cpp2rust_deduced__struct_std_minus_int___int__struct_std___cpp2rust_placeholder_2______0_1_int_int ( self_: LvalueRef<std___cpp2rust_bind_std___cpp2rust_deduced__std_multiplies_int___std___cpp2rust_placeholder_1___std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2___ >, mut _a1 : std___cpp2rust_indices_0__1_ , args_2: RvalueRef<i32 >, args_3: RvalueRef<i32 >, ) -> i32 { let self_ = self_.as_pointer(); let args_2 = args_2.as_pointer(); let args_3 = args_3.as_pointer(); let bound : Ptr< std_tuple_std___cpp2rust_placeholder_1___std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2___ > = field_ptr!(self_ , bound_) ;
;
;
{ return { temporary!(__tmp_0: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { let _args_1: Ptr< i32 >  = (  { std___cpp2rust_bound_std___cpp2rust_placeholder_1___void_::get_1_struct_std___cpp2rust_placeholder_1__int_int ( LvalueRef ::bind ( (  { get_12 ( LvalueRef ::bind ( (bound ).clone() ) , ) }   ).as_pointer() ) , RvalueRef ::bind ( (args_2 ).clone() ) , RvalueRef ::bind ( (args_3 ).clone() ) , ) }   ).as_pointer() ; temporary!(__tmp_0 = Rc::new(RefCell::new(  { std___cpp2rust_bound_std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2____void_::get_1_class_std___cpp2rust_bind_struct_std___cpp2rust_deduced__struct_std_minus_int___int__struct_std___cpp2rust_placeholder_2____int_int ( LvalueRef ::bind ( (  { get_13 ( LvalueRef ::bind ( (bound ).clone() ) , ) }   ).as_pointer() ) , RvalueRef ::bind ( (args_2 ).clone() ) , RvalueRef ::bind ( (args_3 ).clone() ) , ) }   ))); __invoke_1 ( LvalueRef ::bind ( field_ptr!(self_ , f_) ) , RvalueRef ::bind ( _args_1 ) , RvalueRef ::bind ( __tmp_0.as_pointer() ) , ) }   } ;
} panic!("ub: non-void function does not return a value") } }
impl std___cpp2rust_bind_std___cpp2rust_deduced__Both__std___cpp2rust_placeholder_1__ {
    pub fn constructor_1_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        f: RvalueRef<Both>,
        bound: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
    ) {
        let f = f.as_pointer();
        let bound = bound.const_cast();
        field!(this, __base)
            .write(<std___cpp2rust_bind_result_std___cpp2rust_deduced__Both__void_>::default());
        field!(this, f_).write(*f.upgrade().deref());
        std_tuple_std___cpp2rust_placeholder_1__::constructor_2_1(
            field_ptr!(this, bound_),
            LvalueRef::bind((bound).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, CopyAssignable, MoveAssignable,
)]
#[byte_size(2)]
pub struct std___cpp2rust_bind_std___cpp2rust_deduced__Both__std___cpp2rust_placeholder_1__ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_bind_result_std___cpp2rust_deduced__Both__void_,
    #[offset(0)]
    #[byte_size(1)]
    f_: Both,
    #[offset(1)]
    #[byte_size(1)]
    bound_: std_tuple_std___cpp2rust_placeholder_1__,
}
impl std___cpp2rust_bind_std___cpp2rust_deduced__Both__std___cpp2rust_placeholder_1__ {
    pub fn operator_call_3_int_const_class_std___cpp2rust_bind_struct_std___cpp2rust_deduced__struct_Both__struct_std___cpp2rust_placeholder_1___(
        this: LvalueRef<Const<Self>>,
        args: RvalueRef<i32>,
    ) -> i32 {
        let this = this.const_cast();
        let args = args.as_pointer();
        return {
            std___cpp2rust_bind_std___cpp2rust_deduced__Both__std___cpp2rust_placeholder_1__::__call_6_const_class_std___cpp2rust_bind_struct_std___cpp2rust_deduced__struct_Both__struct_std___cpp2rust_placeholder_1____0_int ( LvalueRef ::bind ( (this ).clone() ) , <std___cpp2rust_indices_0_ >::default() , RvalueRef ::bind ( (args ).clone() ) , )
        };
    }
    fn __call_6_const_class_std___cpp2rust_bind_struct_std___cpp2rust_deduced__struct_Both__struct_std___cpp2rust_placeholder_1____0_int(
        self_: LvalueRef<
            Const<std___cpp2rust_bind_std___cpp2rust_deduced__Both__std___cpp2rust_placeholder_1__>,
        >,
        mut _a1: std___cpp2rust_indices_0_,
        args: RvalueRef<i32>,
    ) -> i32 {
        let self_ = self_.const_cast();
        let args = args.as_pointer();
        let bound: Ptr<std_tuple_std___cpp2rust_placeholder_1__> = field_ptr!(self_, bound_);
        {
            return {
                __invoke_3 ( LvalueRef ::bind ( field_ptr!(self_ , f_) ) , RvalueRef ::bind ( (  { std___cpp2rust_bound_std___cpp2rust_placeholder_1___void_::get_1_const_struct_std___cpp2rust_placeholder_1__int ( LvalueRef ::bind ( (  { get_16 ( LvalueRef ::bind ( (bound ).clone() ) , ) }   ).as_pointer() ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ).as_pointer() ) , )
            };
        }
        panic!("ub: non-void function does not return a value")
    }
}
impl std___cpp2rust_bind_std___cpp2rust_deduced__Both__int_ {
    pub fn constructor_1_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        f: RvalueRef<Both>,
        bound: RvalueRef<i32>,
    ) {
        let f = f.as_pointer();
        let bound = bound.as_pointer();
        field!(this, __base)
            .write(<std___cpp2rust_bind_result_std___cpp2rust_deduced__Both__void_>::default());
        field!(this, f_).write(*f.upgrade().deref());
        std_tuple_int_::constructor_3_1(field_ptr!(this, bound_), RvalueRef::bind((bound).clone()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, CopyAssignable, MoveAssignable,
)]
#[byte_size(8)]
pub struct std___cpp2rust_bind_std___cpp2rust_deduced__Both__int_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_bind_result_std___cpp2rust_deduced__Both__void_,
    #[offset(0)]
    #[byte_size(1)]
    f_: Both,
    #[offset(4)]
    #[byte_size(4)]
    bound_: std_tuple_int_,
}
impl std___cpp2rust_bind_std___cpp2rust_deduced__Both__int_ {
    pub fn operator_call_2(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return {
            std___cpp2rust_bind_std___cpp2rust_deduced__Both__int_::__call_6_class_std___cpp2rust_bind_struct_std___cpp2rust_deduced__struct_Both__int__0 ( LvalueRef ::bind ( (this ).clone() ) , <std___cpp2rust_indices_0_ >::default() , )
        };
    }
    fn __call_6_class_std___cpp2rust_bind_struct_std___cpp2rust_deduced__struct_Both__int__0(
        self_: LvalueRef<std___cpp2rust_bind_std___cpp2rust_deduced__Both__int_>,
        mut _a1: std___cpp2rust_indices_0_,
    ) -> i32 {
        let self_ = self_.as_pointer();
        let bound: Ptr<std_tuple_int_> = field_ptr!(self_, bound_);
        {
            return {
                __invoke_4(
                    LvalueRef::bind(field_ptr!(self_, f_)),
                    LvalueRef::bind(
                        ({
                            std___cpp2rust_bound_int__void_::get_1_int(LvalueRef::bind(
                                ({ get_17(LvalueRef::bind((bound).clone())) }).as_pointer(),
                            ))
                        })
                        .as_pointer(),
                    ),
                )
            };
        }
        panic!("ub: non-void function does not return a value")
    }
}
impl std___cpp2rust_bind_std___cpp2rust_deduced__ConstOnly__std___cpp2rust_placeholder_1__ {
    pub fn constructor_1_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        f: RvalueRef<ConstOnly>,
        bound: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
    ) {
        let f = f.as_pointer();
        let bound = bound.const_cast();
        field!(this, __base).write(
            <std___cpp2rust_bind_result_std___cpp2rust_deduced__ConstOnly__void_>::default(),
        );
        field!(this, f_).write(*f.upgrade().deref());
        std_tuple_std___cpp2rust_placeholder_1__::constructor_2_1(
            field_ptr!(this, bound_),
            LvalueRef::bind((bound).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, CopyAssignable, MoveAssignable,
)]
#[byte_size(2)]
pub struct std___cpp2rust_bind_std___cpp2rust_deduced__ConstOnly__std___cpp2rust_placeholder_1__ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_bind_result_std___cpp2rust_deduced__ConstOnly__void_,
    #[offset(0)]
    #[byte_size(1)]
    f_: ConstOnly,
    #[offset(1)]
    #[byte_size(1)]
    bound_: std_tuple_std___cpp2rust_placeholder_1__,
}
impl std___cpp2rust_bind_std___cpp2rust_deduced__ConstOnly__std___cpp2rust_placeholder_1__ {
    pub fn operator_call_2_int(this: LvalueRef<Self>, args: RvalueRef<i32>) -> i32 {
        let this = this.as_pointer();
        let args = args.as_pointer();
        return {
            std___cpp2rust_bind_std___cpp2rust_deduced__ConstOnly__std___cpp2rust_placeholder_1__::__call_6_class_std___cpp2rust_bind_struct_std___cpp2rust_deduced__struct_ConstOnly__struct_std___cpp2rust_placeholder_1____0_int ( LvalueRef ::bind ( (this ).clone() ) , <std___cpp2rust_indices_0_ >::default() , RvalueRef ::bind ( (args ).clone() ) , )
        };
    }
    fn __call_6_class_std___cpp2rust_bind_struct_std___cpp2rust_deduced__struct_ConstOnly__struct_std___cpp2rust_placeholder_1____0_int(
        self_: LvalueRef<
            std___cpp2rust_bind_std___cpp2rust_deduced__ConstOnly__std___cpp2rust_placeholder_1__,
        >,
        mut _a1: std___cpp2rust_indices_0_,
        args: RvalueRef<i32>,
    ) -> i32 {
        let self_ = self_.as_pointer();
        let args = args.as_pointer();
        let bound: Ptr<std_tuple_std___cpp2rust_placeholder_1__> = field_ptr!(self_, bound_);
        {
            return {
                __invoke_5 ( LvalueRef ::bind ( field_ptr!(self_ , f_) ) , RvalueRef ::bind ( (  { std___cpp2rust_bound_std___cpp2rust_placeholder_1___void_::get_1_struct_std___cpp2rust_placeholder_1__int ( LvalueRef ::bind ( (  { get_16 ( LvalueRef ::bind ( (bound ).clone() ) , ) }   ).as_pointer() ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ).as_pointer() ) , )
            };
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub fn __cpp2rust_nth_argument_20(arg: RvalueRef<i32>, args: RvalueRef<i32>) -> RvalueRef<i32> {
    let arg = arg.as_pointer();
    let args = args.as_pointer();
    {
        return RvalueRef::bind((arg).clone());
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_nth_argument_21(arg: RvalueRef<i32>, args: RvalueRef<i32>) -> RvalueRef<i32> {
    let arg = arg.as_pointer();
    let args = args.as_pointer();
    {
        return RvalueRef::bind(
            ({ __cpp2rust_nth_argument_22(RvalueRef::bind((args).clone())) }).as_pointer(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_nth_argument_22(arg: RvalueRef<i32>) -> RvalueRef<i32> {
    let arg = arg.as_pointer();
    {
        return RvalueRef::bind((arg).clone());
    }
    panic!("ub: non-void function does not return a value")
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_int__result_int__int__int_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_int__result_const_int__int__int_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_int__result_volatile_int__int__int_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_int__result_const_volatile_int__int__int_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_int__result_int_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_int__result_const_int_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_int__result_volatile_int_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_int__result_const_volatile_int_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_int__void_ {}
impl std___cpp2rust_bound_int__void_ {
    pub fn get_1_int_int_int(
        bound: LvalueRef<i32>,
        _a1: RvalueRef<i32>,
        _a2: RvalueRef<i32>,
    ) -> LvalueRef<i32> {
        let bound = bound.as_pointer();
        let _a1 = _a1.as_pointer();
        let _a2 = _a2.as_pointer();
        return LvalueRef::bind((bound).clone());
    }
    pub fn get_1_int(bound: LvalueRef<i32>) -> LvalueRef<i32> {
        let bound = bound.as_pointer();
        return LvalueRef::bind((bound).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_2___result_std___cpp2rust_placeholder_2___int__int_
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_2___result_const_std___cpp2rust_placeholder_2___int__int_
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_2___result_volatile_std___cpp2rust_placeholder_2___int__int_
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_2___result_const_volatile_std___cpp2rust_placeholder_2___int__int_
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_2___void_ {}
impl std___cpp2rust_bound_std___cpp2rust_placeholder_2___void_ {
    pub fn get_1_struct_std___cpp2rust_placeholder_2__int_int(
        _a0: LvalueRef<std___cpp2rust_placeholder_2_>,
        args_1: RvalueRef<i32>,
        args_2: RvalueRef<i32>,
    ) -> RvalueRef<i32> {
        let _a0 = _a0.as_pointer();
        let args_1 = args_1.as_pointer();
        let args_2 = args_2.as_pointer();
        return RvalueRef::bind(
            ({
                __cpp2rust_nth_argument_21(
                    RvalueRef::bind((args_1).clone()),
                    RvalueRef::bind((args_2).clone()),
                )
            })
            .as_pointer(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_1___result_std___cpp2rust_placeholder_1___int__int_
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_1___result_const_std___cpp2rust_placeholder_1___int__int_
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_1___result_volatile_std___cpp2rust_placeholder_1___int__int_
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_1___result_const_volatile_std___cpp2rust_placeholder_1___int__int_
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_1___result_const_std___cpp2rust_placeholder_1___int_
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_1___result_const_volatile_std___cpp2rust_placeholder_1___int_
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_1___result_std___cpp2rust_placeholder_1___int_
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_1___result_volatile_std___cpp2rust_placeholder_1___int_
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_1___void_ {}
impl std___cpp2rust_bound_std___cpp2rust_placeholder_1___void_ {
    pub fn get_1_struct_std___cpp2rust_placeholder_1__int_int(
        _a0: LvalueRef<std___cpp2rust_placeholder_1_>,
        args_1: RvalueRef<i32>,
        args_2: RvalueRef<i32>,
    ) -> RvalueRef<i32> {
        let _a0 = _a0.as_pointer();
        let args_1 = args_1.as_pointer();
        let args_2 = args_2.as_pointer();
        return RvalueRef::bind(
            ({
                __cpp2rust_nth_argument_20(
                    RvalueRef::bind((args_1).clone()),
                    RvalueRef::bind((args_2).clone()),
                )
            })
            .as_pointer(),
        );
    }
    pub fn get_1_const_struct_std___cpp2rust_placeholder_1__int(
        _a0: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
        args: RvalueRef<i32>,
    ) -> RvalueRef<i32> {
        let _a0 = _a0.const_cast();
        let args = args.as_pointer();
        return RvalueRef::bind(
            ({ __cpp2rust_nth_argument_22(RvalueRef::bind((args).clone())) }).as_pointer(),
        );
    }
    pub fn get_1_struct_std___cpp2rust_placeholder_1__int(
        _a0: LvalueRef<std___cpp2rust_placeholder_1_>,
        args: RvalueRef<i32>,
    ) -> RvalueRef<i32> {
        let _a0 = _a0.as_pointer();
        let args = args.as_pointer();
        return RvalueRef::bind(
            ({ __cpp2rust_nth_argument_22(RvalueRef::bind((args).clone())) }).as_pointer(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2____result_std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2____int__int_
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2____result_const_std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2____int__int_
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2____result_volatile_std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2____int__int_
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2____result_const_volatile_std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2____int__int_
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2____void_
{}
impl std___cpp2rust_bound_std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2____void_ { pub fn get_1_class_std___cpp2rust_bind_struct_std___cpp2rust_deduced__struct_std_minus_int___int__struct_std___cpp2rust_placeholder_2____int_int ( bound: LvalueRef<std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2__ >, args_1: RvalueRef<i32 >, args_2: RvalueRef<i32 >, ) -> i32 { let bound = bound.as_pointer(); let args_1 = args_1.as_pointer(); let args_2 = args_2.as_pointer(); return   { std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2__ :: operator_call_2_int_int ( LvalueRef::bind((bound ).clone()) , RvalueRef ::bind ( (args_1 ).clone() ) , RvalueRef ::bind ( (args_2 ).clone() ) , ) }   ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_deduced {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bind_result_std___cpp2rust_deduced__MoveOnly__void_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bind_result_std___cpp2rust_deduced__std_minus_int___void_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bind_result_std___cpp2rust_deduced__std_multiplies_int___void_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bind_result_std___cpp2rust_deduced__Both__void_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bind_result_std___cpp2rust_deduced__ConstOnly__void_ {}
impl std___cpp2rust_bind_std___cpp2rust_deduced__MoveOnly_ {}
impl
    std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2__
{
}
impl std___cpp2rust_bind_std___cpp2rust_deduced__std_multiplies_int___std___cpp2rust_placeholder_1___std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2___ { }
impl std___cpp2rust_bind_std___cpp2rust_deduced__Both__std___cpp2rust_placeholder_1__ {}
impl std___cpp2rust_bind_std___cpp2rust_deduced__Both__int_ {}
impl std___cpp2rust_bind_std___cpp2rust_deduced__ConstOnly__std___cpp2rust_placeholder_1__ {}
pub fn bind_23(
    __return: Ptr<std___cpp2rust_bind_std___cpp2rust_deduced__MoveOnly_>,
    f: RvalueRef<MoveOnly>,
) {
    let f = f.as_pointer();
    std___cpp2rust_bind_std___cpp2rust_deduced__MoveOnly_::constructor_1_1(
        __return.clone(),
        <std___cpp2rust_elements_tag>::default(),
        RvalueRef::bind((f).clone()),
    );
    return;
}
pub fn bind_24(
    f: RvalueRef<std_minus_int_>,
    args_1: RvalueRef<i32>,
    args_2: LvalueRef<Const<std___cpp2rust_placeholder_2_>>,
) -> std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2__
{
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.const_cast();
    return {
        let __v: Value<std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2__::constructor_1_1(__v.as_pointer(), <std___cpp2rust_elements_tag >::default() , RvalueRef::bind((f ).clone() ), RvalueRef::bind((args_1 ).clone() ), LvalueRef::bind((args_2 ).clone() )) ;
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}pub fn bind_25 ( f: RvalueRef<std_multiplies_int_ >, args_1: LvalueRef<Const<std___cpp2rust_placeholder_1_ >>, args_2: RvalueRef<std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2__ >, ) -> std___cpp2rust_bind_std___cpp2rust_deduced__std_multiplies_int___std___cpp2rust_placeholder_1___std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2___{
    let f = f.as_pointer();
    let args_1 = args_1.const_cast();
    let args_2 = args_2.as_pointer();
    return {
        let __v: Value<std___cpp2rust_bind_std___cpp2rust_deduced__std_multiplies_int___std___cpp2rust_placeholder_1___std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std___cpp2rust_bind_std___cpp2rust_deduced__std_multiplies_int___std___cpp2rust_placeholder_1___std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2___::constructor_1_1(__v.as_pointer(), <std___cpp2rust_elements_tag >::default() , RvalueRef::bind((f ).clone() ), LvalueRef::bind((args_1 ).clone() ), RvalueRef::bind((args_2 ).clone() )) ;
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn bind_26(
    f: RvalueRef<Both>,
    args: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
) -> std___cpp2rust_bind_std___cpp2rust_deduced__Both__std___cpp2rust_placeholder_1__ {
    let f = f.as_pointer();
    let args = args.const_cast();
    return {
        let __v: Value<
            std___cpp2rust_bind_std___cpp2rust_deduced__Both__std___cpp2rust_placeholder_1__,
        > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std___cpp2rust_bind_std___cpp2rust_deduced__Both__std___cpp2rust_placeholder_1__::constructor_1_1(__v.as_pointer(), <std___cpp2rust_elements_tag >::default() , RvalueRef::bind((f ).clone() ), LvalueRef::bind((args ).clone() )) ;
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn bind_27(
    f: RvalueRef<Both>,
    args: RvalueRef<i32>,
) -> std___cpp2rust_bind_std___cpp2rust_deduced__Both__int_ {
    let f = f.as_pointer();
    let args = args.as_pointer();
    return {
        let __v: Value<std___cpp2rust_bind_std___cpp2rust_deduced__Both__int_> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std___cpp2rust_bind_std___cpp2rust_deduced__Both__int_::constructor_1_1(
            __v.as_pointer(),
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind((f).clone()),
            RvalueRef::bind((args).clone()),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn bind_28(
    f: RvalueRef<ConstOnly>,
    args: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
) -> std___cpp2rust_bind_std___cpp2rust_deduced__ConstOnly__std___cpp2rust_placeholder_1__ {
    let f = f.as_pointer();
    let args = args.const_cast();
    return {
        let __v: Value<
            std___cpp2rust_bind_std___cpp2rust_deduced__ConstOnly__std___cpp2rust_placeholder_1__,
        > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std___cpp2rust_bind_std___cpp2rust_deduced__ConstOnly__std___cpp2rust_placeholder_1__::constructor_1_1(__v.as_pointer(), <std___cpp2rust_elements_tag >::default() , RvalueRef::bind((f ).clone() ), LvalueRef::bind((args ).clone() )) ;
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(4)]
pub struct MoveOnly {
    #[offset(0)]
    pub i: i32,
}
impl MoveOnly {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, r: RvalueRef<MoveOnly>) {
        let r = r.as_pointer();
        field!(this, i).write(1);
        field!(r, i).write(-1_i32);
    }
    pub fn operator_call(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return field!(this, i).read();
    }
}
impl Default for MoveOnly {
    fn default() -> Self {
        { MoveOnly { i: 0 } }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct ConstOnly {}
impl ConstOnly {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut x: i32) -> i32 {
        let this = this.const_cast();
        return x + 1;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Both {}
impl Both {
    pub fn operator_call_1(this: LvalueRef<Const<Self>>, mut x: i32) -> i32 {
        let this = this.const_cast();
        return x;
    }
    pub fn operator_call_2(this: LvalueRef<Self>, mut x: i32) -> i32 {
        let this = this.as_pointer();
        return -x;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(4)]
pub struct Assign {
    #[offset(0)]
    pub v: i32,
}
impl Assign {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Assign>) {
        let _a0 = _a0.as_pointer();
        field!(this, v).write({ (*_a0.upgrade().deref()).v });
    }
}
impl Default for Assign {
    fn default() -> Self {
        { Assign { v: 3 } }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct Derived {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: Assign,
    #[offset(4)]
    pub w: i32,
}
impl Derived {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Derived>) {
        let _a0 = _a0.as_pointer();
        Assign::constructor_3(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(this, w).write({ (*_a0.upgrade().deref()).w });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Derived {
    fn default() -> Self {
        {
            Derived {
                __base: <Assign>::default(),
                w: 4,
            }
        }
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(
        b,
        std___cpp2rust_bind_std___cpp2rust_deduced__MoveOnly_,
        |b| {
            temporary!(__tmp_1: Value<MoveOnly > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_1 = Rc::new(RefCell::new(<MoveOnly>::default())));
                bind_23(b.clone(), RvalueRef::bind(__tmp_1.as_pointer()))
            }
        }
    );
    object!(
        c,
        std___cpp2rust_bind_std___cpp2rust_deduced__MoveOnly_::constructor_4(RvalueRef::bind(
            b.as_pointer()
        ))
    );
    printf!(
        b"%d %d\n",
        {
            std___cpp2rust_bind_std___cpp2rust_deduced__MoveOnly_::operator_call_2(LvalueRef::bind(
                b.as_pointer(),
            ))
        },
        {
            std___cpp2rust_bind_std___cpp2rust_deduced__MoveOnly_::operator_call_2(LvalueRef::bind(
                c.as_pointer(),
            ))
        }
    );
    let n : Value<std___cpp2rust_bind_std___cpp2rust_deduced__std_multiplies_int___std___cpp2rust_placeholder_1___std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2___ > = Rc::new(RefCell::new({ temporary!(__tmp_2: Value<std_multiplies_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_4: Value<std_minus_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_5: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_3: Value<std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_2 = Rc::new(RefCell::new(<std_multiplies_int_ >::default() ))); temporary!(__tmp_3 = Rc::new(RefCell::new(  { temporary!(__tmp_4 = Rc::new(RefCell::new(<std_minus_int_ >::default() ))); temporary!(__tmp_5 = Rc::new(RefCell::new(6 ))); bind_24 ( RvalueRef ::bind ( __tmp_4.as_pointer() ) , RvalueRef ::bind ( __tmp_5.as_pointer() ) , LvalueRef ::bind ( _2_19.with(|v| v.as_pointer()) ) , ) }   ))); bind_25 ( RvalueRef ::bind ( __tmp_2.as_pointer() ) , LvalueRef ::bind ( _1_18.with(|v| v.as_pointer()) ) , RvalueRef ::bind ( __tmp_3.as_pointer() ) , ) }   } )) ;
    {
        temporary!(__tmp_6: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_8: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_9: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d %d\n",
            {
                temporary!(__tmp_6 = Rc::new(RefCell::new(5)));
                temporary!(__tmp_7 = Rc::new(RefCell::new(7)));
                std___cpp2rust_bind_std___cpp2rust_deduced__std_multiplies_int___std___cpp2rust_placeholder_1___std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2___ :: operator_call_2_int_int ( LvalueRef::bind(n .as_pointer() ) , RvalueRef ::bind ( __tmp_6.as_pointer() ) , RvalueRef ::bind ( __tmp_7.as_pointer() ) , )
            },
            {
                temporary!(__tmp_8 = Rc::new(RefCell::new(7)));
                temporary!(__tmp_9 = Rc::new(RefCell::new(5)));
                std___cpp2rust_bind_std___cpp2rust_deduced__std_multiplies_int___std___cpp2rust_placeholder_1___std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2___ :: operator_call_2_int_int ( LvalueRef::bind(n .as_pointer() ) , RvalueRef ::bind ( __tmp_8.as_pointer() ) , RvalueRef ::bind ( __tmp_9.as_pointer() ) , )
            }
        )
    };
    let cb: Value<
        std___cpp2rust_bind_std___cpp2rust_deduced__Both__std___cpp2rust_placeholder_1__,
    > = Rc::new(RefCell::new({
        temporary!(__tmp_10: Value<Both > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_10 = Rc::new(RefCell::new(<Both>::default())));
            bind_26(
                RvalueRef::bind(__tmp_10.as_pointer()),
                LvalueRef::bind(_1_18.with(|v| v.as_pointer())),
            )
        }
    }));
    let mb: Value<std___cpp2rust_bind_std___cpp2rust_deduced__Both__int_> = Rc::new(RefCell::new(
        {
            temporary!(__tmp_11: Value<Both > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_12: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_11 = Rc::new(RefCell::new(<Both>::default())));
                temporary!(__tmp_12 = Rc::new(RefCell::new(9)));
                bind_27(
                    RvalueRef::bind(__tmp_11.as_pointer()),
                    RvalueRef::bind(__tmp_12.as_pointer()),
                )
            }
        },
    ));
    {
        temporary!(__tmp_13: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_15: Value<ConstOnly > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_14: Value<std___cpp2rust_bind_std___cpp2rust_deduced__ConstOnly__std___cpp2rust_placeholder_1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_16: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d %d %d\n",
            {
                temporary!(__tmp_13 = Rc::new(RefCell::new(4)));
                std___cpp2rust_bind_std___cpp2rust_deduced__Both__std___cpp2rust_placeholder_1__ :: operator_call_3_int_const_class_std___cpp2rust_bind_struct_std___cpp2rust_deduced__struct_Both__struct_std___cpp2rust_placeholder_1___ ( LvalueRef::bind(cb .as_pointer() ) , RvalueRef ::bind ( __tmp_13.as_pointer() ) , )
            },
            {
                std___cpp2rust_bind_std___cpp2rust_deduced__Both__int_::operator_call_2(
                    LvalueRef::bind(mb.as_pointer()),
                )
            },
            {
                let __object = temporary!(
                    __tmp_14 = Rc::new(RefCell::new({
                        temporary!(__tmp_15 = Rc::new(RefCell::new(<ConstOnly>::default())));
                        bind_28(
                            RvalueRef::bind(__tmp_15.as_pointer()),
                            LvalueRef::bind(_1_18.with(|v| v.as_pointer())),
                        )
                    }))
                );
                temporary!(__tmp_16 = Rc::new(RefCell::new(1)));
                std___cpp2rust_bind_std___cpp2rust_deduced__ConstOnly__std___cpp2rust_placeholder_1__ :: operator_call_2_int ( LvalueRef::bind(__object) , RvalueRef ::bind ( __tmp_16.as_pointer() ) , )
            }
        )
    };
    let mut p: Ptr<bool> = value_29.with(|v| v.as_pointer());
    let mut q: Ptr<i32> = value_30.with(|v| v.as_pointer());
    let r: Ptr<usize> = (value_31.with(|v| v.as_pointer())).reinterpret_cast::<usize>();
    printf!(b"%d %d %zu\n", (p.read()) as i32, q.read(), r.read());
    let neg: Ptr<i64> = value_32.with(|v| v.as_pointer());
    let mut letter: Ptr<i8> = value_33.with(|v| v.as_pointer());
    let same: Ptr<bool> = value_34.with(|v| v.as_pointer());
    temporary!(__tmp_17: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
    let eps: Ptr<f64> = temporary!(__tmp_17 = Rc::new(RefCell::new(<f64>::MAX)));
    let digits: Ptr<i32> = digits_35.with(|v| v.as_pointer());
    printf!(
        b"%ld %c %d %d %d\n",
        neg.read(),
        (letter.read()) as i32,
        (same.read()) as i32,
        ((eps.read()) > 1_f64) as i32,
        digits.read()
    );
    printf!(
        b"%d\n",
        ({ (p).clone() } == { value_29.with(|v| v.as_pointer()) }) as i32
    );
    let ch: Value<i8> = Rc::new(RefCell::new('c' as i8));
    let _: (AnyPtr, AnyPtr) = ((ch.as_pointer()).to_any(), AnyPtr::default());
    let _: (AnyPtr, AnyPtr) = ((ch.as_pointer()).to_any(), AnyPtr::default());
    let a: Value<Assign> = Rc::new(RefCell::new(<Assign>::default()));
    let d: Value<Assign> = Rc::new(RefCell::new(<Assign>::default()));
    (*a.borrow_mut()).v = 5;
    assign!(d = a);
    let e: Value<Derived> = Rc::new(RefCell::new(<Derived>::default()));
    let f: Value<Derived> = Rc::new(RefCell::new(<Derived>::default()));
    (*e.borrow_mut()).__base.v = 8;
    assign!(f = e);
    object!(g, Derived::constructor_3(RvalueRef::bind(f.as_pointer())));
    printf!(
        b"%d %d %d\n",
        { (*d.borrow()).v },
        { (*g.borrow()).__base.v },
        { (*g.borrow()).w }
    );
    0
}
thread_local!(
    pub static digits_35: Value<i32> = Rc::new(RefCell::new(31));
);

thread_local!(
    pub static value_29: Value<bool> = Rc::new(RefCell::new(true));
);

thread_local!(
    pub static value_30: Value<i32> = Rc::new(RefCell::new(12));
);

thread_local!(
    pub static value_31: Value<u64> = Rc::new(RefCell::new(7_u64));
);

thread_local!(
    pub static value_32: Value<i64> = Rc::new(RefCell::new(-3_i64));
);

thread_local!(
    pub static value_33: Value<i8> = Rc::new(RefCell::new(120_i8));
);

thread_local!(
    pub static value_34: Value<bool> = Rc::new(RefCell::new(false));
);

impl CopyAssignable for std_tuple_int_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_int_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int_::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_int__std___cpp2rust_placeholder_2__ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__std___cpp2rust_placeholder_2__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_int__std___cpp2rust_placeholder_2__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__std___cpp2rust_placeholder_2__::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_std___cpp2rust_placeholder_1__ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_std___cpp2rust_placeholder_1__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_std___cpp2rust_placeholder_1__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_std___cpp2rust_placeholder_1__::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_std___cpp2rust_placeholder_1___std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2___ { fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("std_tuple_std___cpp2rust_placeholder_1___std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2___::copy_assign is never defined") } }
impl MoveAssignable for std_tuple_std___cpp2rust_placeholder_1___std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2___ { fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_tuple_std___cpp2rust_placeholder_1___std___cpp2rust_bind_std___cpp2rust_deduced__std_minus_int___int__std___cpp2rust_placeholder_2___::move_assign is never defined") } }
pub fn __cpp2rust_init_globals() {
    let _ = _1_18.with(|_| ());
    let _ = _2_19.with(|_| ());
}
