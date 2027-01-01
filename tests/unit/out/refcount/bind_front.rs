extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn __cpp2rust_invoke_memfun_deref_0(
    f: LvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<S>>, i32, i32) -> i32>>>,
    object: LvalueRef<Ptr<S>>,
    args_2: LvalueRef<i32>,
    args_3: RvalueRef<i32>,
) -> i32 {
    let f = f.as_pointer();
    let object = object.as_pointer();
    let args_2 = args_2.as_pointer();
    let args_3 = args_3.as_pointer();
    return ({
        (f.read()).call(
            LvalueRef::bind((object.read())),
            (args_2.read()),
            (args_3.read()),
        )
    });
}
pub fn __invoke_1(
    f: LvalueRef<FnPtr<fn(i32, i32, i32) -> i32>>,
    args_1: LvalueRef<i32>,
    args_2: LvalueRef<i32>,
    args_3: RvalueRef<i32>,
) -> i32 {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let args_3 = args_3.as_pointer();
    {
        return ({
            ({ (*f.upgrade().deref()).clone() }).call(
                (args_1.read()),
                (args_2.read()),
                (args_3.read()),
            )
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_2(
    f: LvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<S>>, i32, i32) -> i32>>>,
    args_1: LvalueRef<Ptr<S>>,
    args_2: LvalueRef<i32>,
    args_3: RvalueRef<i32>,
) -> i32 {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let args_3 = args_3.as_pointer();
    {
        {
            {
                return ({
                    __cpp2rust_invoke_memfun_deref_0(
                        LvalueRef::bind((f).clone()),
                        LvalueRef::bind((args_1).clone()),
                        LvalueRef::bind((args_2).clone()),
                        RvalueRef::bind((args_3).clone()),
                    )
                });
            }
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_3(
    f: LvalueRef<
        FnPtr<fn(LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>, i32) -> i32>,
    >,
    args_1: LvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    args_2: RvalueRef<i32>,
) -> i32 {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return ({
            ({ (*f.upgrade().deref()).clone() })
                .call(LvalueRef::bind((args_1).clone()), (args_2.read()))
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_4(
    f: RvalueRef<FnPtr<fn(i32, i32, i32) -> i32>>,
    args_1: RvalueRef<i32>,
    args_2: RvalueRef<i32>,
    args_3: RvalueRef<i32>,
) -> i32 {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let args_3 = args_3.as_pointer();
    {
        return ({
            ({ (*f.upgrade().deref()).clone() }).call(
                (args_1.read()),
                (args_2.read()),
                (args_3.read()),
            )
        });
    }
    panic!("ub: non-void function does not return a value")
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_integer_sequence_unsigned_long__0__1_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_integer_sequence_unsigned_long__0_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_allocator_arg_t {}
impl std___cpp2rust_tuple_elements_0__int__int_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
        rest: RvalueRef<i32>,
    ) {
        let first = first.as_pointer();
        let rest = rest.as_pointer();
        std___cpp2rust_tuple_elements_1__int_::constructor_2_1(
            field_ptr!(this, __base),
            tag,
            RvalueRef::bind((rest).clone()),
        );
        field!(this, element).write((first.read()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tuple_elements_0__int__int_ {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: std___cpp2rust_tuple_elements_1__int_,
    #[offset(4)]
    pub element: i32,
}
impl Upcast<std___cpp2rust_tuple_elements_1__int_> for std___cpp2rust_tuple_elements_0__int__int_ {
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_0__int__int_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1__int_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int__int_>
    for std___cpp2rust_tuple_elements_1__int_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1__int_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__int__int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_0__int__int_>(offset_of_field!(
                std___cpp2rust_tuple_elements_0__int__int_,
                __base
            ))
        })
    }
}
impl Upcast<std___cpp2rust_tuple_elements_2_> for std___cpp2rust_tuple_elements_0__int__int_ {
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_0__int__int_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_2_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int__int_> for std___cpp2rust_tuple_elements_2_ {
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_2_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__int__int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_1__int_>(offset_of_field!(
                std___cpp2rust_tuple_elements_1__int_,
                __base
            ))
            .derived_ptr::<std___cpp2rust_tuple_elements_0__int__int_>(offset_of_field!(
                std___cpp2rust_tuple_elements_0__int__int_,
                __base
            ))
        })
    }
}
impl std___cpp2rust_tuple_elements_0__int__int_ {}
impl std___cpp2rust_tuple_elements_1__int_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
    ) {
        let first = first.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tuple_elements_2_>::default());
        field!(this, element).write((first.read()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std___cpp2rust_tuple_elements_1__int_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_2_,
    #[offset(0)]
    pub element: i32,
}
impl Upcast<std___cpp2rust_tuple_elements_2_> for std___cpp2rust_tuple_elements_1__int_ {
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1__int_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_2_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__int_> for std___cpp2rust_tuple_elements_2_ {
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_2_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1__int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_1__int_>(offset_of_field!(
                std___cpp2rust_tuple_elements_1__int_,
                __base
            ))
        })
    }
}
impl std___cpp2rust_tuple_elements_1__int_ {}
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
impl std___cpp2rust_tuple_elements_0__S_ptr__int_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<Ptr<S>>,
        rest: RvalueRef<i32>,
    ) {
        let first = first.as_pointer();
        let rest = rest.as_pointer();
        std___cpp2rust_tuple_elements_1__int_::constructor_2_1(
            field_ptr!(this, __base),
            tag,
            RvalueRef::bind((rest).clone()),
        );
        field!(this, element).write((first.read()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___cpp2rust_tuple_elements_0__S_ptr__int_ {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: std___cpp2rust_tuple_elements_1__int_,
    #[offset(8)]
    #[byte_size(8)]
    pub element: Ptr<S>,
}
impl Upcast<std___cpp2rust_tuple_elements_1__int_>
    for std___cpp2rust_tuple_elements_0__S_ptr__int_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_0__S_ptr__int_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1__int_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__S_ptr__int_>
    for std___cpp2rust_tuple_elements_1__int_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1__int_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__S_ptr__int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_0__S_ptr__int_>(offset_of_field!(
                std___cpp2rust_tuple_elements_0__S_ptr__int_,
                __base
            ))
        })
    }
}
impl Upcast<std___cpp2rust_tuple_elements_2_> for std___cpp2rust_tuple_elements_0__S_ptr__int_ {
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_0__S_ptr__int_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_2_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__S_ptr__int_> for std___cpp2rust_tuple_elements_2_ {
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_2_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__S_ptr__int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_1__int_>(offset_of_field!(
                std___cpp2rust_tuple_elements_1__int_,
                __base
            ))
            .derived_ptr::<std___cpp2rust_tuple_elements_0__S_ptr__int_>(offset_of_field!(
                std___cpp2rust_tuple_elements_0__S_ptr__int_,
                __base
            ))
        })
    }
}
impl std___cpp2rust_tuple_elements_0__S_ptr__int_ {}
impl std___cpp2rust_tuple_elements_0__std_unique_ptr_int__std_default_delete_int___ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let first = first.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tuple_elements_1_>::default());
        std_unique_ptr_int__std_default_delete_int__::constructor_6(
            field_ptr!(this, element),
            RvalueRef::bind((first).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(8)]
pub struct std___cpp2rust_tuple_elements_0__std_unique_ptr_int__std_default_delete_int___ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_1_,
    #[offset(0)]
    #[byte_size(8)]
    pub element: std_unique_ptr_int__std_default_delete_int__,
}
impl Upcast<std___cpp2rust_tuple_elements_1_>
    for std___cpp2rust_tuple_elements_0__std_unique_ptr_int__std_default_delete_int___
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_0__std_unique_ptr_int__std_default_delete_int___>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__std_unique_ptr_int__std_default_delete_int___>
    for std___cpp2rust_tuple_elements_1_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__std_unique_ptr_int__std_default_delete_int___> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tuple_elements_0__std_unique_ptr_int__std_default_delete_int___>(offset_of_field!(std___cpp2rust_tuple_elements_0__std_unique_ptr_int__std_default_delete_int___, __base)))
    }
}
impl std___cpp2rust_tuple_elements_0__std_unique_ptr_int__std_default_delete_int___ {
    pub fn constructor_7(
        this: Ptr<Self>,
        _a0: RvalueRef<
            std___cpp2rust_tuple_elements_0__std_unique_ptr_int__std_default_delete_int___,
        >,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write({ (*_a0.upgrade().deref()).__base });
        std_unique_ptr_int__std_default_delete_int__::constructor_6(
            field_ptr!(this, element),
            RvalueRef::bind(field_ptr!(_a0, element)),
        );
    }
}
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
pub struct std___cpp2rust_indices_0_ {}
pub fn __cpp2rust_element_5(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int__int_>,
) -> LvalueRef<i32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_6(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__int_>,
) -> LvalueRef<i32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_7(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__S_ptr__int_>,
) -> LvalueRef<Ptr<S>> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_8(
    elements: LvalueRef<
        std___cpp2rust_tuple_elements_0__std_unique_ptr_int__std_default_delete_int___,
    >,
) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
impl std_tuple_int__int_ {
    pub fn constructor_3_1(this: Ptr<Self>, values_0: RvalueRef<i32>, values_1: RvalueRef<i32>) {
        let values_0 = values_0.as_pointer();
        let values_1 = values_1.as_pointer();
        std___cpp2rust_tuple_elements_0__int__int_::constructor_2_1(
            field_ptr!(this, __elements),
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind((values_0).clone()),
            RvalueRef::bind((values_1).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct std_tuple_int__int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __elements: std___cpp2rust_tuple_elements_0__int__int_,
}
impl std_tuple_S_ptr__int_ {
    pub fn constructor_3_1(this: Ptr<Self>, values_0: RvalueRef<Ptr<S>>, values_1: RvalueRef<i32>) {
        let values_0 = values_0.as_pointer();
        let values_1 = values_1.as_pointer();
        std___cpp2rust_tuple_elements_0__S_ptr__int_::constructor_2_1(
            field_ptr!(this, __elements),
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind((values_0).clone()),
            RvalueRef::bind((values_1).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, Destructible, TriviallyDestructible)]
#[byte_size(16)]
pub struct std_tuple_S_ptr__int_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __elements: std___cpp2rust_tuple_elements_0__S_ptr__int_,
}
impl std_tuple_std_unique_ptr_int__std_default_delete_int___ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        values: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let values = values.as_pointer();
        std___cpp2rust_tuple_elements_0__std_unique_ptr_int__std_default_delete_int___::constructor_2_1(field_ptr!(this, __elements), <std___cpp2rust_elements_tag >::default() , RvalueRef::bind((values ).clone() )) ;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible)]
#[byte_size(8)]
pub struct std_tuple_std_unique_ptr_int__std_default_delete_int___ {
    #[offset(0)]
    #[byte_size(8)]
    pub __elements: std___cpp2rust_tuple_elements_0__std_unique_ptr_int__std_default_delete_int___,
}
impl std_tuple_std_unique_ptr_int__std_default_delete_int___ {
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std_tuple_std_unique_ptr_int__std_default_delete_int___>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tuple_elements_0__std_unique_ptr_int__std_default_delete_int___::constructor_7(field_ptr!(this, __elements), RvalueRef::bind(field_ptr!(_a0 , __elements) )) ;
    }
    fn __assign_moved_29_class_std_unique_ptr_int__0(
        this: LvalueRef<Self>,
        other: LvalueRef<std_tuple_std_unique_ptr_int__std_default_delete_int___>,
        mut _a1: std___cpp2rust_indices_0_,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        assign!(
            *({ __cpp2rust_element_8(LvalueRef::bind(field_ptr!(this, __elements)),) })
                .as_pointer() = RvalueRef(
                *({ __cpp2rust_element_8(LvalueRef::bind(field_ptr!(other, __elements)),) })
                    .as_pointer()
            )
        );
    }
}
impl MoveAssignable for std_tuple_std_unique_ptr_int__std_default_delete_int___ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_tuple_std_unique_ptr_int__std_default_delete_int___>,
    ) -> LvalueRef<std_tuple_std_unique_ptr_int__std_default_delete_int___> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        ({
            std_tuple_std_unique_ptr_int__std_default_delete_int___::__assign_moved_29_class_std_unique_ptr_int__0 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , <std___cpp2rust_indices_0_ >::default() , )
        });
        return LvalueRef::bind((this).clone());
    }
}
pub fn get_9(t: LvalueRef<std_tuple_int__int_>) -> LvalueRef<i32> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_5(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn get_10(t: LvalueRef<std_tuple_int__int_>) -> LvalueRef<i32> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_6(LvalueRef::bind(field_ptr!(
                field_ptr!(t, __elements),
                __base
            )))
        })
        .as_pointer(),
    );
}
pub fn get_11(t: LvalueRef<std_tuple_S_ptr__int_>) -> LvalueRef<Ptr<S>> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_7(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn get_12(t: LvalueRef<std_tuple_S_ptr__int_>) -> LvalueRef<i32> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_6(LvalueRef::bind(field_ptr!(
                field_ptr!(t, __elements),
                __base
            )))
        })
        .as_pointer(),
    );
}
pub fn get_13(
    t: LvalueRef<std_tuple_std_unique_ptr_int__std_default_delete_int___>,
) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_8(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn get_14(t: RvalueRef<std_tuple_int__int_>) -> RvalueRef<i32> {
    let t = t.as_pointer();
    return RvalueRef::bind(
        ({ __cpp2rust_element_5(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn get_15(t: RvalueRef<std_tuple_int__int_>) -> RvalueRef<i32> {
    let t = t.as_pointer();
    return RvalueRef::bind(
        ({
            __cpp2rust_element_6(LvalueRef::bind(field_ptr!(
                field_ptr!(t, __elements),
                __base
            )))
        })
        .as_pointer(),
    );
}
impl std___cpp2rust_partial_true___lambda_at_bind_front_cpp_15_7___int__int_ {
    pub fn constructor_1_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        f: RvalueRef<FnPtr<fn(i32, i32, i32) -> i32>>,
        bound_2: RvalueRef<i32>,
        bound_3: RvalueRef<i32>,
    ) {
        let f = f.as_pointer();
        let bound_2 = bound_2.as_pointer();
        let bound_3 = bound_3.as_pointer();
        field!(this, __f).write((*f.upgrade().deref()).move_from());
        std_tuple_int__int_::constructor_3_1(
            field_ptr!(this, __bound),
            RvalueRef::bind((bound_2).clone()),
            RvalueRef::bind((bound_3).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_partial_true___lambda_at_bind_front_cpp_15_7___int__int____invocable_std___cpp2rust_partial_true___lambda_at_bind_front_cpp_15_7___int__int__ref__int_
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_partial_true___lambda_at_bind_front_cpp_15_7___int__int____invocable_const_std___cpp2rust_partial_true___lambda_at_bind_front_cpp_15_7___int__int__ref__int_
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_partial_true___lambda_at_bind_front_cpp_15_7___int__int____invocable_std___cpp2rust_partial_true___lambda_at_bind_front_cpp_15_7___int__int___int_
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, CopyAssignable, MoveAssignable,
)]
#[byte_size(12)]
pub struct std___cpp2rust_partial_true___lambda_at_bind_front_cpp_15_7___int__int_ {
    #[offset(0)]
    #[byte_size(1)]
    __f: FnPtr<fn(i32, i32, i32) -> i32>,
    #[offset(4)]
    #[byte_size(8)]
    __bound: std_tuple_int__int_,
}
impl std___cpp2rust_partial_true___lambda_at_bind_front_cpp_15_7___int__int_ {
    fn __call_1_class_std___cpp2rust_partial_true__class__lambda_at_bind_front_cpp_15_7___int__int__ref_0_1_int(
        self_: LvalueRef<std___cpp2rust_partial_true___lambda_at_bind_front_cpp_15_7___int__int_>,
        mut _a1: std_integer_sequence_unsigned_long__0__1_,
        args: RvalueRef<i32>,
    ) -> i32 {
        let self_ = self_.as_pointer();
        let args = args.as_pointer();
        {
            return ({
                invoke_16(
                    LvalueRef::bind(field_ptr!(self_, __f)),
                    LvalueRef::bind(
                        ({ get_9(LvalueRef::bind(field_ptr!(self_, __bound))) }).as_pointer(),
                    ),
                    LvalueRef::bind(
                        ({ get_10(LvalueRef::bind(field_ptr!(self_, __bound))) }).as_pointer(),
                    ),
                    RvalueRef::bind((args).clone()),
                )
            });
        }
        panic!("ub: non-void function does not return a value")
    }
    fn __call_1_class_std___cpp2rust_partial_true__class__lambda_at_bind_front_cpp_15_7___int__int__0_1_int(
        self_: RvalueRef<std___cpp2rust_partial_true___lambda_at_bind_front_cpp_15_7___int__int_>,
        mut _a1: std_integer_sequence_unsigned_long__0__1_,
        args: RvalueRef<i32>,
    ) -> i32 {
        let self_ = self_.as_pointer();
        let args = args.as_pointer();
        {
            return ({
                invoke_17(
                    RvalueRef::bind(field_ptr!(self_, __f)),
                    RvalueRef::bind(
                        ({ get_14(RvalueRef::bind(field_ptr!(self_, __bound))) }).as_pointer(),
                    ),
                    RvalueRef::bind(
                        ({ get_15(RvalueRef::bind(field_ptr!(self_, __bound))) }).as_pointer(),
                    ),
                    RvalueRef::bind((args).clone()),
                )
            });
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_3_int(this: LvalueRef<Self>, args: RvalueRef<i32>) -> i32 {
        let this = this.as_pointer();
        let args = args.as_pointer();
        return ({
            std___cpp2rust_partial_true___lambda_at_bind_front_cpp_15_7___int__int_::__call_1_class_std___cpp2rust_partial_true__class__lambda_at_bind_front_cpp_15_7___int__int__ref_0_1_int ( LvalueRef ::bind ( (this ).clone() ) , <std_integer_sequence_unsigned_long__0__1_ >::default() , RvalueRef ::bind ( (args ).clone() ) , )
        });
    }
    pub fn operator_call_5_int(this: RvalueRef<Self>, args: RvalueRef<i32>) -> i32 {
        let this = this.as_pointer();
        let args = args.as_pointer();
        return ({
            std___cpp2rust_partial_true___lambda_at_bind_front_cpp_15_7___int__int_::__call_1_class_std___cpp2rust_partial_true__class__lambda_at_bind_front_cpp_15_7___int__int__0_1_int ( RvalueRef ::bind ( (this ).clone() ) , <std_integer_sequence_unsigned_long__0__1_ >::default() , RvalueRef ::bind ( (args ).clone() ) , )
        });
    }
}
impl std___cpp2rust_partial_true__int__S_ptr__int__int__const__S_ptr__int_ {
    pub fn constructor_1_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        f: RvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<S>>, i32, i32) -> i32>>>,
        bound_2: RvalueRef<Ptr<S>>,
        bound_3: RvalueRef<i32>,
    ) {
        let f = f.as_pointer();
        let bound_2 = bound_2.as_pointer();
        let bound_3 = bound_3.as_pointer();
        field!(this, __f).write((f.read()));
        std_tuple_S_ptr__int_::constructor_3_1(
            field_ptr!(this, __bound),
            RvalueRef::bind((bound_2).clone()),
            RvalueRef::bind((bound_3).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_partial_true__int__S_ptr__int__int__const__S_ptr__int____invocable_std___cpp2rust_partial_true__int__S_ptr__int__int__const__S_ptr__int__ref__int_
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_partial_true__int__S_ptr__int__int__const__S_ptr__int____invocable_const_std___cpp2rust_partial_true__int__S_ptr__int__int__const__S_ptr__int__ref__int_
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, CopyAssignable, MoveAssignable,
)]
#[byte_size(32)]
pub struct std___cpp2rust_partial_true__int__S_ptr__int__int__const__S_ptr__int_ {
    #[offset(0)]
    #[byte_size(16)]
    __f: MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<S>>, i32, i32) -> i32>>,
    #[offset(16)]
    #[byte_size(16)]
    __bound: std_tuple_S_ptr__int_,
}
impl std___cpp2rust_partial_true__int__S_ptr__int__int__const__S_ptr__int_ {
    fn __call_1_class_std___cpp2rust_partial_true__int__S_ptr__int__int__const__struct_S_ptr__int__ref_0_1_int(
        self_: LvalueRef<std___cpp2rust_partial_true__int__S_ptr__int__int__const__S_ptr__int_>,
        mut _a1: std_integer_sequence_unsigned_long__0__1_,
        args: RvalueRef<i32>,
    ) -> i32 {
        let self_ = self_.as_pointer();
        let args = args.as_pointer();
        {
            return ({
                invoke_18(
                    LvalueRef::bind(field_ptr!(self_, __f)),
                    LvalueRef::bind(
                        ({ get_11(LvalueRef::bind(field_ptr!(self_, __bound))) }).as_pointer(),
                    ),
                    LvalueRef::bind(
                        ({ get_12(LvalueRef::bind(field_ptr!(self_, __bound))) }).as_pointer(),
                    ),
                    RvalueRef::bind((args).clone()),
                )
            });
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_3_int(this: LvalueRef<Self>, args: RvalueRef<i32>) -> i32 {
        let this = this.as_pointer();
        let args = args.as_pointer();
        return ({
            std___cpp2rust_partial_true__int__S_ptr__int__int__const__S_ptr__int_::__call_1_class_std___cpp2rust_partial_true__int__S_ptr__int__int__const__struct_S_ptr__int__ref_0_1_int ( LvalueRef ::bind ( (this ).clone() ) , <std_integer_sequence_unsigned_long__0__1_ >::default() , RvalueRef ::bind ( (args ).clone() ) , )
        });
    }
}
impl std___cpp2rust_partial_true___lambda_at_bind_front_cpp_21_7___std_unique_ptr_int__std_default_delete_int___ { pub  fn constructor_1_1(this: Ptr<Self>, mut _a0: std___cpp2rust_elements_tag , f: RvalueRef<FnPtr<fn(LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__ >>,i32 ,) -> i32 > >, bound: RvalueRef<std_unique_ptr_int__std_default_delete_int__ >, ) { let f = f.as_pointer(); let bound = bound.as_pointer(); field!(this, __f).write((*f.upgrade().deref()) .move_from() ); std_tuple_std_unique_ptr_int__std_default_delete_int___::constructor_3_1(field_ptr!(this, __bound), RvalueRef::bind((bound ).clone() )) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_partial_true___lambda_at_bind_front_cpp_21_7___std_unique_ptr_int_____invocable_std___cpp2rust_partial_true___lambda_at_bind_front_cpp_21_7___std_unique_ptr_int__std_default_delete_int____ref__int_
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_partial_true___lambda_at_bind_front_cpp_21_7___std_unique_ptr_int_____invocable_const_std___cpp2rust_partial_true___lambda_at_bind_front_cpp_21_7___std_unique_ptr_int__std_default_delete_int____ref__int_
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(16)]
pub struct std___cpp2rust_partial_true___lambda_at_bind_front_cpp_21_7___std_unique_ptr_int__std_default_delete_int___
{
    #[offset(0)]
    #[byte_size(1)]
    __f: FnPtr<fn(LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>, i32) -> i32>,
    #[offset(8)]
    #[byte_size(8)]
    __bound: std_tuple_std_unique_ptr_int__std_default_delete_int___,
}
impl std___cpp2rust_partial_true___lambda_at_bind_front_cpp_21_7___std_unique_ptr_int__std_default_delete_int___ { pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_partial_true___lambda_at_bind_front_cpp_21_7___std_unique_ptr_int__std_default_delete_int___ >, ) { let _a0 = _a0.as_pointer(); field!(this, __f).write((*_a0.upgrade().deref()) . __f .move_from() ); std_tuple_std_unique_ptr_int__std_default_delete_int___::constructor_5(field_ptr!(this, __bound), RvalueRef::bind(field_ptr!(_a0 , __bound) )) ;
} fn __call_1_class_std___cpp2rust_partial_true__class__lambda_at_bind_front_cpp_21_7___class_std_unique_ptr_int____ref_0_int ( self_: LvalueRef<std___cpp2rust_partial_true___lambda_at_bind_front_cpp_21_7___std_unique_ptr_int__std_default_delete_int___ >, mut _a1 : std_integer_sequence_unsigned_long__0_ , args: RvalueRef<i32 >, ) -> i32 { let self_ = self_.as_pointer(); let args = args.as_pointer(); { return ( { invoke_19 ( LvalueRef ::bind ( field_ptr!(self_ , __f) ) , LvalueRef ::bind ( (( { get_13 ( LvalueRef ::bind ( field_ptr!(self_ , __bound) ) , ) } ) ).as_pointer() ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} panic!("ub: non-void function does not return a value") } pub fn operator_call_3_int ( this: LvalueRef<Self> , args: RvalueRef<i32 >, ) -> i32 { let this = this.as_pointer(); let args = args.as_pointer(); return ( { std___cpp2rust_partial_true___lambda_at_bind_front_cpp_21_7___std_unique_ptr_int__std_default_delete_int___::__call_1_class_std___cpp2rust_partial_true__class__lambda_at_bind_front_cpp_21_7___class_std_unique_ptr_int____ref_0_int ( LvalueRef ::bind ( (this ).clone() ) , <std_integer_sequence_unsigned_long__0_ >::default() , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} }
pub fn bind_front_20(
    f: RvalueRef<FnPtr<fn(i32, i32, i32) -> i32>>,
    args_1: RvalueRef<i32>,
    args_2: RvalueRef<i32>,
) -> std___cpp2rust_partial_true___lambda_at_bind_front_cpp_15_7___int__int_ {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    return {
        let __v: Value<std___cpp2rust_partial_true___lambda_at_bind_front_cpp_15_7___int__int_> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std___cpp2rust_partial_true___lambda_at_bind_front_cpp_15_7___int__int_::constructor_1_1(
            __v.as_pointer(),
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind((f).clone()),
            RvalueRef::bind((args_1).clone()),
            RvalueRef::bind((args_2).clone()),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn bind_front_21(
    f: RvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<S>>, i32, i32) -> i32>>>,
    args_1: RvalueRef<Ptr<S>>,
    args_2: RvalueRef<i32>,
) -> std___cpp2rust_partial_true__int__S_ptr__int__int__const__S_ptr__int_ {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    return {
        let __v: Value<std___cpp2rust_partial_true__int__S_ptr__int__int__const__S_ptr__int_> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std___cpp2rust_partial_true__int__S_ptr__int__int__const__S_ptr__int_::constructor_1_1(
            __v.as_pointer(),
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind((f).clone()),
            RvalueRef::bind((args_1).clone()),
            RvalueRef::bind((args_2).clone()),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn bind_front_22(
    __return: Ptr< std___cpp2rust_partial_true___lambda_at_bind_front_cpp_21_7___std_unique_ptr_int__std_default_delete_int___ >,
    f: RvalueRef<
        FnPtr<fn(LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>, i32) -> i32>,
    >,
    args: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
) {
    let f = f.as_pointer();
    let args = args.as_pointer();
    std___cpp2rust_partial_true___lambda_at_bind_front_cpp_21_7___std_unique_ptr_int__std_default_delete_int___::constructor_1_1(__return.clone(), <std___cpp2rust_elements_tag >::default() , RvalueRef::bind((f ).clone() ), RvalueRef::bind((args ).clone() )) ;
    return;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_int_ {}
impl std_default_delete_int_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<i32>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((::std::mem::size_of::<i32>() > 0_usize), "sizeof(T) > 0");;
        p.delete();
    }
}
impl std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub fn constructor_4_1(
        this: Ptr<Self>,
        mut p: Ptr<i32>,
        _a1: LvalueRef<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>,
        _a2: TrueType,
    ) {
        let _a1 = _a1.as_pointer();
        let _a2: Value<TrueType> = Rc::new(RefCell::new(_a2));
        field!(this, pointer_).write((p).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<i32>,
}
impl std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<i32>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<i32>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_int_> =
            Rc::new(RefCell::new(<std_default_delete_int_>::default()));
        std_default_delete_int_::operator_call(LvalueRef::bind(deleter.as_pointer()), (p).clone());
    }
    pub fn __reset(this: LvalueRef<Self>, mut p: Ptr<i32>) {
        let this = this.as_pointer();
        let mut old: Ptr<i32> = field!(this, pointer_).cloned();
        field!(this, pointer_).write((p).clone());
        if !((old).is_null()) {
            ({
                std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__destroy(
                    LvalueRef::bind(this.clone()),
                    (old).clone(),
                )
            });
        }
    }
    pub fn __assign_8_int_ptr_struct_std_default_delete_int__1(
        this: LvalueRef<Self>,
        mut p: Ptr<i32>,
        _a1: LvalueRef<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>,
    ) {
        let this = this.as_pointer();
        let _a1 = _a1.as_pointer();
        ({
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__reset(
                LvalueRef::bind(this.clone()),
                (p).clone(),
            )
        });
    }
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<i32>) {
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_int__std_default_delete_int__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_int_ptr__std_default_delete_int___true_,
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub fn constructor_6(
        this: Ptr<Self>,
        other: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let other = other.as_pointer();
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::constructor_4_1(
            field_ptr!(this, data_),
            ({
                std_unique_ptr_int__std_default_delete_int__::release(LvalueRef::bind(
                    (other).clone(),
                ))
            }),
            LvalueRef::bind(field_ptr!(other, data_)),
            TrueType,
        );
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.const_cast();
        return LvalueRef::bind(field!(field!(this, data_), pointer_).cloned());
    }
    pub fn get(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return field!(field!(this, data_), pointer_).cloned();
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        let mut p: Ptr<i32> = field!(field!(this, data_), pointer_).cloned();
        field!(field!(this, data_), pointer_).write(Ptr::<i32>::null());
        return p;
    }
}
impl Destructible for std_unique_ptr_int__std_default_delete_int__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((field!(field!(this, data_), pointer_).cloned()).is_null()) {
            ({
                std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    field!(field!(this, data_), pointer_).cloned(),
                )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::<i32>::null());
    }
}
impl MoveAssignable for std_unique_ptr_int__std_default_delete_int__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        ({
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__assign_8_int_ptr_struct_std_default_delete_int__1 ( LvalueRef::bind(field_ptr!(this , data_) ) , ( { std_unique_ptr_int__std_default_delete_int__::release ( LvalueRef::bind((other ).clone()) , ) } ) , LvalueRef ::bind ( field_ptr!(other , data_) ) , )
        });
        return LvalueRef::bind((this).clone());
    }
}
pub fn operator_cmp_23(
    a: LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
    b: LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
        &({ std_unique_ptr_int__std_default_delete_int__::get(LvalueRef::bind((a).clone())) }),
        &({ std_unique_ptr_int__std_default_delete_int__::get(LvalueRef::bind((b).clone())) }),
    ));
}
pub fn make_unique_24(
    __return: Ptr<std_unique_ptr_int__std_default_delete_int__>,
    args: RvalueRef<i32>,
) {
    let args = args.as_pointer();
    std_unique_ptr_int__std_default_delete_int__::constructor_3_1(
        __return.clone(),
        Ptr::alloc((args.read())),
    );
    return;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct S {
    #[offset(0)]
    pub v: i32,
}
impl S {
    pub fn add(this: LvalueRef<Const<Self>>, mut a: i32, mut b: i32) -> i32 {
        let this = this.const_cast();
        return (field!(this, v).read() + (a * b));
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let c: Value<std___cpp2rust_partial_true___lambda_at_bind_front_cpp_15_7___int__int_> = Rc::new(
        RefCell::new({
            temporary!(__tmp_0: Value<FnPtr<fn(i32 ,i32 ,i32 ,) -> i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_1: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_2: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_0 = Rc::new(RefCell::new(FnPtr::<fn(i32, i32, i32) -> i32>::new(
                        |mut a: i32, mut b: i32, mut c: i32| -> i32 {
                            {
                                return (((a * 100) + (b * 10)) + c);
                            }
                        }
                    )))
                );
                temporary!(__tmp_1 = Rc::new(RefCell::new(2)));
                temporary!(__tmp_2 = Rc::new(RefCell::new(3)));
                bind_front_20(
                    RvalueRef::bind(__tmp_0.as_pointer()),
                    RvalueRef::bind(__tmp_1.as_pointer()),
                    RvalueRef::bind(__tmp_2.as_pointer()),
                )
            })
        }),
    );
    {
        temporary!(__tmp_4: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            {
                let mut __tmp_3 = {
                    ({
                        temporary!(__tmp_4 = Rc::new(RefCell::new(1)));
                        std___cpp2rust_partial_true___lambda_at_bind_front_cpp_15_7___int__int_ :: operator_call_3_int ( LvalueRef::bind(c .as_pointer() ) , RvalueRef ::bind ( __tmp_4.as_pointer() ) , )
                    })
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_3)));
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        }
    };
    let s: Value<S> = Rc::new(RefCell::new(S { v: 5 }));
    let m: Value<std___cpp2rust_partial_true__int__S_ptr__int__int__const__S_ptr__int_> = Rc::new(
        RefCell::new({
            temporary!(__tmp_5: Value<MemberFunctionPointer< FnPtr<fn(LvalueRef<Const<S >>,i32 ,i32 ,) -> i32 > > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_6: Value<Ptr< S > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_7: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_5 = Rc::new(RefCell::new(MemberFunctionPointer::new(FnPtr::<
                        fn(LvalueRef<Const<S>>, i32, i32) -> i32,
                    >::new(
                        S::add
                    ))))
                );
                temporary!(__tmp_6 = Rc::new(RefCell::new((s.as_pointer()))));
                temporary!(__tmp_7 = Rc::new(RefCell::new(2)));
                bind_front_21(
                    RvalueRef::bind(__tmp_5.as_pointer()),
                    RvalueRef::bind(__tmp_6.as_pointer()),
                    RvalueRef::bind(__tmp_7.as_pointer()),
                )
            })
        }),
    );
    {
        temporary!(__tmp_9: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            {
                let mut __tmp_8 = {
                    ({
                        temporary!(__tmp_9 = Rc::new(RefCell::new(3)));
                        std___cpp2rust_partial_true__int__S_ptr__int__int__const__S_ptr__int_ :: operator_call_3_int ( LvalueRef::bind(m .as_pointer() ) , RvalueRef ::bind ( __tmp_9.as_pointer() ) , )
                    })
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_8)));
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        }
    };
    object!(u, (std___cpp2rust_partial_true___lambda_at_bind_front_cpp_21_7___std_unique_ptr_int__std_default_delete_int___ ), |u| { temporary!(__tmp_10: Value<FnPtr<fn(LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__ >>,i32 ,) -> i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_12: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_11: Value<std_unique_ptr_int__std_default_delete_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_10 = Rc::new(RefCell::new(FnPtr::<fn(LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__ >>,i32 ,) -> i32 >::new ( | p: LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__ >>, mut x : i32 , | -> i32 { { let p = p.const_cast(); return ({ ((( { std_unique_ptr_int__std_default_delete_int__ :: operator_deref ( LvalueRef::bind((p ).clone()) , ) } ) ).as_pointer().read())  } + { x  }) ;
} } ) ))); temporary!(__tmp_11, ( { temporary!(__tmp_12 = Rc::new(RefCell::new(4 ))); make_unique_24 ( __tmp_11.as_pointer() , RvalueRef ::bind ( __tmp_12.as_pointer() ) , ) } ) ); bind_front_22 ( u.clone() , RvalueRef ::bind ( __tmp_10.as_pointer() ) , RvalueRef ::bind ( __tmp_11.as_pointer() ) , ) } )  });
    {
        temporary!(__tmp_14: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            {
                let mut __tmp_13 = {
                    ({
                        temporary!(__tmp_14 = Rc::new(RefCell::new(3)));
                        std___cpp2rust_partial_true___lambda_at_bind_front_cpp_21_7___std_unique_ptr_int__std_default_delete_int___ :: operator_call_3_int ( LvalueRef::bind(u .as_pointer() ) , RvalueRef ::bind ( __tmp_14.as_pointer() ) , )
                    })
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_13)));
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        }
    };
    let copy: Value<std___cpp2rust_partial_true___lambda_at_bind_front_cpp_15_7___int__int_> =
        Rc::new(RefCell::new((*c.borrow()).clone()));
    {
        temporary!(__tmp_17: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_19: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                {
                    let mut __tmp_16 = {
                        ({
                            temporary!(__tmp_17 = Rc::new(RefCell::new(9)));
                            std___cpp2rust_partial_true___lambda_at_bind_front_cpp_15_7___int__int_ :: operator_call_3_int ( LvalueRef::bind(copy .as_pointer() ) , RvalueRef ::bind ( __tmp_17.as_pointer() ) , )
                        })
                    };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_16)));
                    libcc2rs::cout()
                },
                {
                    ({
                        temporary!(__tmp_19 = Rc::new(RefCell::new(8)));
                        std___cpp2rust_partial_true___lambda_at_bind_front_cpp_15_7___int__int_ :: operator_call_5_int ( RvalueRef::bind(copy .as_pointer() ) , RvalueRef ::bind ( __tmp_19.as_pointer() ) , )
                    })
                },
            ) {
                (__tmp_15, mut __tmp_18) => {
                    __tmp_15.with_mut(|__v: &mut Stream| __v.put((__tmp_18)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        }
    };
    0
}
pub fn invoke_16(
    f: LvalueRef<FnPtr<fn(i32, i32, i32) -> i32>>,
    args_1: LvalueRef<i32>,
    args_2: LvalueRef<i32>,
    args_3: RvalueRef<i32>,
) -> i32 {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let args_3 = args_3.as_pointer();
    return ({
        __invoke_1(
            LvalueRef::bind((f).clone()),
            LvalueRef::bind((args_1).clone()),
            LvalueRef::bind((args_2).clone()),
            RvalueRef::bind((args_3).clone()),
        )
    });
}
pub fn invoke_17(
    f: RvalueRef<FnPtr<fn(i32, i32, i32) -> i32>>,
    args_1: RvalueRef<i32>,
    args_2: RvalueRef<i32>,
    args_3: RvalueRef<i32>,
) -> i32 {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let args_3 = args_3.as_pointer();
    return ({
        __invoke_4(
            RvalueRef::bind((f).clone()),
            RvalueRef::bind((args_1).clone()),
            RvalueRef::bind((args_2).clone()),
            RvalueRef::bind((args_3).clone()),
        )
    });
}
pub fn invoke_18(
    f: LvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<S>>, i32, i32) -> i32>>>,
    args_1: LvalueRef<Ptr<S>>,
    args_2: LvalueRef<i32>,
    args_3: RvalueRef<i32>,
) -> i32 {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let args_3 = args_3.as_pointer();
    return ({
        __invoke_2(
            LvalueRef::bind((f).clone()),
            LvalueRef::bind((args_1).clone()),
            LvalueRef::bind((args_2).clone()),
            RvalueRef::bind((args_3).clone()),
        )
    });
}
pub fn invoke_19(
    f: LvalueRef<
        FnPtr<fn(LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>, i32) -> i32>,
    >,
    args_1: LvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    args_2: RvalueRef<i32>,
) -> i32 {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    return ({
        __invoke_3(
            LvalueRef::bind((f).clone()),
            LvalueRef::bind((args_1).clone()),
            RvalueRef::bind((args_2).clone()),
        )
    });
}
impl CopyAssignable for std_tuple_S_ptr__int_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_S_ptr__int_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_S_ptr__int_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_S_ptr__int_::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_int__int_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__int_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_int__int_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__int_::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {}
