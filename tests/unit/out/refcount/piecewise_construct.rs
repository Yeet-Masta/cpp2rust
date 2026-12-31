extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_piecewise_construct_t {}
libcc2rs::shared_static!(
    pub static piecewise_construct_0: Value<std_piecewise_construct_t> =
        Rc::new(RefCell::new(<std_piecewise_construct_t>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false__
{
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false__ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<P>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<P>) > ; type Reference = LvalueRef<(Value<Vec<i8>>, Value<P>) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___true__
{
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___true__ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<P>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<P>) > ; type Reference = LvalueRef<Const<(Value<Vec<i8>>, Value<P>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_equal_to_int_ {}
impl std_equal_to_int_ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return ({ (a.read()) } == { (b.read()) });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_less_std_basic_string_char__ {}
impl std_less_std_basic_string_char__ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Vec<i8>>>,
        b: LvalueRef<Const<Vec<i8>>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return (*a.upgrade().deref())
            .compare_chars((*b.upgrade().deref()).chars())
            .is_lt();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_allocator_arg_t {}
impl std___cpp2rust_tuple_elements_0__int_refref_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
    ) {
        let first = first.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tuple_elements_1_>::default());
        field!(this, element).write((first).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct std___cpp2rust_tuple_elements_0__int_refref_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_1_,
    #[offset(0)]
    #[byte_size(8)]
    pub element: Ptr<i32>,
}
impl Upcast<std___cpp2rust_tuple_elements_1_> for std___cpp2rust_tuple_elements_0__int_refref_ {
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_0__int_refref_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int_refref_> for std___cpp2rust_tuple_elements_1_ {
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__int_refref_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_0__int_refref_>(offset_of_field!(
                std___cpp2rust_tuple_elements_0__int_refref_,
                __base
            ))
        })
    }
}
impl std___cpp2rust_tuple_elements_0__int_refref_ {
    pub fn constructor_7(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_0__int_refref_>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write({ (*_a0.upgrade().deref()).__base });
        field!(this, element).write(({ (*_a0.upgrade().deref()).element.clone() }).clone());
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
impl std___cpp2rust_tuple_elements_0__int_refref__const_char__ref_arr2arr_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
        rest: Ptr<i8>,
    ) {
        let first = first.as_pointer();
        std___cpp2rust_tuple_elements_1__const_char__ref_arr2arr_::constructor_2_1(
            field_ptr!(this, __base),
            tag,
            (rest).clone(),
        );
        field!(this, element).write((first).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(16)]
pub struct std___cpp2rust_tuple_elements_0__int_refref__const_char__ref_arr2arr_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_tuple_elements_1__const_char__ref_arr2arr_,
    #[offset(8)]
    #[byte_size(8)]
    pub element: Ptr<i32>,
}
impl Upcast<std___cpp2rust_tuple_elements_1__const_char__ref_arr2arr_>
    for std___cpp2rust_tuple_elements_0__int_refref__const_char__ref_arr2arr_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_0__int_refref__const_char__ref_arr2arr_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1__const_char__ref_arr2arr_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int_refref__const_char__ref_arr2arr_>
    for std___cpp2rust_tuple_elements_1__const_char__ref_arr2arr_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1__const_char__ref_arr2arr_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__int_refref__const_char__ref_arr2arr_> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tuple_elements_0__int_refref__const_char__ref_arr2arr_>(offset_of_field!(std___cpp2rust_tuple_elements_0__int_refref__const_char__ref_arr2arr_, __base)))
    }
}
impl Upcast<std___cpp2rust_tuple_elements_2_>
    for std___cpp2rust_tuple_elements_0__int_refref__const_char__ref_arr2arr_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_0__int_refref__const_char__ref_arr2arr_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_2_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int_refref__const_char__ref_arr2arr_>
    for std___cpp2rust_tuple_elements_2_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_2_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__int_refref__const_char__ref_arr2arr_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_1__const_char__ref_arr2arr_>(
                offset_of_field!(
                    std___cpp2rust_tuple_elements_1__const_char__ref_arr2arr_,
                    __base
                ),
            )
            .derived_ptr::<std___cpp2rust_tuple_elements_0__int_refref__const_char__ref_arr2arr_>(
                offset_of_field!(
                    std___cpp2rust_tuple_elements_0__int_refref__const_char__ref_arr2arr_,
                    __base
                ),
            )
        })
    }
}
impl std___cpp2rust_tuple_elements_0__int_refref__const_char__ref_arr2arr_ {
    pub fn constructor_7(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_0__int_refref__const_char__ref_arr2arr_>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write(((*_a0.upgrade().deref()).__base).clone());
        field!(this, element).write(({ (*_a0.upgrade().deref()).element.clone() }).clone());
    }
}
impl std___cpp2rust_tuple_elements_1__const_char__ref_arr2arr_ {
    pub fn constructor_2_1(this: Ptr<Self>, mut _a0: std___cpp2rust_elements_tag, first: Ptr<i8>) {
        field!(this, __base).write(<std___cpp2rust_tuple_elements_2_>::default());
        field!(this, element).write((first).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tuple_elements_1__const_char__ref_arr2arr_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_2_,
    #[offset(0)]
    #[byte_size(8)]
    pub element: Ptr<i8>,
}
impl Upcast<std___cpp2rust_tuple_elements_2_>
    for std___cpp2rust_tuple_elements_1__const_char__ref_arr2arr_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1__const_char__ref_arr2arr_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_2_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__const_char__ref_arr2arr_>
    for std___cpp2rust_tuple_elements_2_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_2_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1__const_char__ref_arr2arr_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_1__const_char__ref_arr2arr_>(
                offset_of_field!(
                    std___cpp2rust_tuple_elements_1__const_char__ref_arr2arr_,
                    __base
                ),
            )
        })
    }
}
impl std___cpp2rust_tuple_elements_1__const_char__ref_arr2arr_ {}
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
impl std___cpp2rust_tuple_elements_0__const_char__ref_arr2arr_ {
    pub fn constructor_2_1(this: Ptr<Self>, mut _a0: std___cpp2rust_elements_tag, first: Ptr<i8>) {
        field!(this, __base).write(<std___cpp2rust_tuple_elements_1_>::default());
        field!(this, element).write((first).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tuple_elements_0__const_char__ref_arr2arr_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_1_,
    #[offset(0)]
    #[byte_size(8)]
    pub element: Ptr<i8>,
}
impl Upcast<std___cpp2rust_tuple_elements_1_>
    for std___cpp2rust_tuple_elements_0__const_char__ref_arr2arr_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_0__const_char__ref_arr2arr_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__const_char__ref_arr2arr_>
    for std___cpp2rust_tuple_elements_1_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__const_char__ref_arr2arr_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_0__const_char__ref_arr2arr_>(
                offset_of_field!(
                    std___cpp2rust_tuple_elements_0__const_char__ref_arr2arr_,
                    __base
                ),
            )
        })
    }
}
impl std___cpp2rust_tuple_elements_0__const_char__ref_arr2arr_ {}
impl std___cpp2rust_tuple_elements_0__int__char_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
        rest: RvalueRef<i8>,
    ) {
        let first = first.as_pointer();
        let rest = rest.as_pointer();
        std___cpp2rust_tuple_elements_1__char_::constructor_2_1(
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
pub struct std___cpp2rust_tuple_elements_0__int__char_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_1__char_,
    #[offset(4)]
    pub element: i32,
}
impl Upcast<std___cpp2rust_tuple_elements_1__char_>
    for std___cpp2rust_tuple_elements_0__int__char_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_0__int__char_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1__char_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int__char_>
    for std___cpp2rust_tuple_elements_1__char_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1__char_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__int__char_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_0__int__char_>(offset_of_field!(
                std___cpp2rust_tuple_elements_0__int__char_,
                __base
            ))
        })
    }
}
impl Upcast<std___cpp2rust_tuple_elements_2_> for std___cpp2rust_tuple_elements_0__int__char_ {
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_0__int__char_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_2_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int__char_> for std___cpp2rust_tuple_elements_2_ {
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_2_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__int__char_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_1__char_>(offset_of_field!(
                std___cpp2rust_tuple_elements_1__char_,
                __base
            ))
            .derived_ptr::<std___cpp2rust_tuple_elements_0__int__char_>(offset_of_field!(
                std___cpp2rust_tuple_elements_0__int__char_,
                __base
            ))
        })
    }
}
impl std___cpp2rust_tuple_elements_0__int__char_ {}
impl std___cpp2rust_tuple_elements_1__char_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<i8>,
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
#[byte_size(1)]
pub struct std___cpp2rust_tuple_elements_1__char_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_2_,
    #[offset(0)]
    pub element: i8,
}
impl Upcast<std___cpp2rust_tuple_elements_2_> for std___cpp2rust_tuple_elements_1__char_ {
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1__char_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_2_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__char_> for std___cpp2rust_tuple_elements_2_ {
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_2_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1__char_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_1__char_>(offset_of_field!(
                std___cpp2rust_tuple_elements_1__char_,
                __base
            ))
        })
    }
}
impl std___cpp2rust_tuple_elements_1__char_ {}
impl std___cpp2rust_tuple_elements_0__int_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
    ) {
        let first = first.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tuple_elements_1_>::default());
        field!(this, element).write((first.read()));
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
impl Upcast<std___cpp2rust_tuple_elements_1_> for std___cpp2rust_tuple_elements_0__int_ {
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_0__int_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int_> for std___cpp2rust_tuple_elements_1_ {
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_0__int_>(offset_of_field!(
                std___cpp2rust_tuple_elements_0__int_,
                __base
            ))
        })
    }
}
impl std___cpp2rust_tuple_elements_0__int_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_elements_tag {}
pub fn __cpp2rust_element_1(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int_refref_>,
) -> LvalueRef<i32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind((elements.with(|__s| __s.element.clone())).clone());
}
pub fn __cpp2rust_element_2(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int_refref__const_char__ref_arr2arr_>,
) -> LvalueRef<i32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind((elements.with(|__s| __s.element.clone())).clone());
}
pub fn __cpp2rust_element_3(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__const_char__ref_arr2arr_>,
) -> Ptr<i8> {
    let elements = elements.as_pointer();
    return (elements.with(|__s| __s.element.clone())).clone();
}
pub fn __cpp2rust_element_4(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__const_char__ref_arr2arr_>,
) -> Ptr<i8> {
    let elements = elements.as_pointer();
    return (elements.with(|__s| __s.element.clone())).clone();
}
pub fn __cpp2rust_element_5(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int__char_>,
) -> LvalueRef<i32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_6(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__char_>,
) -> LvalueRef<i8> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_7(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int_>,
) -> LvalueRef<i32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
impl std_tuple_int_refref_ {
    pub fn constructor_3_1(this: Ptr<Self>, values: RvalueRef<i32>) {
        let values = values.as_pointer();
        std___cpp2rust_tuple_elements_0__int_refref_::constructor_2_1(
            field_ptr!(this, __elements),
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind((values).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct std_tuple_int_refref_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __elements: std___cpp2rust_tuple_elements_0__int_refref_,
}
impl std_tuple_int_refref_ {
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_tuple_int_refref_>) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tuple_elements_0__int_refref_::constructor_7(
            field_ptr!(this, __elements),
            RvalueRef::bind(field_ptr!(_a0, __elements)),
        );
    }
}
impl std_tuple_int_refref__const_char__ref_arr2arr_ {
    pub fn constructor_3_1(this: Ptr<Self>, values_0: RvalueRef<i32>, values_1: Ptr<i8>) {
        let values_0 = values_0.as_pointer();
        std___cpp2rust_tuple_elements_0__int_refref__const_char__ref_arr2arr_::constructor_2_1(
            field_ptr!(this, __elements),
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind((values_0).clone()),
            (values_1).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(16)]
pub struct std_tuple_int_refref__const_char__ref_arr2arr_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __elements: std___cpp2rust_tuple_elements_0__int_refref__const_char__ref_arr2arr_,
}
impl std_tuple_int_refref__const_char__ref_arr2arr_ {
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std_tuple_int_refref__const_char__ref_arr2arr_>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tuple_elements_0__int_refref__const_char__ref_arr2arr_::constructor_7(
            field_ptr!(this, __elements),
            RvalueRef::bind(field_ptr!(_a0, __elements)),
        );
    }
}
impl std_tuple_const_char__ref_arr2arr_ {
    pub fn constructor_2_1(this: Ptr<Self>, values: Ptr<i8>) {
        std___cpp2rust_tuple_elements_0__const_char__ref_arr2arr_::constructor_2_1(
            field_ptr!(this, __elements),
            <std___cpp2rust_elements_tag>::default(),
            (values).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct std_tuple_const_char__ref_arr2arr_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __elements: std___cpp2rust_tuple_elements_0__const_char__ref_arr2arr_,
}
impl std_tuple_int__char_ {
    pub fn constructor_3_1(this: Ptr<Self>, values_0: RvalueRef<i32>, values_1: RvalueRef<i8>) {
        let values_0 = values_0.as_pointer();
        let values_1 = values_1.as_pointer();
        std___cpp2rust_tuple_elements_0__int__char_::constructor_2_1(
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
#[derive(Copy, Clone, CppRecord, VaArg, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct std_tuple_int__char_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __elements: std___cpp2rust_tuple_elements_0__int__char_,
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
#[derive(Copy, Clone, CppRecord, VaArg, Destructible, TriviallyDestructible)]
#[byte_size(4)]
pub struct std_tuple_int_ {
    #[offset(0)]
    #[byte_size(4)]
    pub __elements: std___cpp2rust_tuple_elements_0__int_,
}
pub fn get_8(t: LvalueRef<std_tuple_int_refref_>) -> LvalueRef<i32> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_1(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn get_9(t: LvalueRef<std_tuple_int_refref__const_char__ref_arr2arr_>) -> LvalueRef<i32> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_2(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn get_10(t: LvalueRef<std_tuple_int_refref__const_char__ref_arr2arr_>) -> Ptr<i8> {
    let t = t.as_pointer();
    return ({
        __cpp2rust_element_3(LvalueRef::bind(field_ptr!(
            field_ptr!(t, __elements),
            __base
        )))
    });
}
pub fn get_11(t: LvalueRef<std_tuple_const_char__ref_arr2arr_>) -> Ptr<i8> {
    let t = t.as_pointer();
    return ({ __cpp2rust_element_4(LvalueRef::bind(field_ptr!(t, __elements))) });
}
pub fn get_12(t: LvalueRef<std_tuple_int__char_>) -> LvalueRef<i32> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_5(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn get_13(t: LvalueRef<std_tuple_int__char_>) -> LvalueRef<i8> {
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
pub fn get_14(t: LvalueRef<std_tuple_int_>) -> LvalueRef<i32> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_7(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn make_tuple_15(values_0: RvalueRef<i32>, values_1: RvalueRef<i8>) -> std_tuple_int__char_ {
    let values_0 = values_0.as_pointer();
    let values_1 = values_1.as_pointer();
    return {
        let __v: Value<std_tuple_int__char_> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_tuple_int__char_::constructor_3_1(
            __v.as_pointer(),
            RvalueRef::bind((values_0).clone()),
            RvalueRef::bind((values_1).clone()),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn make_tuple_16(values: RvalueRef<i32>) -> std_tuple_int_ {
    let values = values.as_pointer();
    return {
        let __v: Value<std_tuple_int_> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_tuple_int_::constructor_3_1(__v.as_pointer(), RvalueRef::bind((values).clone()));
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn forward_as_tuple_17(values: RvalueRef<i32>) -> std_tuple_int_refref_ {
    let values = values.as_pointer();
    return {
        let __v: Value<std_tuple_int_refref_> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_tuple_int_refref_::constructor_3_1(__v.as_pointer(), RvalueRef::bind((values).clone()));
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn forward_as_tuple_18(
    values_0: RvalueRef<i32>,
    values_1: Ptr<i8>,
) -> std_tuple_int_refref__const_char__ref_arr2arr_ {
    let values_0 = values_0.as_pointer();
    return {
        let __v: Value<std_tuple_int_refref__const_char__ref_arr2arr_> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_tuple_int_refref__const_char__ref_arr2arr_::constructor_3_1(
            __v.as_pointer(),
            RvalueRef::bind((values_0).clone()),
            (values_1).clone(),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn forward_as_tuple_19(values: Ptr<i8>) -> std_tuple_const_char__ref_arr2arr_ {
    return {
        let __v: Value<std_tuple_const_char__ref_arr2arr_> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_tuple_const_char__ref_arr2arr_::constructor_2_1(__v.as_pointer(), (values).clone());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_mapped {}
pub fn __cpp2rust_new_node_20(
    allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<P>)>>>,
    args_1: LvalueRef<Const<std_piecewise_construct_t>>,
    args_2: RvalueRef<std_tuple_const_char__ref_arr2arr_>,
    args_3: RvalueRef<std_tuple_int_refref__const_char__ref_arr2arr_>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P__> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.const_cast();
    let args_2 = args_2.as_pointer();
    let args_3 = args_3.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P__::constructor_1_1(
                __p.clone(),
                LvalueRef::bind((args_1).clone()),
                RvalueRef::bind((args_2).clone()),
                RvalueRef::bind((args_3).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_21(
    allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<P>)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<Vec<i8>>,
    args_3: RvalueRef<i32>,
    args_4: Ptr<i8>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P__> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let args_3 = args_3.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P__::constructor_2_2(
                __p.clone(),
                { (*args_1.upgrade().deref()) },
                RvalueRef::bind((args_2).clone()),
                RvalueRef::bind((args_3).clone()),
                (args_4).clone(),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_22(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<P>)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<i32>,
    args_3: RvalueRef<i32>,
    args_4: Ptr<i8>,
) -> Ptr<std___cpp2rust_hash_node_std_pair_const_int__P__> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let args_3 = args_3.as_pointer();
    {
        return {
            let __p = Ptr::alloc(
                <std___cpp2rust_hash_node_std_pair_const_int__P__ as ZeroInitialization>::zero_init(
                ),
            );
            std___cpp2rust_hash_node_std_pair_const_int__P__::constructor_2_1(
                __p.clone(),
                { (*args_1.upgrade().deref()) },
                RvalueRef::bind((args_2).clone()),
                RvalueRef::bind((args_3).clone()),
                (args_4).clone(),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_23(
    allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<P>)>>>,
    mut object: Ptr<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P__>,
) {
    let allocator = allocator.const_cast();
    {
        {
            let __p = object;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
pub fn __cpp2rust_delete_24(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<P>)>>>,
    mut object: Ptr<std___cpp2rust_hash_node_std_pair_const_int__P__>,
) {
    let allocator = allocator.const_cast();
    {
        {
            let __p = object;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
pub fn __cpp2rust_copied_25(
    __return: Ptr<CxxAllocator<(Value<Vec<i8>>, Value<P>)>>,
    allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<P>)>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copied_26(
    __return: Ptr<CxxAllocator<(Value<i32>, Value<P>)>>,
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<P>)>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_map_std_basic_string_char___P_ {}
impl std___cpp2rust_key_of_map_std_basic_string_char___P_ {
    pub fn key(value: LvalueRef<Const<(Value<Vec<i8>>, Value<P>)>>) -> LvalueRef<Const<Vec<i8>>> {
        let value = value.const_cast();
        return LvalueRef::bind((*value.upgrade().deref()).0.as_pointer());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_map_int__P_ {}
impl std___cpp2rust_key_of_map_int__P_ {
    pub fn key(value: LvalueRef<Const<(Value<i32>, Value<P>)>>) -> LvalueRef<Const<i32>> {
        let value = value.const_cast();
        return LvalueRef::bind((*value.upgrade().deref()).0.as_pointer());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P____std_pair_const_std_basic_string_char___P___std_allocator_std_pair_const_std_basic_string_char___P___
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P__>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<(Value<Vec<i8>>, Value<P>)>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P____std_pair_const_std_basic_string_char___P___std_allocator_std_pair_const_std_basic_string_char___P___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P____std_pair_const_std_basic_string_char___P___std_allocator_std_pair_const_std_basic_string_char___P___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(this, __allocator_).write(other.with(|__s| __s . __allocator_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<Vec<i8>>, Value<P>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P____std_pair_const_std_basic_string_char___P___std_allocator_std_pair_const_std_basic_string_char___P___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P__ > = this .with(|__s| __s . __node_ .clone()) ;
;
;
field!(this , __node_) .write( other.with(|__s| __s . __node_ .clone()) ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<Vec<i8>>, Value<P>)> > = this .with(|__s| __s . __allocator_ .clone()) ;
;
;
field!(this , __allocator_) .write( other.with(|__s| __s . __allocator_ .clone()) ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P____std_pair_const_std_basic_string_char___P___std_allocator_std_pair_const_std_basic_string_char___P___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P____std_pair_const_std_basic_string_char___P___std_allocator_std_pair_const_std_basic_string_char___P___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P____std_pair_const_std_basic_string_char___P___std_allocator_std_pair_const_std_basic_string_char___P___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P____std_pair_const_std_basic_string_char___P___std_allocator_std_pair_const_std_basic_string_char___P___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
( { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P____std_pair_const_std_basic_string_char___P___std_allocator_std_pair_const_std_basic_string_char___P___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P____std_pair_const_std_basic_string_char___P___std_allocator_std_pair_const_std_basic_string_char___P___ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . __node_ .clone()) ).is_null() ) { ( { __cpp2rust_delete_23 ( LvalueRef ::bind ( this .with(|__s| __s . __allocator_ .clone()) ) , this .with(|__s| __s . __node_ .clone()) , ) } ) ;
} { let __p = this .with(|__s| __s . __allocator_ .clone()) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P____std_pair_const_std_basic_string_char___P___std_allocator_std_pair_const_std_basic_string_char___P___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P____std_pair_const_std_basic_string_char___P___std_allocator_std_pair_const_std_basic_string_char___P___ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P__>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<Vec<i8>>, Value<P>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__P____std_pair_const_int__P___std_allocator_std_pair_const_int__P___
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_hash_node_std_pair_const_int__P__>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<(Value<i32>, Value<P>)>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__P____std_pair_const_int__P___std_allocator_std_pair_const_int__P___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__P____std_pair_const_int__P___std_allocator_std_pair_const_int__P___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(this, __allocator_).write(other.with(|__s| __s . __allocator_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_hash_node_std_pair_const_int__P__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<i32>, Value<P>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__P____std_pair_const_int__P___std_allocator_std_pair_const_int__P___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__P__ > = this .with(|__s| __s . __node_ .clone()) ;
;
;
field!(this , __node_) .write( other.with(|__s| __s . __node_ .clone()) ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<i32>, Value<P>)> > = this .with(|__s| __s . __allocator_ .clone()) ;
;
;
field!(this , __allocator_) .write( other.with(|__s| __s . __allocator_ .clone()) ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__P____std_pair_const_int__P___std_allocator_std_pair_const_int__P___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__P____std_pair_const_int__P___std_allocator_std_pair_const_int__P___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__P____std_pair_const_int__P___std_allocator_std_pair_const_int__P___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__P____std_pair_const_int__P___std_allocator_std_pair_const_int__P___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
( { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__P____std_pair_const_int__P___std_allocator_std_pair_const_int__P___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__P____std_pair_const_int__P___std_allocator_std_pair_const_int__P___ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . __node_ .clone()) ).is_null() ) { ( { __cpp2rust_delete_24 ( LvalueRef ::bind ( this .with(|__s| __s . __allocator_ .clone()) ) , this .with(|__s| __s . __node_ .clone()) , ) } ) ;
} { let __p = this .with(|__s| __s . __allocator_ .clone()) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__P____std_pair_const_int__P___std_allocator_std_pair_const_int__P___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__P____std_pair_const_int__P___std_allocator_std_pair_const_int__P___ { __node_ : Ptr::<std___cpp2rust_hash_node_std_pair_const_int__P__>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<i32>, Value<P>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P____std_pair_const_std_basic_string_char___P___std_allocator_std_pair_const_std_basic_string_char___P____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P____std_pair_const_std_basic_string_char___P___std_allocator_std_pair_const_std_basic_string_char___P___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P____std_pair_const_std_basic_string_char___P___std_allocator_std_pair_const_std_basic_string_char___P____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P____std_pair_const_std_basic_string_char___P___std_allocator_std_pair_const_std_basic_string_char___P____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P____std_pair_const_std_basic_string_char___P___std_allocator_std_pair_const_std_basic_string_char___P___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P____std_pair_const_std_basic_string_char___P___std_allocator_std_pair_const_std_basic_string_char___P____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P____std_pair_const_std_basic_string_char___P___std_allocator_std_pair_const_std_basic_string_char___P____ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P____std_pair_const_std_basic_string_char___P___std_allocator_std_pair_const_std_basic_string_char___P___ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__P___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__P____std_pair_const_int__P___std_allocator_std_pair_const_int__P____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_hash_iterator_std_pair_const_int__P___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__P____std_pair_const_int__P___std_allocator_std_pair_const_int__P___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__P___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__P____std_pair_const_int__P___std_allocator_std_pair_const_int__P____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__P___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__P____std_pair_const_int__P___std_allocator_std_pair_const_int__P____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__P____std_pair_const_int__P___std_allocator_std_pair_const_int__P___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__P___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__P____std_pair_const_int__P___std_allocator_std_pair_const_int__P____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__P___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__P____std_pair_const_int__P___std_allocator_std_pair_const_int__P____ { position : <std___cpp2rust_hash_iterator_std_pair_const_int__P___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__P____std_pair_const_int__P___std_allocator_std_pair_const_int__P___ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(32)]
pub struct std___cpp2rust_tree_link {
    #[offset(0)]
    #[byte_size(8)]
    pub parent: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    #[byte_size(8)]
    pub left: Ptr<std___cpp2rust_tree_link>,
    #[offset(16)]
    #[byte_size(8)]
    pub right: Ptr<std___cpp2rust_tree_link>,
    #[offset(24)]
    pub red: bool,
}
impl std___cpp2rust_tree_link {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tree_link {
    fn default() -> Self {
        {
            std___cpp2rust_tree_link {
                parent: Ptr::<std___cpp2rust_tree_link>::null(),
                left: Ptr::<std___cpp2rust_tree_link>::null(),
                right: Ptr::<std___cpp2rust_tree_link>::null(),
                red: true,
            }
        }
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P__ {
    pub fn constructor_1_1(
        this: Ptr<Self>,
        args_0: LvalueRef<Const<std_piecewise_construct_t>>,
        args_1: RvalueRef<std_tuple_const_char__ref_arr2arr_>,
        args_2: RvalueRef<std_tuple_int_refref__const_char__ref_arr2arr_>,
    ) {
        let args_0 = args_0.const_cast();
        let args_1 = args_1.as_pointer();
        let args_2 = args_2.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        ({
            pair_construct_27(
                field_ptr!(this, value),
                { (*args_0.upgrade().deref()) },
                { (*args_1.upgrade().deref()).clone() },
                {
                    let __v: Value<std_tuple_int_refref__const_char__ref_arr2arr_> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_tuple_int_refref__const_char__ref_arr2arr_::constructor_5(
                        __v.as_pointer(),
                        RvalueRef::bind((args_2).clone()),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
            )
        });
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P__ {}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P__ {}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P__ {
    pub fn constructor_2_2(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<Vec<i8>>,
        args_2: RvalueRef<i32>,
        args_3: Ptr<i8>,
    ) {
        let key = key.as_pointer();
        let args_2 = args_2.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        {
            temporary!(__tmp_0: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer()))
                    .write(key.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
                P::constructor_1(
                    (field_ptr!(this, value)).with(|__p| __p.1.as_pointer()),
                    (args_2.read()),
                    ParameterObject::bind(temporary!(
                        __tmp_0 = Rc::new(RefCell::new({
                            let mut __bytes = (args_3).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        }))
                    )),
                );
            }
        };
    }
}
#[derive(TypeTraits, CppRecord, Destructible)]
#[byte_size(104)]
pub struct std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P__ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(32)]
    #[byte_size(72)]
    pub value: (Value<Vec<i8>>, Value<P>),
}
impl Upcast<std___cpp2rust_tree_link>
    for std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P__
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P__>,
    ) -> Ptr<std___cpp2rust_tree_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P__>
    for std___cpp2rust_tree_link
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tree_link>,
    ) -> Ptr<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P__>(
                offset_of_field!(
                    std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P__,
                    __base
                ),
            )
        })
    }
}
pub fn __cpp2rust_tree_next_28(
    mut link: Ptr<std___cpp2rust_tree_link>,
) -> Ptr<std___cpp2rust_tree_link> {
    if !((link.with(|__s| __s.right.clone())).is_null()) {
        link = link.with(|__s| __s.right.clone());
        'loop_: while !((link.with(|__s| __s.left.clone())).is_null()) {
            link = link.with(|__s| __s.left.clone());
        }
        return link;
    }
    let mut parent: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.parent.clone());
    'loop_: while ({ (link).clone() } == { parent.with(|__s| __s.right.clone()) }) {
        link = (parent).clone();
        parent = parent.with(|__s| __s.parent.clone());
    }
    return if ({ link.with(|__s| __s.right.clone()) } != { (parent).clone() }) {
        (parent).clone()
    } else {
        (link).clone()
    };
}
pub fn __cpp2rust_tree_previous_29(
    mut link: Ptr<std___cpp2rust_tree_link>,
) -> Ptr<std___cpp2rust_tree_link> {
    if (link.with(|__s| __s.red))
        && (((link.with(|__s| __s.parent.clone())).is_null())
            || ({
                link.with(|__s| __s.parent.clone())
                    .with(|__s| __s.parent.clone())
            } == { (link).clone() }))
    {
        return link.with(|__s| __s.right.clone());
    }
    if !((link.with(|__s| __s.left.clone())).is_null()) {
        link = link.with(|__s| __s.left.clone());
        'loop_: while !((link.with(|__s| __s.right.clone())).is_null()) {
            link = link.with(|__s| __s.right.clone());
        }
        return link;
    }
    let mut parent: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.parent.clone());
    'loop_: while ({ (link).clone() } == { parent.with(|__s| __s.left.clone()) }) {
        link = (parent).clone();
        parent = parent.with(|__s| __s.parent.clone());
    }
    return parent;
}
pub fn __cpp2rust_tree_replace_30(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut from: Ptr<std___cpp2rust_tree_link>,
    mut to: Ptr<std___cpp2rust_tree_link>,
) {
    let mut parent: Ptr<std___cpp2rust_tree_link> = from.with(|__s| __s.parent.clone());
    if ({ (parent).clone() } == { (header).clone() }) {
        field!(header, parent).write((to).clone());
    } else if ({ (from).clone() } == { parent.with(|__s| __s.left.clone()) }) {
        field!(parent, left).write((to).clone());
    } else {
        field!(parent, right).write((to).clone());
    }
    if !((to).is_null()) {
        field!(to, parent).write((parent).clone());
    }
}
pub fn __cpp2rust_tree_rotate_left_31(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.right.clone());
    field!(link, right).write(up.with(|__s| __s.left.clone()));
    if !((up.with(|__s| __s.left.clone())).is_null()) {
        field!(up.with(|__s| __s.left.clone()), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_30((header).clone(), (link).clone(), (up).clone()) });
    field!(up, left).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_rotate_right_32(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.left.clone());
    field!(link, left).write(up.with(|__s| __s.right.clone()));
    if !((up.with(|__s| __s.right.clone())).is_null()) {
        field!(up.with(|__s| __s.right.clone()), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_30((header).clone(), (link).clone(), (up).clone()) });
    field!(up, right).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_insert_33(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut parent: Ptr<std___cpp2rust_tree_link>,
    mut left: bool,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    field!(link, parent).write((parent).clone());
    field!(link, left).write(Ptr::<std___cpp2rust_tree_link>::null());
    field!(link, right).write(Ptr::<std___cpp2rust_tree_link>::null());
    field!(link, red).write(true);
    if ({ (parent).clone() } == { (header).clone() }) {
        field!(header, parent).write((link).clone());
        field!(header, left).write((link).clone());
        field!(header, right).write((link).clone());
    } else if left {
        field!(parent, left).write((link).clone());
        if ({ (parent).clone() } == { header.with(|__s| __s.left.clone()) }) {
            field!(header, left).write((link).clone());
        }
    } else {
        field!(parent, right).write((link).clone());
        if ({ (parent).clone() } == { header.with(|__s| __s.right.clone()) }) {
            field!(header, right).write((link).clone());
        }
    }
    'loop_: while ({ (link).clone() } != { header.with(|__s| __s.parent.clone()) })
        && (link.with(|__s| __s.parent.clone()).with(|__s| __s.red))
    {
        parent = link.with(|__s| __s.parent.clone());
        let mut grandparent: Ptr<std___cpp2rust_tree_link> = parent.with(|__s| __s.parent.clone());
        let mut parent_left: bool =
            ({ (parent).clone() } == { grandparent.with(|__s| __s.left.clone()) });
        let mut uncle: Ptr<std___cpp2rust_tree_link> = if parent_left {
            grandparent.with(|__s| __s.right.clone())
        } else {
            grandparent.with(|__s| __s.left.clone())
        };
        if (!((uncle).is_null())) && (uncle.with(|__s| __s.red)) {
            field!(parent, red).write(false);
            field!(uncle, red).write(false);
            field!(grandparent, red).write(true);
            link = (grandparent).clone();
            continue 'loop_;
        }
        if parent_left {
            if ({ (link).clone() } == { parent.with(|__s| __s.right.clone()) }) {
                ({ __cpp2rust_tree_rotate_left_31((header).clone(), (parent).clone()) });
                link = (parent).clone();
                parent = link.with(|__s| __s.parent.clone());
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            ({ __cpp2rust_tree_rotate_right_32((header).clone(), (grandparent).clone()) });
        } else {
            if ({ (link).clone() } == { parent.with(|__s| __s.left.clone()) }) {
                ({ __cpp2rust_tree_rotate_right_32((header).clone(), (parent).clone()) });
                link = (parent).clone();
                parent = link.with(|__s| __s.parent.clone());
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            ({ __cpp2rust_tree_rotate_left_31((header).clone(), (grandparent).clone()) });
        }
    }
    field!(header.with(|__s| __s.parent.clone()), red).write(false);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(Value<Vec<i8>>, Value<P>)> {
        let this = this.const_cast();
        return LvalueRef ::bind ( field_ptr!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P__, __base))) , value) ) ;
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_>
    {
        let this = this.as_pointer();
        let __rhs = ({ __cpp2rust_tree_next_28(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_ {
        let this = this.as_pointer();
        let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_ = (( * this .upgrade().deref() ) ).clone() ;
        let __rhs = ({ __cpp2rust_tree_next_28(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_
{
    type DifferenceType = isize;
    type ValueType = (Value<Vec<i8>>, Value<P>);
    type Pointer = Ptr<(Value<Vec<i8>>, Value<P>)>;
    type Reference = LvalueRef<(Value<Vec<i8>>, Value<P>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_ {
    fn default() -> Self {
        {
            std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_ {
                __link_: Ptr::<std___cpp2rust_tree_link>::null(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<
            Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_>,
        >,
    ) {
        let other = other.const_cast();
        field!(this, __link_).write(other.with(|__s| __s.__link_.clone()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___true_ {}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___true_
{
    type DifferenceType = isize;
    type ValueType = (Value<Vec<i8>>, Value<P>);
    type Pointer = Ptr<(Value<Vec<i8>>, Value<P>)>;
    type Reference = LvalueRef<Const<(Value<Vec<i8>>, Value<P>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub fn operator_ne_34(
    a: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_>,
    >,
    b: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_>,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } != { b.with(|__s| __s.__link_.clone()) });
}
#[derive(TypeTraits, CppRecord, MoveAssignable)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_
{
    #[offset(0)]
    #[byte_size(8)]
    header_: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    compare_: std_less_std_basic_string_char__,
    #[offset(17)]
    #[byte_size(1)]
    allocator_: CxxAllocator<(Value<Vec<i8>>, Value<P>)>,
}
impl std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_std_basic_string_char__ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() ); ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(other.with(|__s| __s . header_ .clone()) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_::__reset ( LvalueRef::bind((other ).clone()) , ) } ) ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<i8> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_::__lower_bound_79_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P__ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_23 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<Vec<i8> >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_char___P_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P__, __base))) , value) ) , ) } ) ).const_cast() ) ;
} fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
left = ( { std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ;
link = if left { link .with(|__s| __s . left .clone()) } else { link .with(|__s| __s . right .clone()) } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone())  }) { return parent ;
} previous = ( { __cpp2rust_tree_previous_29 ( (parent ).clone() , ) } ) ;
} return if ( { std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_::__key ( previous , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_ { let this = this.as_pointer(); let mut left : bool = ( ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_char___P_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_::__key ( (parent ).clone() , ) } ) ).const_cast() ) , ) } ) ) ;
;
;
( { __cpp2rust_tree_insert_33 ( this .with(|__s| __s . header_ .clone()) , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P__ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_char___P_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_ = ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_::lower_bound_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_char___P_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) } ) ;
__return .write ( (Rc::new(RefCell::new(((position ).clone()))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_ { let this = this.as_pointer(); { return { temporary!(__tmp_1: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));((*((*temporary!(__tmp_1, ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_1.as_pointer() , node , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . header_ .clone()) , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) { ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_::__destroy ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . right .clone()) , ) } ) ;
let mut left : Ptr< std___cpp2rust_tree_link > = link .with(|__s| __s . left .clone()) ;
;
;
( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P__, __base))) , ) } ) ;
link = (left ).clone() ;
} } pub fn emplace_44_const_struct_std_piecewise_construct_t_ref_class_std_tuple_const_char__ref_arr2arr__class_std_tuple_int_refref__const_char__ref_arr2arr_ ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_>, Value<bool>) > , args_0: LvalueRef<Const<std_piecewise_construct_t >>, args_1: RvalueRef<std_tuple_const_char__ref_arr2arr_ >, args_2: RvalueRef<std_tuple_int_refref__const_char__ref_arr2arr_ >, ) { let this = this.as_pointer(); let args_0 = args_0.const_cast(); let args_1 = args_1.as_pointer(); let args_2 = args_2.as_pointer(); ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_::__insert_node ( LvalueRef::bind(this.clone()) , __return.clone() , ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_::__new_75_const_struct_std_piecewise_construct_t_ref_class_std_tuple_const_char__ref_arr2arr__class_std_tuple_int_refref__const_char__ref_arr2arr_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , RvalueRef ::bind ( (args_2 ).clone() ) , ) } ) , ) } ) ;
return ;
;
} fn __new_75_const_struct_std_piecewise_construct_t_ref_class_std_tuple_const_char__ref_arr2arr__class_std_tuple_int_refref__const_char__ref_arr2arr_ ( this: LvalueRef<Const<Self>> , args_0: LvalueRef<Const<std_piecewise_construct_t >>, args_1: RvalueRef<std_tuple_const_char__ref_arr2arr_ >, args_2: RvalueRef<std_tuple_int_refref__const_char__ref_arr2arr_ >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P__ > { let this = this.const_cast(); let args_0 = args_0.const_cast(); let args_1 = args_1.as_pointer(); let args_2 = args_2.as_pointer(); return ( { __cpp2rust_new_node_20 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , RvalueRef ::bind ( (args_2 ).clone() ) , ) } ) ;
} fn __new_75_struct_std___cpp2rust_mapped_class_std_basic_string_char__int_const_char__ref_arr3arr ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<Vec<i8> >, args_2: RvalueRef<i32 >, args_3 : Ptr< i8 > , ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); let args_2 = args_2.as_pointer(); return ( { __cpp2rust_new_node_21 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , RvalueRef ::bind ( (args_2 ).clone() ) , (args_3 ).clone() , ) } ) ;
} fn __lower_bound_79_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( ( { std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
this .with(|__s| __s . header_ .clone()) .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_std_basic_string_char___P__value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_std_basic_string_char__,
}
impl std_map_std_basic_string_char___P__value_compare {}
#[derive(TypeTraits, CppRecord, Destructible)]
#[byte_size(24)]
pub struct std_map_std_basic_string_char___P__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P___ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_ , }
impl Upcast<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_> for std_map_std_basic_string_char___P__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P___ {  fn upcast(__p: Ptr< std_map_std_basic_string_char___P__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P___ > ) -> Ptr< std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_map_std_basic_string_char___P__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P___> for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_ {  fn downcast(__p: Ptr< std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_ > ) -> Ptr< std_map_std_basic_string_char___P__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_map_std_basic_string_char___P__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P___>(offset_of_field!(std_map_std_basic_string_char___P__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P___, __base))) } }
impl std_map_std_basic_string_char___P__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P___ { pub  fn constructor_1(this: Ptr<Self>, ) { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_::constructor_1(field_ptr!(this, __base)) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_map_std_basic_string_char___P__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub fn try_emplace_9_int_const_char__ref_arr3arr ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_>, Value<bool>) > , key: RvalueRef<Vec<i8> >, args_1: RvalueRef<i32 >, args_2 : Ptr< i8 > , ) { let this = this.as_pointer(); let key = key.as_pointer(); let args_1 = args_1.as_pointer(); ( { std_map_std_basic_string_char___P__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P___::__try_emplace_12_class_std_basic_string_char__int_const_char__ref_arr3arr ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( (key ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , (args_2 ).clone() , ) } ) ;
return ;
;
} fn __try_emplace_12_class_std_basic_string_char__int_const_char__ref_arr3arr ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_>, Value<bool>) > , key: RvalueRef<Vec<i8> >, args_1: RvalueRef<i32 >, args_2 : Ptr< i8 > , ) { let this = this.as_pointer(); let key = key.as_pointer(); let args_1 = args_1.as_pointer(); let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_::lower_bound_58 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_2: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new((( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , ( { temporary!(__tmp_2 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_::__new_75_struct_std___cpp2rust_mapped_class_std_basic_string_char__int_const_char__ref_arr3arr ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_2.as_pointer() ) , RvalueRef ::bind ( (key ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , (args_2 ).clone() , ) } ) , ) } ) ))), Rc::new(RefCell::new((true )))) } ) ;
return ;
;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(32)]
pub struct itimerspec {
    #[offset(0)]
    #[byte_size(16)]
    pub it_interval: libcc2rs::Timespec,
    #[offset(16)]
    #[byte_size(16)]
    pub it_value: libcc2rs::Timespec,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct sigval {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl sigval {
    pub fn sival_int(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn sival_ptr(this: Ptr<Self>) -> Ptr<AnyPtr> {
        this.reinterpret_cast()
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_hash_int_ {}
impl std_hash_int_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut value: i32) -> usize {
        let this = this.const_cast();
        return (value as usize);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_hash_link {
    #[offset(0)]
    #[byte_size(8)]
    pub next: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_link {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_hash_link {
    fn default() -> Self {
        {
            std___cpp2rust_hash_link {
                next: Ptr::<std___cpp2rust_hash_link>::null(),
            }
        }
    }
}
impl std___cpp2rust_hash_node_std_pair_const_int__P__ {}
impl std___cpp2rust_hash_node_std_pair_const_int__P__ {}
impl std___cpp2rust_hash_node_std_pair_const_int__P__ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<i32>,
        args_2: RvalueRef<i32>,
        args_3: Ptr<i8>,
    ) {
        let key = key.as_pointer();
        let args_2 = args_2.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        {
            temporary!(__tmp_3: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write((key.read()));
                P::constructor_1(
                    (field_ptr!(this, value)).with(|__p| __p.1.as_pointer()),
                    (args_2.read()),
                    ParameterObject::bind(temporary!(
                        __tmp_3 = Rc::new(RefCell::new({
                            let mut __bytes = (args_3).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        }))
                    )),
                );
            }
        };
    }
}
#[derive(TypeTraits, CppRecord, Destructible)]
#[byte_size(64)]
pub struct std___cpp2rust_hash_node_std_pair_const_int__P__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_hash_link,
    #[offset(8)]
    pub code: usize,
    #[offset(16)]
    #[byte_size(48)]
    pub value: (Value<i32>, Value<P>),
}
impl Upcast<std___cpp2rust_hash_link> for std___cpp2rust_hash_node_std_pair_const_int__P__ {
    fn upcast(
        __p: Ptr<std___cpp2rust_hash_node_std_pair_const_int__P__>,
    ) -> Ptr<std___cpp2rust_hash_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_hash_node_std_pair_const_int__P__> for std___cpp2rust_hash_link {
    fn downcast(
        __p: Ptr<std___cpp2rust_hash_link>,
    ) -> Ptr<std___cpp2rust_hash_node_std_pair_const_int__P__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__P__>(offset_of_field!(
                std___cpp2rust_hash_node_std_pair_const_int__P__,
                __base
            ))
        })
    }
}
pub fn __cpp2rust_next_bucket_count_35(mut n: usize) -> usize {
    if (n < 14_usize) {
        return (({
            let __idx0 = (n) as usize;
            small_36.with(|rc| rc.borrow()[__idx0])
        }) as usize);
    }
    let mut count: usize = (::std::mem::size_of::<[u32; 239]>() as usize)
        .wrapping_div((::std::mem::size_of::<u32>() as usize));
    let mut first: usize = 0_usize;
    'loop_: while (count > 0_usize) {
        let mut half: usize = (count).wrapping_div(2_usize);
        if ((({
            let __idx0 = ((first).wrapping_add(half)) as usize;
            primes_37.with(|rc| rc.borrow()[__idx0])
        }) as usize)
            < n)
        {
            first = { (first).wrapping_add((half).wrapping_add(1_usize)) };
            count = { (count).wrapping_sub((half).wrapping_add(1_usize)) };
        } else {
            count = half;
        }
    }
    return if (first
        < (::std::mem::size_of::<[u32; 239]>() as usize)
            .wrapping_div((::std::mem::size_of::<u32>() as usize)))
    {
        (({
            let __idx0 = (first) as usize;
            primes_37.with(|rc| rc.borrow()[__idx0])
        }) as usize)
    } else {
        (n | 1_usize)
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_int__P___false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_iterator_std_pair_const_int__P___false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_hash_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(Value<i32>, Value<P>)> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__P__>(
                    offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__P__, __base),
                )
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_hash_iterator_std_pair_const_int__P___false_> {
        let this = this.as_pointer();
        field!(this, __link_).write(
            this.with(|__s| __s.__link_.clone())
                .with(|__s| __s.next.clone()),
        );
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_hash_iterator_std_pair_const_int__P___false_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_hash_iterator_std_pair_const_int__P___false_ =
            (*this.upgrade().deref()).clone();
        field!(this, __link_).write(
            this.with(|__s| __s.__link_.clone())
                .with(|__s| __s.next.clone()),
        );
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_int__P___false_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<P>);
    type Pointer = Ptr<(Value<i32>, Value<P>)>;
    type Reference = LvalueRef<(Value<i32>, Value<P>)>;
    type IteratorCategory = ForwardIteratorTag;
}
impl Default for std___cpp2rust_hash_iterator_std_pair_const_int__P___false_ {
    fn default() -> Self {
        {
            std___cpp2rust_hash_iterator_std_pair_const_int__P___false_ {
                __link_: Ptr::<std___cpp2rust_hash_link>::null(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_int__P___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_iterator_std_pair_const_int__P___true_ {}
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_int__P___true_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<P>);
    type Pointer = Ptr<(Value<i32>, Value<P>)>;
    type Reference = LvalueRef<Const<(Value<i32>, Value<P>)>>;
    type IteratorCategory = ForwardIteratorTag;
}
pub fn operator_ne_38(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_int__P___false_>>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_int__P___false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } != { b.with(|__s| __s.__link_.clone()) });
}
#[derive(TypeTraits, CppRecord, MoveAssignable)]
#[byte_size(56)]
pub struct std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_
{
    #[offset(0)]
    #[byte_size(8)]
    head_: Ptr<std___cpp2rust_hash_link>,
    #[offset(8)]
    #[byte_size(8)]
    buckets_: Ptr<Ptr<std___cpp2rust_hash_link>>,
    #[offset(16)]
    bucket_count_: usize,
    #[offset(24)]
    size_: usize,
    #[offset(32)]
    max_load_factor_: f32,
    #[offset(40)]
    next_resize_: usize,
    #[offset(48)]
    #[byte_size(1)]
    hash_: std_hash_int_,
    #[offset(49)]
    #[byte_size(1)]
    equal_: std_equal_to_int_,
    #[offset(50)]
    #[byte_size(1)]
    allocator_: CxxAllocator<(Value<i32>, Value<P>)>,
}
impl std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_ { pub  fn constructor_1(this: Ptr<Self>, mut buckets: usize , hash: LvalueRef<Const<std_hash_int_ >>, equal: LvalueRef<Const<std_equal_to_int_ >>, allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<P>)> >>, ) { let hash = hash.const_cast(); let equal = equal.const_cast(); let allocator = allocator.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(hash.read() ); field!(this, equal_).write(equal.read() ); field!(this, allocator_).write(Default::default() ); ( { std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_::__reset ( LvalueRef::bind(this.clone()) , 1_usize , ) } ) ;
( { std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_::__reset ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , buckets , ) } ) , ) } ) ;
} pub  fn constructor_15(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_ >, ) { let other = other.as_pointer(); field!(this, head_).write(other.with(|__s| __s . head_ .clone()) ); field!(this, buckets_).write(other.with(|__s| __s . buckets_ .clone()) ); field!(this, bucket_count_).write(other.with(|__s| __s . bucket_count_ ) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, max_load_factor_).write(other.with(|__s| __s . max_load_factor_ ) ); field!(this, next_resize_).write(other.with(|__s| __s . next_resize_ ) ); field!(this, hash_).write(other.with(|__s| __s . hash_ ) ); field!(this, equal_).write(other.with(|__s| __s . equal_ ) ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ;
field!(other, head_) .write( __rhs ) ;
field!(other, buckets_) .write( Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ) ;
field!(other, size_) .write( 0_usize ) ;
field!(other, next_resize_) .write( 0_usize ) ;
( { std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) } ) ;
} pub fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__P___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__P___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__P___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__P___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__P___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__P___false_::constructor_2(__v.as_pointer(), Ptr::<std___cpp2rust_hash_link>::null() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_::__destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_::__reset ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . bucket_count_ ) , ) } ) ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__P__ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_24 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); swap((field_ptr!(this , head_) ).bind_lvalue(), (field_ptr!(other , head_) ).bind_lvalue()) ;
swap((field_ptr!(this , buckets_) ).bind_lvalue(), (field_ptr!(other , buckets_) ).bind_lvalue()) ;
swap(((field_ptr!(this , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , max_load_factor_) ).bind_lvalue(), (field_ptr!(other , max_load_factor_) ).bind_lvalue()) ;
swap(((field_ptr!(this , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , hash_) ).bind_lvalue(), (field_ptr!(other , hash_) ).bind_lvalue()) ;
swap((field_ptr!(this , equal_) ).bind_lvalue(), (field_ptr!(other , equal_) ).bind_lvalue()) ;
} fn __key ( mut link : Ptr< std___cpp2rust_hash_link > , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__P_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__P__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__P__, __base))) , value) ) , ) } ) ).const_cast() ) ;
} fn __bucket ( this: LvalueRef<Const<Self>> , mut link : Ptr< std___cpp2rust_hash_link > , ) -> usize { let this = this.const_cast(); return ( (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__P__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__P__, __base))) .with(|__s| __s . code ) ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) ;
} fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this = this.as_pointer(); let mut count : usize = ( { __cpp2rust_next_bucket_count_35 ( n , ) } ) ;
;
;
if ( n != 0_usize ) { field!(this , next_resize_) .write( ( ( ( ( count as f64 ) * ( this .with(|__s| __s . max_load_factor_ ) as f64 ) ) ) as usize ) ) ;
} return count ;
} fn __grow ( this: LvalueRef<Self> , mut n : usize , ) { let this = this.as_pointer(); if ( ( this .with(|__s| __s . size_ ) ) . wrapping_add ( n ) <= this .with(|__s| __s . next_resize_ ) ) { ;
return ;
;
} let mut size : usize = ( this .with(|__s| __s . size_ ) ) . wrapping_add ( n ) ;
;
;
if ( ( this .with(|__s| __s . next_resize_ ) == 0_usize ) ) && ( ( size < 11_usize ) ) { size = 11_usize ;
} let mut needed : f64 = ( ( size as f64 ) / ( this .with(|__s| __s . max_load_factor_ ) as f64 ) ) ;
;
;
if ( needed >= ( this .with(|__s| __s . bucket_count_ ) as f64 ) ) { let mut count : usize = ( ( needed as usize ) ) . wrapping_add ( 1_usize ) ;
;
;
if ( count < ( this .with(|__s| __s . bucket_count_ ) ) . wrapping_mul ( 2_usize ) ) { count = ( this .with(|__s| __s . bucket_count_ ) ) . wrapping_mul ( 2_usize ) ;
} ( { std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_::__rehash ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , count , ) } ) , ) } ) ;
} else { field!(this , next_resize_) .write( ( ( ( ( this .with(|__s| __s . bucket_count_ ) as f64 ) * ( this .with(|__s| __s . max_load_factor_ ) as f64 ) ) ) as usize ) ) ;
} } fn __attach ( this: LvalueRef<Self> , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__P__ > , mut code : usize , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__P___false_ { let this = this.as_pointer(); { ( { std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_::__grow ( LvalueRef::bind(this.clone()) , 1_usize , ) } ) ;
field!(node , code) .write( code ) ;
( { std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_::__link_first ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ( code ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) , ) } ) ;
} field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__P___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__P___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __link_first ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_hash_link > , mut bucket : usize , ) { let this = this.as_pointer(); if ! ( ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() ) { field!(link , next) .write( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) .with(|__s| __s . next .clone()) ) ;
field!(( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) , next) .write( (link ).clone() ) ;
;
return ;
;
} field!(link , next) .write( this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ) ;
field!(this .with(|__s| __s . head_ .clone()) , next) .write( (link ).clone() ) ;
if ! ( ( link .with(|__s| __s . next .clone()) ).is_null() ) { elem!(this .with(|__s| __s . buckets_ .clone()) , ( { std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_::__bucket ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . next .clone()) , ) } ) ) .write( (link ).clone() ) ;
} elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .write( this .with(|__s| __s . head_ .clone()) ) ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_std_pair_const_int__P___false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__P__ > , ) { let this = this.as_pointer(); let mut code : usize = ( { std_hash_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , hash_) ) , ((( { std___cpp2rust_key_of_map_int__P_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast().read()) , ) } ) ;
;
;
{ { let mut found : Ptr< std___cpp2rust_hash_node_std_pair_const_int__P__ > = ( { std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_::__find_82_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__P_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , code , ) } ) ;
;
;
if ! ( found ).is_null() { ( { std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) } ) ;
__return .write ( (Rc::new(RefCell::new(({ let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__P___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__P___false_::constructor_2(__v.as_pointer(), (found ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} } __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_::__attach ( LvalueRef::bind(this.clone()) , (node ).clone() , code , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
field!(this .with(|__s| __s . head_ .clone()) , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
( { std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) } ) ;
let mut previous : Ptr< std___cpp2rust_hash_link > = Ptr::<std___cpp2rust_hash_link>::null() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = link .with(|__s| __s . next .clone()) ;
;
;
let mut bucket : usize = ( { std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) } ) ;
;
;
{ ( { std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_::__link_first ( LvalueRef::bind(this.clone()) , (link ).clone() , bucket , ) } ) ;
} previous = (link ).clone() ;
previous_bucket = bucket ;
link = (next ).clone() ;
} } fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); if ( ( count != this .with(|__s| __s . bucket_count_ ) ) ) || ( ( this .with(|__s| __s . buckets_ .clone()) ).is_null() ) { this .with(|__s| __s . buckets_ .clone()) .delete() ;
field!(this , buckets_) .write( Ptr::alloc_array((0..count ).map(|_| Ptr::<std___cpp2rust_hash_link>::null()).collect::<Box<[Ptr< std___cpp2rust_hash_link > ]>>()) ) ;
field!(this , bucket_count_) .write( count ) ;
} { let mut i : usize = 0_usize ;
;
;
'loop_: while ( i < count ) { 'for_body: { elem!(this .with(|__s| __s . buckets_ .clone()) , i ) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} i . prefix_inc () ;
} } } fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . head_ .clone()) , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
field!(this , size_) .write( 0_usize ) ;
( { std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) } ) ;
} fn __destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = link .with(|__s| __s . next .clone()) ;
;
;
( { std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__P__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__P__, __base))) , ) } ) ;
link = (next ).clone() ;
} field!(this .with(|__s| __s . head_ .clone()) , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} fn __new_69_struct_std___cpp2rust_mapped_int_int_const_char__ref_arr2arr ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<i32 >, args_2: RvalueRef<i32 >, args_3 : Ptr< i8 > , ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_int__P__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); let args_2 = args_2.as_pointer(); return ( { __cpp2rust_new_node_22 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , RvalueRef ::bind ( (args_2 ).clone() ) , (args_3 ).clone() , ) } ) ;
} fn __find_82_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, mut code : usize , ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_int__P__ > { let this = this.const_cast(); let key = key.const_cast(); let mut bucket : usize = ( code ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) ;
;
;
if ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() { return Ptr::<std___cpp2rust_hash_node_std_pair_const_int__P__>::null() ;
} let mut link : Ptr< std___cpp2rust_hash_link > = ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && ( ({ ( { std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) } )  } == { bucket  }) ) { let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__P__ > = (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__P__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__P__, __base))) ;
;
;
if ( ({ node .with(|__s| __s . code )  } == { code  }) ) && ( ( { std_equal_to_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ) { return node ;
} link = link .with(|__s| __s . next .clone()) ;
} return Ptr::<std___cpp2rust_hash_node_std_pair_const_int__P__>::null() ;
} }
impl Destructible for std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_::__destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
this .with(|__s| __s . buckets_ .clone()) .delete() ;
this .with(|__s| __s . head_ .clone()) .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
libcc2rs::shared_static!(
    static small_36: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        1_u32, 2_u32, 2_u32, 3_u32, 5_u32, 5_u32, 7_u32, 7_u32, 11_u32, 11_u32, 11_u32, 11_u32,
        13_u32, 13_u32,
    ])));
);
libcc2rs::shared_static!(
    static primes_37: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        17_u32,
        19_u32,
        23_u32,
        29_u32,
        31_u32,
        37_u32,
        41_u32,
        43_u32,
        47_u32,
        53_u32,
        59_u32,
        61_u32,
        67_u32,
        71_u32,
        73_u32,
        79_u32,
        83_u32,
        89_u32,
        97_u32,
        103_u32,
        109_u32,
        113_u32,
        127_u32,
        137_u32,
        139_u32,
        149_u32,
        157_u32,
        167_u32,
        179_u32,
        193_u32,
        199_u32,
        211_u32,
        227_u32,
        241_u32,
        257_u32,
        277_u32,
        293_u32,
        313_u32,
        337_u32,
        359_u32,
        383_u32,
        409_u32,
        439_u32,
        467_u32,
        503_u32,
        541_u32,
        577_u32,
        619_u32,
        661_u32,
        709_u32,
        761_u32,
        823_u32,
        887_u32,
        953_u32,
        1031_u32,
        1109_u32,
        1193_u32,
        1289_u32,
        1381_u32,
        1493_u32,
        1613_u32,
        1741_u32,
        1879_u32,
        2029_u32,
        2179_u32,
        2357_u32,
        2549_u32,
        2753_u32,
        2971_u32,
        3209_u32,
        3469_u32,
        3739_u32,
        4027_u32,
        4349_u32,
        4703_u32,
        5087_u32,
        5503_u32,
        5953_u32,
        6427_u32,
        6949_u32,
        7517_u32,
        8123_u32,
        8783_u32,
        9497_u32,
        10273_u32,
        11113_u32,
        12011_u32,
        12983_u32,
        14033_u32,
        15173_u32,
        16411_u32,
        17749_u32,
        19183_u32,
        20753_u32,
        22447_u32,
        24281_u32,
        26267_u32,
        28411_u32,
        30727_u32,
        33223_u32,
        35933_u32,
        38873_u32,
        42043_u32,
        45481_u32,
        49201_u32,
        53201_u32,
        57557_u32,
        62233_u32,
        67307_u32,
        72817_u32,
        78779_u32,
        85229_u32,
        92203_u32,
        99733_u32,
        107897_u32,
        116731_u32,
        126271_u32,
        136607_u32,
        147793_u32,
        159871_u32,
        172933_u32,
        187091_u32,
        202409_u32,
        218971_u32,
        236897_u32,
        256279_u32,
        277261_u32,
        299951_u32,
        324503_u32,
        351061_u32,
        379787_u32,
        410857_u32,
        444487_u32,
        480881_u32,
        520241_u32,
        562841_u32,
        608903_u32,
        658753_u32,
        712697_u32,
        771049_u32,
        834181_u32,
        902483_u32,
        976369_u32,
        1056323_u32,
        1142821_u32,
        1236397_u32,
        1337629_u32,
        1447153_u32,
        1565659_u32,
        1693859_u32,
        1832561_u32,
        1982627_u32,
        2144977_u32,
        2320627_u32,
        2510653_u32,
        2716249_u32,
        2938679_u32,
        3179303_u32,
        3439651_u32,
        3721303_u32,
        4026031_u32,
        4355707_u32,
        4712381_u32,
        5098259_u32,
        5515729_u32,
        5967347_u32,
        6456007_u32,
        6984629_u32,
        7556579_u32,
        8175383_u32,
        8844859_u32,
        9569143_u32,
        10352717_u32,
        11200489_u32,
        12117689_u32,
        13109983_u32,
        14183539_u32,
        15345007_u32,
        16601593_u32,
        17961079_u32,
        19431899_u32,
        21023161_u32,
        22744717_u32,
        24607243_u32,
        26622317_u32,
        28802401_u32,
        31160981_u32,
        33712729_u32,
        36473443_u32,
        39460231_u32,
        42691603_u32,
        46187573_u32,
        49969847_u32,
        54061849_u32,
        58488943_u32,
        63278561_u32,
        68460391_u32,
        74066549_u32,
        80131819_u32,
        86693767_u32,
        93793069_u32,
        101473717_u32,
        109783337_u32,
        118773397_u32,
        128499677_u32,
        139022417_u32,
        150406843_u32,
        162723577_u32,
        176048909_u32,
        190465427_u32,
        206062531_u32,
        222936881_u32,
        241193053_u32,
        260944219_u32,
        282312799_u32,
        305431229_u32,
        330442829_u32,
        357502601_u32,
        386778277_u32,
        418451333_u32,
        452718089_u32,
        489790921_u32,
        529899637_u32,
        573292817_u32,
        620239453_u32,
        671030513_u32,
        725980837_u32,
        785430967_u32,
        849749479_u32,
        919334987_u32,
        994618837_u32,
        1076067617_u32,
        1164186217_u32,
        1259520799_u32,
        1362662261_u32,
        1474249943_u32,
        1594975441_u32,
        1725587117_u32,
        1866894511_u32,
    ])));
);
#[derive(TypeTraits, CppRecord, Destructible)]
#[byte_size(56)]
pub struct std_unordered_map_int__P__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P___ { #[offset(0)] #[byte_size(56)] pub __base : std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_ , }
impl Upcast<std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_> for std_unordered_map_int__P__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P___ {  fn upcast(__p: Ptr< std_unordered_map_int__P__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P___ > ) -> Ptr< std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_unordered_map_int__P__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P___> for std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_ {  fn downcast(__p: Ptr< std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_ > ) -> Ptr< std_unordered_map_int__P__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_unordered_map_int__P__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P___>(offset_of_field!(std_unordered_map_int__P__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P___, __base))) } }
impl std_unordered_map_int__P__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P___ { pub  fn constructor_1(this: Ptr<Self>, ) { { temporary!(__tmp_4: Value<std_hash_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_5: Value<std_equal_to_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_6: Value<CxxAllocator<(Value<i32>, Value<P>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_::constructor_1(field_ptr!(this, __base), 0_usize , LvalueRef::bind(temporary!(__tmp_4 = Rc::new(RefCell::new(<std_hash_int_ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_5 = Rc::new(RefCell::new(<std_equal_to_int_ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_6 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) } ;
} pub fn at_4 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> LvalueRef<P > { let this = this.as_pointer(); let key = key.const_cast(); let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__P__ > = ( { std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_::__find_82_int ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ( { std_hash_int_ :: operator_call ( LvalueRef::bind(field_ptr!(field_ptr!(this , __base) , hash_) ) , (key.read()) , ) } ) , ) } ) ;
;
;
if ( node ).is_null() { std::process::abort() ;
} return LvalueRef ::bind ( ((*node .upgrade().deref()) . value ).1 .as_pointer() ) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_unordered_map_int__P__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_::constructor_15(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub fn try_emplace_8_int_const_char__ref_arr2arr ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_std_pair_const_int__P___false_>, Value<bool>) > , key: RvalueRef<i32 >, args_1: RvalueRef<i32 >, args_2 : Ptr< i8 > , ) { let this = this.as_pointer(); let key = key.as_pointer(); let args_1 = args_1.as_pointer(); let mut code : usize = ( { std_hash_int_ :: operator_call ( LvalueRef::bind(field_ptr!(field_ptr!(this , __base) , hash_) ) , (key.read()) , ) } ) ;
;
;
{ let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__P__ > = ( { std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_::__find_82_int ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , code , ) } ) ;
;
;
if ! ( node ).is_null() { __return .write ( (Rc::new(RefCell::new(({ let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__P___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__P___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} } __return .write ( { temporary!(__tmp_7: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new((( { std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , ( { temporary!(__tmp_7 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_::__new_69_struct_std___cpp2rust_mapped_int_int_const_char__ref_arr2arr ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_7.as_pointer() ) , RvalueRef ::bind ( (key ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , (args_2 ).clone() , ) } ) , code , ) } ) ))), Rc::new(RefCell::new((true )))) } ) ;
return ;
;
} }
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(40)]
pub struct P {
    #[offset(0)]
    pub a: i32,
    #[offset(8)]
    #[byte_size(32)]
    pub b: Vec<i8>,
}
impl P {
    pub fn constructor_1(this: Ptr<Self>, mut a: i32, b: ParameterObject<Vec<i8>>) {
        let b = b.as_pointer();
        field!(this, a).write(a);
        field!(this, b).write((*b.upgrade().deref()).clone());
    }
}
impl Destructible for P {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        printf!(b"~%d ", this.with(|__s| __s.a));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, b)));
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(p, ((Value<i32>, Value<P>)), |p| {
        temporary!(__tmp_8: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_9: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            pair_construct_39(
                p.clone(),
                piecewise_construct_0.with(|rc| *rc.borrow()),
                ({
                    temporary!(__tmp_8 = Rc::new(RefCell::new(1)));
                    forward_as_tuple_17(RvalueRef::bind(__tmp_8.as_pointer()))
                }),
                ({
                    temporary!(__tmp_9 = Rc::new(RefCell::new(2)));
                    forward_as_tuple_18(
                        RvalueRef::bind(__tmp_9.as_pointer()),
                        Ptr::<i8>::from_string_literal(b"x"),
                    )
                }),
            )
        })
    });
    printf!(
        b"%d %d %s\n",
        (*(*p.borrow()).0.borrow()),
        { (*(*p.borrow()).1.borrow()).a },
        ({ field_ref!((*p.borrow()).1.as_pointer(), b).decay() })
    );
    object!(m, std_map_std_basic_string_char___P__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P___::constructor_1());
    {
        temporary!(__tmp_10: Value<std_tuple_const_char__ref_arr2arr_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_12: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_11: Value<std_tuple_int_refref__const_char__ref_arr2arr_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<(
                Value<
                    std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_,
                >,
                Value<bool>,
            )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            ({
                temporary!(
                    __tmp_10 = Rc::new(RefCell::new(
                        ({ forward_as_tuple_19(Ptr::<i8>::from_string_literal(b"k"),) })
                    ))
                );
                temporary!(
                    __tmp_11 = Rc::new(RefCell::new(
                        ({
                            temporary!(__tmp_12 = Rc::new(RefCell::new(3)));
                            forward_as_tuple_18(
                                RvalueRef::bind(__tmp_12.as_pointer()),
                                Ptr::<i8>::from_string_literal(b"y"),
                            )
                        })
                    ))
                );
                std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_::emplace_44_const_struct_std_piecewise_construct_t_ref_class_std_tuple_const_char__ref_arr2arr__class_std_tuple_int_refref__const_char__ref_arr2arr_ ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , __v.as_pointer() , LvalueRef ::bind ( piecewise_construct_0.with(|v| v.as_pointer()) ) , RvalueRef ::bind ( __tmp_10.as_pointer() ) , RvalueRef ::bind ( __tmp_11.as_pointer() ) , )
            });
        }
    };
    {
        temporary!(__tmp_13: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_14: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<(
                Value<
                    std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_,
                >,
                Value<bool>,
            )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            ({
                temporary!(
                    __tmp_13 = Rc::new(RefCell::new({
                        let mut __bytes = (Ptr::<i8>::from_string_literal(b"z")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                );
                temporary!(__tmp_14 = Rc::new(RefCell::new(4)));
                std_map_std_basic_string_char___P__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P___::try_emplace_9_int_const_char__ref_arr3arr ( LvalueRef::bind(m .as_pointer() ) , __v.as_pointer() , RvalueRef ::bind ( __tmp_13.as_pointer() ) , RvalueRef ::bind ( __tmp_14.as_pointer() ) , Ptr::<i8 >::from_string_literal(b"zz" ) , )
            });
        }
    };
    {
        temporary!(__tmp_15: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_16: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<(
                Value<
                    std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_,
                >,
                Value<bool>,
            )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            ({
                temporary!(
                    __tmp_15 = Rc::new(RefCell::new({
                        let mut __bytes = (Ptr::<i8>::from_string_literal(b"z")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                );
                temporary!(__tmp_16 = Rc::new(RefCell::new(5)));
                std_map_std_basic_string_char___P__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P___::try_emplace_9_int_const_char__ref_arr3arr ( LvalueRef::bind(m .as_pointer() ) , __v.as_pointer() , RvalueRef ::bind ( __tmp_15.as_pointer() ) , RvalueRef ::bind ( __tmp_16.as_pointer() ) , Ptr::<i8 >::from_string_literal(b"zz" ) , )
            });
        }
    };
    {
        let __begin1: Value<
            std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_,
        > = Rc::new(RefCell::new(
            ({
                std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_::begin_18 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , )
            }),
        ));
        let __end1: Value<
            std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_,
        > = Rc::new(RefCell::new(
            ({
                std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_::end_21 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , )
            }),
        ));
        'loop_: while ({
            operator_ne_34(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        }) {
            'for_body: {
                let __decomp_40 : Ptr< (Value<Vec<i8>>, Value<P>) > = (( { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_ :: operator_deref ( LvalueRef::bind(__begin1 .as_pointer() ) , ) } ) ).as_pointer() ;
                let k: Ptr<Vec<i8>> = ({
                    (*__decomp_40.upgrade().deref())
                        .get_value::<0>()
                        .as_pointer()
                });
                let v: Ptr<P> = ({
                    (*__decomp_40.upgrade().deref())
                        .get_value::<1>()
                        .as_pointer()
                });
                printf!(b"%s %d ", (k.decay()), { (*v.upgrade().deref()).a });
            }
            std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_ :: operator_inc_6 ( LvalueRef::bind(__begin1 .as_pointer() ) , ) ;
        }
    }
    printf!(b"\n");
    object!(q, ((Value<Vec<i8>>, Value<i32>)), |q| {
        temporary!(__tmp_17: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_18: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_19: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            pair_construct_41(
                q.clone(),
                piecewise_construct_0.with(|rc| *rc.borrow()),
                ({
                    temporary!(__tmp_17 = Rc::new(RefCell::new(3)));
                    temporary!(__tmp_18 = Rc::new(RefCell::new(('c' as i8))));
                    make_tuple_15(
                        RvalueRef::bind(__tmp_17.as_pointer()),
                        RvalueRef::bind(__tmp_18.as_pointer()),
                    )
                }),
                ({
                    temporary!(__tmp_19 = Rc::new(RefCell::new(9)));
                    make_tuple_16(RvalueRef::bind(__tmp_19.as_pointer()))
                }),
            )
        })
    });
    printf!(
        b"%s %d\n",
        ({ (*q.borrow()).0.decay() }),
        (*(*q.borrow()).1.borrow())
    );
    object!(u, std_unordered_map_int__P__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P___::constructor_1());
    {
        temporary!(__tmp_20: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_21: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<(
                Value<std___cpp2rust_hash_iterator_std_pair_const_int__P___false_>,
                Value<bool>,
            )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            ({
                temporary!(__tmp_20 = Rc::new(RefCell::new(1)));
                temporary!(__tmp_21 = Rc::new(RefCell::new(7)));
                std_unordered_map_int__P__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P___::try_emplace_8_int_const_char__ref_arr2arr ( LvalueRef::bind(u .as_pointer() ) , __v.as_pointer() , RvalueRef ::bind ( __tmp_20.as_pointer() ) , RvalueRef ::bind ( __tmp_21.as_pointer() ) , Ptr::<i8 >::from_string_literal(b"a" ) , )
            });
        }
    };
    {
        temporary!(__tmp_22: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!( b"%d\n" , (( { temporary!(__tmp_22 = Rc::new(RefCell::new(1 ))); std_unordered_map_int__P__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P___::at_4 ( LvalueRef::bind(u .as_pointer() ) , LvalueRef ::bind ( __tmp_22.as_pointer() ) , ) } ) ).as_pointer().with(|__s| __s . a ) )
    };
    0
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct cpp2rust_library_pair_indexes_0_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct cpp2rust_library_pair_indexes_0__1_ {}
pub fn pair_piecewise_42(
    __return: Ptr<(Value<Vec<i8>>, Value<P>)>,
    first: LvalueRef<std_tuple_const_char__ref_arr2arr_>,
    second: LvalueRef<std_tuple_int_refref__const_char__ref_arr2arr_>,
    mut _a2: cpp2rust_library_pair_indexes_0_,
    mut _a3: cpp2rust_library_pair_indexes_0__1_,
) {
    let first = first.as_pointer();
    let second = second.as_pointer();
    {
        temporary!(__tmp_23: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            ((__return.clone()).with(|__p| __p.0.as_pointer())).write({
                let mut __bytes = ({ get_11(LvalueRef::bind((first).clone())) }).to_c_bytes();
                __bytes.push(0);
                __bytes
            });
            P::constructor_1(
                (__return.clone()).with(|__p| __p.1.as_pointer()),
                (({ get_9(LvalueRef::bind((second).clone())) })
                    .as_pointer()
                    .read()),
                ParameterObject::bind(temporary!(
                    __tmp_23 = Rc::new(RefCell::new({
                        let mut __bytes =
                            ({ get_10(LvalueRef::bind((second).clone())) }).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                )),
            );
        }
    };
    return;
}
pub fn pair_piecewise_43(
    __return: Ptr<(Value<i32>, Value<P>)>,
    first: LvalueRef<std_tuple_int_refref_>,
    second: LvalueRef<std_tuple_int_refref__const_char__ref_arr2arr_>,
    mut _a2: cpp2rust_library_pair_indexes_0_,
    mut _a3: cpp2rust_library_pair_indexes_0__1_,
) {
    let first = first.as_pointer();
    let second = second.as_pointer();
    {
        temporary!(__tmp_24: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            ((__return.clone()).with(|__p| __p.0.as_pointer())).write(
                (({ get_8(LvalueRef::bind((first).clone())) })
                    .as_pointer()
                    .read()),
            );
            P::constructor_1(
                (__return.clone()).with(|__p| __p.1.as_pointer()),
                (({ get_9(LvalueRef::bind((second).clone())) })
                    .as_pointer()
                    .read()),
                ParameterObject::bind(temporary!(
                    __tmp_24 = Rc::new(RefCell::new({
                        let mut __bytes =
                            ({ get_10(LvalueRef::bind((second).clone())) }).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                )),
            );
        }
    };
    return;
}
pub fn pair_piecewise_44(
    __return: Ptr<(Value<Vec<i8>>, Value<i32>)>,
    first: LvalueRef<std_tuple_int__char_>,
    second: LvalueRef<std_tuple_int_>,
    mut _a2: cpp2rust_library_pair_indexes_0__1_,
    mut _a3: cpp2rust_library_pair_indexes_0_,
) {
    let first = first.as_pointer();
    let second = second.as_pointer();
    {
        ((__return.clone()).with(|__p| __p.0.as_pointer())).write({
            let mut __tmp_25 = {
                ((({ get_12(LvalueRef::bind((first).clone())) })
                    .as_pointer()
                    .read()) as usize)
            };
            vec![
                (({ get_13(LvalueRef::bind((first).clone()),) })
                    .as_pointer()
                    .read());
                (__tmp_25) as usize
            ]
            .iter()
            .cloned()
            .chain(std::iter::once(0))
            .collect::<Vec<_>>()
        });
        ((__return.clone()).with(|__p| __p.1.as_pointer())).write(
            (({ get_14(LvalueRef::bind((second).clone())) })
                .as_pointer()
                .read()),
        );
    };
    return;
}
pub fn pair_construct_27(
    __return: Ptr<(Value<Vec<i8>>, Value<P>)>,
    mut _a0: std_piecewise_construct_t,
    first: std_tuple_const_char__ref_arr2arr_,
    second: std_tuple_int_refref__const_char__ref_arr2arr_,
) {
    let first: Value<std_tuple_const_char__ref_arr2arr_> = Rc::new(RefCell::new(first));
    let second: Value<std_tuple_int_refref__const_char__ref_arr2arr_> =
        Rc::new(RefCell::new(second));
    ({
        pair_piecewise_42(
            __return.clone(),
            LvalueRef::bind(first.as_pointer()),
            LvalueRef::bind(second.as_pointer()),
            <cpp2rust_library_pair_indexes_0_>::default(),
            <cpp2rust_library_pair_indexes_0__1_>::default(),
        )
    });
    return;
}
pub fn pair_construct_39(
    __return: Ptr<(Value<i32>, Value<P>)>,
    mut _a0: std_piecewise_construct_t,
    first: std_tuple_int_refref_,
    second: std_tuple_int_refref__const_char__ref_arr2arr_,
) {
    let first: Value<std_tuple_int_refref_> = Rc::new(RefCell::new(first));
    let second: Value<std_tuple_int_refref__const_char__ref_arr2arr_> =
        Rc::new(RefCell::new(second));
    ({
        pair_piecewise_43(
            __return.clone(),
            LvalueRef::bind(first.as_pointer()),
            LvalueRef::bind(second.as_pointer()),
            <cpp2rust_library_pair_indexes_0_>::default(),
            <cpp2rust_library_pair_indexes_0__1_>::default(),
        )
    });
    return;
}
pub fn pair_construct_41(
    __return: Ptr<(Value<Vec<i8>>, Value<i32>)>,
    mut _a0: std_piecewise_construct_t,
    first: std_tuple_int__char_,
    second: std_tuple_int_,
) {
    let first: Value<std_tuple_int__char_> = Rc::new(RefCell::new(first));
    let second: Value<std_tuple_int_> = Rc::new(RefCell::new(second));
    ({
        pair_piecewise_44(
            __return.clone(),
            LvalueRef::bind(first.as_pointer()),
            LvalueRef::bind(second.as_pointer()),
            <cpp2rust_library_pair_indexes_0__1_>::default(),
            <cpp2rust_library_pair_indexes_0_>::default(),
        )
    });
    return;
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_
{
    type IndirectionResult = LvalueRef<(Value<Vec<i8>>, Value<P>)>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Value<Vec<i8>>, Value<P>)> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Swappable for std___cpp2rust_hash_iterator_std_pair_const_int__P___false_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_hash_iterator_std_pair_const_int__P___false_
{
    type IndirectionResult = LvalueRef<(Value<i32>, Value<P>)>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Value<i32>, Value<P>)> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_hash_iterator_std_pair_const_int__P___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_hash_iterator_std_pair_const_int__P___false_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_hash_int_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_equal_to_int_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_hash_iterator_std_pair_const_int__P___false_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_hash_iterator_std_pair_const_int__P___false_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
impl CopyAssignable for std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_ { fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_::copy_assign is never defined") } }
impl CopyAssignable for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_ { fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_::copy_assign is never defined") } }
impl CopyAssignable for std_tuple_const_char__ref_arr2arr_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_const_char__ref_arr2arr_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_const_char__ref_arr2arr_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_const_char__ref_arr2arr_::move_assign is never defined")
    }
}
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
impl CopyAssignable for std_tuple_int__char_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__char_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_int__char_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__char_::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_int_refref_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int_refref_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_int_refref_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int_refref_::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_int_refref__const_char__ref_arr2arr_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int_refref__const_char__ref_arr2arr_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_int_refref__const_char__ref_arr2arr_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int_refref__const_char__ref_arr2arr_::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = piecewise_construct_0.with(|_| ());
}
